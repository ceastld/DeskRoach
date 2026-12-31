//! Accelerated animation timing. One visible meeting or brood at a time.
use super::{Insect, Scene, Species, PI, TAU};
use crate::art::{Egg, Pose, V};

const INCUBATION: f32 = 4.0;
const INTERVAL: f32 = 0.22;
const BROOD: usize = 3;

pub(super) fn growth(age: f32) -> f32 {
    0.31 + 0.69 * age * (1.35 - 0.35 * age)
}

pub(super) enum Cycle {
    Waiting(f32),
    Meeting(Pair),
    Hatching(Nest),
}

pub(super) struct Pair {
    ids: [usize; 2],
    anchor: V,
    center: V,
    angle: f32,
    contact: f32,
    time_left: f32,
    last_mouse: Option<(f32, f32)>,
}

pub(super) struct Nest {
    anchor: V,
    base_len: f32,
    egg: Egg,
    seconds: f32,
    emerged: usize,
}

impl Cycle {
    pub(super) fn egg(&self) -> Option<&Egg> {
        if let Self::Hatching(n) = self {
            Some(&n.egg)
        } else {
            None
        }
    }
    pub(super) fn is_partner(&self, index: usize) -> bool {
        matches!(self,Self::Meeting(p) if p.ids.contains(&index))
    }
    // A fly can be eaten while another pair is on its way to the nest.
    pub(super) fn removed(&mut self, index: usize) {
        if let Self::Meeting(pair) = self {
            if pair.ids.contains(&index) {
                *self = Self::Waiting(3.);
            } else {
                for partner in &mut pair.ids {
                    *partner -= usize::from(*partner > index);
                }
            }
        }
    }
    pub(super) fn goal(&self, index: usize, len: f32) -> Option<(V, f32)> {
        match self {
            Self::Meeting(p) if p.ids.contains(&index) => Some(p.target(index, len)),
            _ => None,
        }
    }
}

impl Pair {
    fn target(&self, index: usize, len: f32) -> (V, f32) {
        let outward = if index == self.ids[0] {
            self.angle + PI
        } else {
            self.angle
        };
        let goal = self.center + V::angle(outward) * (0.533 * len);
        // Encounter face to face, then turn on the spot and touch tails.
        let face = if self.contact < 0.59 {
            outward + PI
        } else {
            outward
        };
        (goal, face)
    }
    fn at_site(&self, animals: &[Insect]) -> bool {
        self.ids.iter().all(|&id| {
            let a = &animals[id];
            let (goal, _) = self.target(id, a.pose.length);
            (a.motion.x - goal.0).hypot(a.motion.y - goal.1) < a.pose.length * 0.04
        })
    }
    fn disturbed(&mut self, animals: &[Insect], mouse: Option<(f32, f32)>) -> bool {
        let old = self.last_mouse;
        self.last_mouse = mouse;
        let (Some((x, y)), Some((px, py))) = (mouse, old) else {
            return false;
        };
        // A parked cursor cannot repeatedly interrupt the entire colony.
        (x - px).hypot(y - py) > 0.5
            && self.ids.iter().any(|&i| {
                let a = &animals[i];
                (x - a.motion.x).hypot(y - a.motion.y) < 1.05 * a.pose.length
            })
    }
}

fn position(anchor: V, bounds: V) -> V {
    V(anchor.0 * bounds.0, anchor.1 * bounds.1)
}

