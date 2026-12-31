//! The fly remains a live, counted animal until the spider finishes eating.
//! The web holds IDs, never indices into the changing colony.
use super::{Desktop, Motion, Scene, Silk, Species, Stage, Web, FADE, V};
use crate::{motion::Rng, Insect};

const REACTION: f32 = 0.36;
const ESCAPE: f32 = 5.6;
const WRAP: f32 = 1.45;
const FEED: f32 = 2.65;
const DIGEST: f32 = 18.;

pub(super) struct Flyby {
    fly: u64,
    goal: V,
    left: f32,
}

pub(super) struct Catch {
    fly: u64,
    hit: V,
    angle: f32,
    perch: V,
    face: f32,
    elapsed: f32,
    contact: f32,
    pub(super) remaining: f32,
}

impl Catch {
    pub(super) fn approach(
        &self,
        m: &mut Motion,
        dt: f32,
        desktop: &Desktop,
        size: (f32, f32, f32),
    ) {
        if self.elapsed < REACTION {
            m.speed = 0.;
        } else if let Some(target) = desktop.route(V(m.x, m.y), self.perch, size.2) {
            m.meet(dt, size, target, self.face);
        }
    }

    fn hold(&self, prey: &mut Insect, web: &Web) {
        let p = &mut prey.pose;
        let wrap = (self.contact / WRAP).min(1.);
        let meal = ((self.contact - WRAP) / FEED).max(0.);
        let t = self.elapsed;
        let burst = (0.65 + 0.35 * (t * 11.).cos()) * (1. - wrap);
        let thrash = (t * 49.).sin() * burst;
        let displacement = web.mesh.displacement;
        let pull = V(displacement.0 * web.sign.0, displacement.1 * web.sign.1)
            * (web.side as f32 * 0.48 * (1. - wrap));
        let pos = self.hit + pull + V::angle(self.angle).perp() * (p.length * 0.14 * thrash)
            - V::angle(self.face) * (p.length * 0.44 * meal);
        let m = &mut prey.motion;
        m.x = pos.0;
        m.y = pos.1;
        m.angle = self.angle + 0.32 * thrash + 1.15 * wrap;
        m.alert = 0.;
        m.speed = 0.;
        p.caught = 1. + wrap + meal;
        p.heading = m.angle;
        p.phase = m.phase + 2.1 * thrash;
        p.activity = burst;
        p.flight = burst;
        p.lag = 0.;
    }
}

impl Web {
    fn ready(&self) -> bool {
        self.recovery <= 0.
            && match self.stage {
                Stage::Guard(_) => true,
                Stage::Empty(t) => t > FADE && self.done == self.mesh.passes.len(),
                _ => false,
            }
    }
}

impl Silk {
    pub(crate) fn hunt_stage(&self) -> Option<&'static str> {
        let Stage::Hunting(h) = &self.web.as_ref()?.stage else {
            return None;
        };
        Some(if h.contact >= WRAP {
            "蜘蛛正在进食"
        } else if h.contact > 0. {
            "蜘蛛正在裹丝"
        } else {
            "苍蝇被网困住"
        })
    }

    pub(crate) fn trapped(&self, id: u64) -> bool {
        matches!(self.web.as_ref().map(|w| &w.stage), Some(Stage::Hunting(h)) if h.fly == id)
    }

    pub(crate) fn flyby_target(&self, id: u64) -> Option<V> {
        let flight = self.web.as_ref()?.flyby.as_ref()?;
        (flight.fly == id).then_some(flight.goal)
    }

    pub(crate) fn reserved_fly(&self, id: u64) -> bool {
        self.trapped(id) || self.flyby_target(id).is_some()
    }

    pub(crate) fn busy_spider(&self, id: u64) -> bool {
        self.owns(id)
            || self
                .web
                .as_ref()
                .is_some_and(|w| w.owner == id && w.flyby.is_some())
    }
}

impl Scene {
    pub fn predation(&self) -> bool {
        self.silk.predation
    }

    pub fn set_predation(&mut self, enabled: bool) {
        self.silk.predation = enabled;
        if !enabled {
            if let Some(w) = &mut self.silk.web {
                w.flyby = None;
                if matches!(w.stage, Stage::Hunting(_)) {
                    self.silk.interrupt();
                }
            }
        }
    }

    fn hunter(&self) -> Option<usize> {
        let web = self.silk.web.as_ref()?;
        let i = self.animals.iter().position(|a| a.id == web.owner)?;
        let a = &self.animals[i];
        (self.predation()
            && !self.scatter_pending
            && !self.cycle.is_partner(i)
            && a.digesting <= 0.
            && a.motion.alert < 0.1)
            .then_some(i)
    }

    pub fn can_release_fly(&self) -> bool {
        !self.paused
            && self.can_add()
            && self.hunter().is_some()
            && self
                .silk
                .web
                .as_ref()
                .is_some_and(|w| w.ready() && w.flyby.is_none())
    }

    /// A tray release adds a real adult outside the frame. It has to touch a
    /// strand just like a wild fly and can escape if the attack is disturbed.
    pub fn release_fly(&mut self) {
        if !self.can_release_fly() {
            return;
        }
        // This is a feeding action, not a change to the reset preset.
        self.add(self.current_scale, Species::Fly);
        self.count = self.animals.len();
        let w = self.silk.web.as_mut().unwrap();
        let fly = self.animals.last_mut().unwrap();
        let mut rng = Rng(fly.id);
        let y = rng.uniform(0.55, 0.94);
        let start = w.world(V(0.94, y));
        let goal = w.world(V(0.11, 0.18));
        let dir = goal - start;
        fly.motion.x = start.0;
        fly.motion.y = start.1;
        fly.motion
            .depart(dir.1.atan2(dir.0), fly.pose.length, false);
        fly.pose.center = start;
        fly.pose.heading = fly.motion.angle;
        w.flyby = Some(Flyby {
            fly: fly.id,
            goal,
            left: 2.,
        });
        w.next_flight = 12.;
    }

    pub(super) fn prepare_hunt(&mut self, dt: f32, mouse: Option<(f32, f32)>) {
        let hunter = self.hunter();
        let Some(w) = self.silk.web.as_mut() else {
            return;
        };
        w.recovery = (w.recovery - dt).max(0.);
        let Some(owner) = hunter else {
            w.flyby = None;
            if matches!(w.stage, Stage::Hunting(_)) {
                self.silk.interrupt();
            }
            return;
        };
        let spider = &self.animals[owner].pose;
        let disturbed = |point: V, radius: f32| {
            mouse.is_some_and(|(x, y)| (point.0 - x).hypot(point.1 - y) < radius)
        };
        if let Stage::Hunting(h) = &mut w.stage {
            let Some(index) = self.animals.iter().position(|a| a.id == h.fly) else {
                self.silk.interrupt();
                return;
            };
            if disturbed(spider.center, 1.6 * spider.length + 12.) {
                self.silk.interrupt();
                return;
            }
            let prev = h.elapsed;
            h.elapsed += dt;
            let d = spider.center - h.perch;
            if h.elapsed >= REACTION
                && d.dot(d) < (0.09 * spider.length).powi(2)
                && (spider.heading - h.face).cos() > 0.94
            {
                h.contact += dt;
            }
            if h.contact >= WRAP + FEED {
                w.stage = Stage::Empty(h.remaining);
                self.animals[owner].digesting = DIGEST;
                self.animals[owner].motion.rest(2.2);
                self.cycle.removed(index);
                self.animals.remove(index);
                self.count = self.animals.len();
                return;
            }
            if (h.elapsed > ESCAPE && h.contact == 0.) || h.elapsed > ESCAPE + WRAP + FEED + 1. {
                self.silk.interrupt();
                return;
            }
            if h.contact < WRAP && (prev * 4.).floor() != (h.elapsed * 4.).floor() {
                let kick = V::angle(19. * h.elapsed) * (0.014 * (1. - h.contact / WRAP));
                w.vibration = Some((kick, 0.));
            }
            self.animals[owner].pose.bite = (h.contact * 6.).min(1.);
            if let Stage::Hunting(h) = &w.stage {
                h.hold(&mut self.animals[index], w);
            }
            return;
        }
        if !w.ready() {
            w.flyby = None;
            return;
        }
        if let Some(flight) = &mut w.flyby {
            flight.left -= dt;
            if flight.left <= 0.
                || !self.animals.iter().any(|a| {
                    let d = a.pose.center - flight.goal;
                    a.id == flight.fly
                        && d.dot(d) > (0.35 * a.pose.length).powi(2)
                        && !disturbed(a.pose.center, a.pose.length * 1.6 + 12.)
                })
            {
                w.flyby = None;
            }
            return;
        }
        // Occasionally let one free adult make a long flight toward the
        // exposed edge. Some flights miss the silk. No extra flies appear.
        w.next_flight -= dt;
        if w.next_flight > 0. || self.manual {
            return;
        }
        w.next_flight = 3.;
        let hub = w.world(w.mesh.hub);
        let choice = self
            .animals
            .iter()
            .enumerate()
            .filter_map(|(i, a)| {
                let p = &a.pose;
                if p.species != Species::Fly
                    || p.maturity < 1.
                    || self.cycle.is_partner(i)
                    || a.motion.alert > 0.1
                    || disturbed(p.center, 1.6 * p.length + 12.)
                    || self.desktop.route(p.center, hub, p.length).is_none()
                {
                    return None;
                }
                let d = p.center - hub;
                Some((d.dot(d), a.id, p.time))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, fly, time)) = choice {
            let mut rng = Rng(fly ^ time.to_bits() as u64);
            let edge = rng.uniform(0.08, 0.61);
            let goal = w.world(if rng.uniform(0., 1.) < 0.5 {
                V(0.11, edge)
            } else {
                V(edge, 0.11)
            });
            w.flyby = Some(Flyby {
                fly,
                goal,
                left: 9.,
            });
            w.next_flight = rng.uniform(7., 14.);
        }
    }