impl Scene {
    pub fn set_count(&mut self, count: usize) {
        self.silk.reset();
        self.count = count.clamp(1, 12);
        self.start_count = self.count;
        self.animals.clear();
        self.remains.clear();
        self.trail.clear();
        self.kill_pending = false;
        self.broods = 0;
        self.cycle = Cycle::Waiting(2.2);
        self.manual = false;
        self.scatter_pending = false;
    }
    pub fn adults(&self) -> usize {
        if self.animals.is_empty() {
            return self.count;
        }
        self.animals
            .iter()
            .filter(|a| a.pose.maturity >= 1.0)
            .count()
    }
    pub fn set_limit(&mut self, limit: usize) {
        self.limit = limit.clamp(1, 24);
        if self.count >= self.limit {
            self.cycle = Cycle::Waiting(2.2);
            self.manual = false;
        }
    }
    pub fn set_breeding(&mut self, yes: bool) {
        self.breeding = yes;
        // Finish a brood already underway. Toggling never destroys offspring.
        if yes {
            if let Cycle::Waiting(t) = &mut self.cycle {
                *t = t.min(2.2);
            }
        }
    }
    pub fn can_pair(&self) -> bool {
        matches!(self.cycle, Cycle::Waiting(_))
            && self.count < self.limit
            && self.has_partners()
            && !self.manual
    }
    pub fn pair_now(&mut self) {
        if self.can_pair() {
            self.manual = true;
        }
    }
    pub fn stage(&self) -> &'static str {
        if let Some(stage) = self.silk.hunt_stage() {
            return stage;
        }
        match self.cycle {
            Cycle::Meeting(_) => "正在配对",
            Cycle::Hatching(_) => "正在孵化",
            _ if self.manual => "正在配对",
            _ if self.weaving() => "蜘蛛正在织网",
            _ if self.count >= self.limit => "已达上限",
            _ if self.count == 0 => "可重设数量",
            _ if self.animals.iter().any(|a| a.feeding.is_some()) => "同类取食",
            _ if !self.has_partners() => "等待同种成虫",
            _ if self.breeding => "寻找伴侣",
            _ => "",
        }
    }

    fn choose_pair(&self, mouse: Option<(f32, f32)>, manual: bool) -> Option<Pair> {
        let mut best = (u8::MAX, f32::INFINITY);
        let mut choice = None;
        // Distance is measured in body lengths. Without a turn for small
        // groups, the much longer roaches win almost every mixed brood.
        let mut priority = [0; 4];
        if !manual && self.selection().is_none() {
            let hunted = self.predation()
                && (self.auto_web() || self.weaving() || self.web_layer().is_some())
                && self.population_of(Species::Spider) > 0;
            for kind in Species::ALL {
                let count = self.population_of(kind);
                priority[kind as usize] = match kind {
                    Species::Fly if hunted && count <= 3 => 0,
                    Species::Roach if self.aging && count <= 4 => 1,
                    _ if count <= 2 => 2,
                    // Spiders and ants don't age out. Once established,
                    // let the species that lose adults replace them first.
                    Species::Spider | Species::Ant if count >= 5 => 4,
                    _ => 3,
                };
            }
        }
        let busy = |a: &Insect| {
            a.pose.maturity < 1.
                || self.silk.reserved_fly(a.id)
                || (!manual && self.silk.busy_spider(a.id))
        };
        for (i, a) in self.animals.iter().enumerate() {
            if busy(a) {
                continue;
            }
            for (j, b) in self.animals[..i].iter().enumerate() {
                if a.pose.species != b.pose.species || busy(b) {
                    continue;
                }
                let delta = b.pose.center - a.pose.center;
                let mean = (a.pose.length + b.pose.length) * 0.5;
                let distance = delta.dot(delta).sqrt() / mean;
                let mut score = distance + 4.0 * (a.motion.alert + b.motion.alert);
                // Prefer a nearby adult that sat out the previous brood.
                if self.broods > 0 {
                    for animal in [a, b] {
                        if animal.last_brood == self.broods {
                            score += 5.0;
                        }
                    }
                }
                let rank = (priority[a.pose.species as usize], score);
                if rank >= best {
                    continue;
                }
                let angle = delta.1.atan2(delta.0);
                let V(w, h) = self.bounds;
                let margin = (1.75 * mean).min(0.36 * w.min(h));
                let clamp = |p: V| self.desktop.safe_point(p, margin, self.bounds);
                let mut center = clamp((a.pose.center + b.pose.center) * 0.5);
                if let Some((mx, my)) = mouse {
                    if (center.0 - mx).hypot(center.1 - my) < 2.0 * mean {
                        let dir = V::angle(angle).perp() * (2.35 * mean);
                        let candidate = [clamp(center + dir), clamp(center - dir)];
                        let gap = |q: V| (q.0 - mx).hypot(q.1 - my);
                        center = if gap(candidate[0]) > gap(candidate[1]) {
                            candidate[0]
                        } else {
                            candidate[1]
                        };
                    }
                }
                if self.desktop.route(a.pose.center, center, mean).is_none()
                    || self.desktop.route(b.pose.center, center, mean).is_none()
                {
                    continue;
                }
                best = rank;
                // On a long route, a tiny insect slows first for a seam and
                // again for the meeting. With speed proportional to distance
                // the time spent approaching grows logarithmically.
                let extra = if self.desktop.multiple() && distance > 100.0 {
                    (3.0 * (distance / 100.0).ln()).min(6.0)
                } else {
                    0.0
                };
                choice = Some(Pair {
                    ids: [i, j],
                    anchor: V(center.0 / w, center.1 / h),
                    center,
                    angle,
                    contact: 0.0,
                    time_left: 10.0 + extra,
                    last_mouse: mouse,
                });
            }
        }
        choice
    }

    fn lay(&mut self, p: Pair, scale: f32) -> Cycle {
        self.broods += 1;
        let species = self.animals[p.ids[0]].pose.species;
        let mut mean = 0.0;
        for id in p.ids {
            let a = &mut self.animals[id];
            a.last_brood = self.broods;
            mean += a.base_len * 0.5;
            let (_, face) = p.target(id, a.pose.length);
            a.motion.depart(face, a.pose.length, false);
        }
        Cycle::Hatching(Nest {
            anchor: p.anchor,
            base_len: mean,
            egg: Egg {
                species,
                center: p.center,
                heading: p.angle + 0.22,
                length: 0.37 * mean * scale,
                progress: 0.0,
            },
            seconds: 0.0,
            emerged: 0,
        })
    }

    fn hatch_one(&mut self, n: &mut Nest, scale: f32) {
        let species = n.egg.species;
        self.add(scale, species);
        let baby = self.animals.last_mut().unwrap();
        // Siblings inherit roughly the parents' average size. Variation in
        // size, tint and growth time keeps each brood from moving in lockstep.
        let variation = baby.motion.phase / TAU;
        let inherited = n.base_len * (0.87 + variation * 0.26);
        let reference = species.reference_length();
        // The large morph is decided once per spider in add(). It does not
        // spread to every offspring of an unusually large parent.
        if !baby.large_spider() {
            baby.base_len = if species == Species::Roach {
                inherited.clamp(54.0, 86.0)
            } else {
                inherited.clamp(0.92 * reference, 1.08 * reference)
            };
        }
        baby.life_left = 155.0 + variation * 55.0;
        baby.grow_seconds = 28.0 + 8.0 * variation;
        let len = baby.base_len * scale;
        baby.canvas = Pose::size_for(len);
        baby.pose.maturity = 0.0;
        baby.pose.length = baby.current_length(scale);
        let p = &mut baby.pose;
        let direction =
            n.egg.heading + 1.45 + TAU * n.emerged as f32 / BROOD as f32 + 0.31 * (variation - 0.5);
        p.center = n.egg.center + V::angle(direction) * (n.egg.length * 0.41);
        p.heading = direction;
        baby.motion.x = p.center.0;
        baby.motion.y = p.center.1;
        baby.motion.depart(direction, p.length, true);
        n.emerged += 1;
        self.count = self.animals.len();
    }

    pub(super) fn advance_cycle(&mut self, dt: f32, scale: f32, mouse: Option<(f32, f32)>) {
        let current = std::mem::replace(&mut self.cycle, Cycle::Waiting(2.2));
        if self.count >= self.limit.min(24) {
            self.manual = false;
            return;
        }
        self.cycle = match current {
            Cycle::Waiting(mut t) => {
                if self.breeding {
                    t = (t - dt).max(0.0);
                }
                let manual = std::mem::take(&mut self.manual);
                if manual || (self.breeding && t <= 0.0) {
                    if let Some(pair) = self.choose_pair(mouse, manual) {
                        if pair.ids.iter().any(|&i| self.silk.owns(self.animals[i].id)) {
                            self.silk.interrupt();
                        }
                        Cycle::Meeting(pair)
                    } else {
                        Cycle::Waiting(1.0)
                    }
                } else {
                    Cycle::Waiting(t)
                }
            }
            Cycle::Meeting(mut p) => {
                let size = self.animals[p.ids[0]]
                    .pose
                    .length
                    .max(self.animals[p.ids[1]].pose.length);
                p.center = self.desktop.safe_point(
                    position(p.anchor, self.bounds),
                    1.45 * size,
                    self.bounds,
                );
                p.time_left -= dt;
                if p.disturbed(&self.animals, mouse) || p.time_left < 0.0 {
                    for id in p.ids {
                        self.animals[id].motion.scatter();
                    }
                    Cycle::Waiting(3.2)
                } else {
                    if p.at_site(&self.animals) {
                        p.contact += dt;
                    }
                    if p.contact >= 1.52 {
                        self.lay(p, scale)
                    } else {
                        Cycle::Meeting(p)
                    }
                }
            }
            Cycle::Hatching(mut n) => {
                n.seconds += dt;
                n.egg.center = self.desktop.safe_point(
                    position(n.anchor, self.bounds),
                    n.base_len * scale * 0.65,
                    self.bounds,
                );
                n.egg.length = n.base_len * 0.37 * scale;
                n.egg.progress = (n.seconds / INCUBATION).min(1.0);
                if n.seconds >= INCUBATION + n.emerged as f32 * INTERVAL {
                    self.hatch_one(&mut n, scale);
                }
                if n.emerged >= BROOD || self.count >= self.limit.min(24) {
                    Cycle::Waiting(12.0 + 1.5 * (self.broods % 3) as f32)
                } else {
                    Cycle::Hatching(n)
                }
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_spiderlings_hatch_small_then_grow_without_resizing_the_bitmap() {
        let seed = (0..1024)
            .find(|&i| Species::Spider.adult_length(0, i) >= 31.)
            .unwrap();
        let mut scene = Scene::new(seed);
        scene.bounds = V(1920., 1080.);
        scene.set_breeding(false);
        let mut nest = Nest {
            anchor: V(0.5, 0.5),
            base_len: 22.,
            seconds: INCUBATION,
            emerged: 0,
            egg: Egg {
                species: Species::Spider,
                center: V(960., 540.),
                heading: 0.,
                length: 8.,
                progress: 1.,
            },
        };
        scene.hatch_one(&mut nest, 1.);
        let spider = &scene.animals[0];
        let mut length = spider.pose.length;
        let canvas = spider.canvas;
        assert_eq!(length, 22. * growth(0.));
        for _ in 0..370 {
            scene.tick(0.1, 1920., 1080., 1., None);
            let a = &scene.animals[0];
            assert!(a.pose.length >= length && a.pose.length - length < 0.2);
            assert_eq!(a.canvas, canvas);
            length = a.pose.length;
        }
        assert!((31.0..=34.0).contains(&length));
    }
}