    /// Sample after movement, before updating pose.center: both ends of the
    /// flight segment are available even at 10 fps.
    pub(crate) fn catch_crossing(&mut self) {
        let Some(owner) = self.hunter() else { return };
        let w = self.silk.web.as_mut().unwrap();
        if !w.ready() {
            return;
        }
        let spider = &self.animals[owner].pose;
        for (i, a) in self.animals.iter().enumerate() {
            let p = &a.pose;
            if p.species != Species::Fly
                || p.maturity < 1.
                || p.flight < 0.35
                || self.cycle.is_partner(i)
                || a.motion.speed < p.length * 2.
            {
                continue;
            }
            let from = w.local(p.center);
            let to = w.local(self.desktop.walkable(V(a.motion.x, a.motion.y)));
            if from.0.min(to.0) > 1.
                || from.1.min(to.1) > 1.
                || from.0.max(to.0) < -0.1
                || from.1.max(to.1) < -0.1
            {
                continue;
            }
            let radius = p.length * 0.31 / w.side as f32;
            let Some(point) = w.mesh.snag(from, to, radius) else {
                continue;
            };
            let hit = w.world(point);
            if self.desktop.route(p.center, hit, p.length).is_none() {
                continue;
            }
            let gap = spider.length * 0.52 + p.length * 0.47;
            let mut toward = spider.center - hit;
            if toward.dot(toward) < 0.1 {
                toward = w.sign;
            }
            let mut perch = hit + toward.unit() * gap;
            let local = w.local(perch);
            if local.0.min(local.1) * (w.side as f32) < 0.55 * spider.length {
                perch = hit + w.sign.unit() * gap;
            }
            let d = hit - perch;
            let remaining = if let Stage::Empty(t) = w.stage {
                t
            } else {
                48.
            };
            w.stage = Stage::Hunting(Catch {
                fly: a.id,
                hit,
                angle: p.heading,
                perch,
                face: d.1.atan2(d.0),
                elapsed: 0.,
                contact: 0.,
                remaining,
            });
            w.vibration = Some(((to - from).unit() * 0.045, 0.));
            w.flyby = None;
            w.next_flight = 2.;
            if let Stage::Hunting(h) = &w.stage {
                h.hold(&mut self.animals[i], w);
            }
            break;
        }
    }
}
