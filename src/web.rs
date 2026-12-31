//! A single corner web on a separate transparent layer. The owner is a
//! stable insect ID, because removing a cockroach can change every index.
use super::{art::silk::Mesh, desktop::Desktop, motion::Motion, Scene, Species, V};
mod hunt;
use hunt::{Catch, Flyby};

const FIRST_WAIT: f32 = 3.6;
const COOLDOWN: f32 = 18.;
const FADE: f32 = 3.;

enum Stage {
    Travel(f32),
    Building,
    Guard(f32),
    Hunting(Catch),
    Empty(f32),
}

struct Web {
    mesh: Mesh,
    owner: u64,
    corner: V,
    sign: V,
    side: i32,
    done: usize,
    tip: Option<V>,
    tying: f32,
    last_mouse: Option<V>,
    vibration: Option<(V, f32)>,
    flyby: Option<Flyby>,
    next_flight: f32,
    recovery: f32,
    stage: Stage,
}

impl Web {
    fn world(&self, p: V) -> V {
        self.corner + V(p.0 * self.sign.0, p.1 * self.sign.1) * self.side as f32
    }

    fn local(&self, point: V) -> V {
        let p = (point - self.corner) * (1. / self.side as f32);
        V(p.0 * self.sign.0, p.1 * self.sign.1)
    }

    // Threads may reach the very edge but the body stays inside it.
    fn foothold(&self, p: V, len: f32) -> V {
        let inset = (0.52 * len / self.side as f32).min(0.15);
        self.world(V(p.0.max(inset), p.1.max(inset)))
    }

    fn visible(&self) -> bool {
        self.done > 0 || self.tip.is_some()
    }

    fn opacity(&self) -> f32 {
        if let Stage::Empty(t) = self.stage {
            let x = (t / FADE).clamp(0., 1.);
            x * x * (3. - 2. * x)
        } else {
            1.
        }
    }

    // A moving pointer brushing the capture spiral briefly plucks the
    // center. Displacement tapers to zero at every fixed frame anchor.
    fn brush(&mut self, dt: f32, mouse: Option<(f32, f32)>) -> bool {
        let cursor = mouse.map(|(x, y)| self.local(V(x, y)));
        if let (Some(a), Some(b)) = (self.last_mouse, cursor) {
            let d = b - a;
            let t = (d.dot(self.mesh.hub - a) / d.dot(d).max(1e-8)).clamp(0., 1.);
            let offset = a + d * t - self.mesh.hub;
            if d.dot(d) > 0.00001 && offset.dot(offset) < 0.22 * 0.22 {
                let strength = (d.dot(d).sqrt() * 0.33).min(0.023);
                self.vibration = Some((d.unit() * strength, 0.));
            }
        }
        self.last_mouse = cursor;
        let Some((kick, t)) = self.vibration else {
            return false;
        };
        let age = t + dt;
        if age >= 0.7 {
            self.mesh.displacement = V::default();
            self.vibration = None;
        } else {
            self.mesh.displacement = kick * ((age * 39.).sin() * (-7. * age).exp());
            self.vibration = Some((kick, age));
        }
        true
    }

    fn stitch(&mut self, m: &mut Motion, length: f32, dt: f32) {
        if self.tying > 0. {
            self.tying -= dt;
            m.speed = 0.;
            return;
        }
        let pass = &self.mesh.passes[self.done];
        let goal = self.foothold(pass.b, length);
        let start = self.foothold(pass.a, length);
        let pace = (self.side as f32 * 1.19).min(length * 11.5);
        let tied = m.spin(dt, goal, length, pace);
        if tied {
            self.tying = pass.tie_time();
            self.done += 1;
            self.tip = None;
            if self.done == self.mesh.passes.len() {
                self.stage = Stage::Guard(5.5);
            }
        } else if !pass.walking() {
            let center = V(m.x, m.y);
            let d = goal - start;
            let progress = ((center - start).dot(d) / d.dot(d).max(0.001)).clamp(0., 1.);
            // Silk is drawn from the spinnerets, then pulled to the next
            // anchor by the hind legs. Never reach ahead of the animal.
            let trailing = 0.42 * length * (1. - progress) * progress * 4.;
            let tail = center - V::angle(m.angle) * trailing;
            let tail = self.local(tail);
            let end = pass.a + (pass.b - pass.a) * progress;
            let settle = (progress * 4.).min((1. - progress) * 4.).min(1.);
            self.tip = Some(end + (tail - end) * settle);
        }
    }
}

pub(super) struct Silk {
    enabled: bool,
    predation: bool,
    requested: bool,
    delay: f32,
    web: Option<Web>,
    revision: u64,
}

impl Default for Silk {
    fn default() -> Self {
        Self {
            enabled: true,
            predation: true,
            requested: false,
            delay: FIRST_WAIT,
            web: None,
            revision: 0,
        }
    }
}

impl Silk {
    pub fn owns(&self, id: u64) -> bool {
        self.web
            .as_ref()
            .is_some_and(|w| w.owner == id && !matches!(w.stage, Stage::Empty(_)))
    }

    pub fn reset(&mut self) {
        self.web = None;
        self.delay = FIRST_WAIT;
        self.requested = false;
    }

    pub fn layout_changed(&mut self) {
        if self.web.take().is_some() {
            self.delay = 1.;
        }
    }

    pub fn interrupt(&mut self) {
        self.requested = false;
        if let Some(w) = self.web.as_mut() {
            w.flyby = None;
            w.recovery = 3.;
            match w.stage {
                Stage::Travel(_) => {
                    self.web = None;
                    self.delay = 6.;
                }
                Stage::Building => {
                    w.tip = None;
                    w.stage = Stage::Empty(FADE);
                    self.revision += 1;
                }
                Stage::Guard(_) => w.stage = Stage::Empty(48.),
                Stage::Hunting(ref hunt) => w.stage = Stage::Empty(hunt.remaining),
                Stage::Empty(_) => {}
            }
        }
    }

    pub fn advance(&mut self, m: &mut Motion, length: f32, dt: f32, desktop: &Desktop, bounds: V) {
        let w = self.web.as_mut().unwrap();
        let size = (bounds.0, bounds.1, length);
        match w.stage {
            Stage::Travel(_) => {
                let a = w.foothold(w.mesh.passes[0].a, length);
                let b = w.foothold(w.mesh.passes[0].b, length);
                let Some(goal) = desktop.route(V(m.x, m.y), a, length) else {
                    self.interrupt();
                    return;
                };
                m.meet(dt, size, goal, (b.1 - a.1).atan2(b.0 - a.0));
                if (m.x - a.0).hypot(m.y - a.1) < length * 0.08 {
                    w.stage = Stage::Building;
                }
            }
            Stage::Building => {
                let steps = (dt * 120.).ceil() as usize;
                for _ in 0..steps {
                    w.stitch(m, length, dt / steps as f32);
                    if !matches!(w.stage, Stage::Building) {
                        break;
                    }
                }
                self.revision += 1;
            }
            Stage::Guard(_) => {
                let face = w.sign.1.atan2(w.sign.0);
                m.meet(dt, size, w.world(w.mesh.hub), face);
            }
            Stage::Hunting(ref hunt) => hunt.approach(m, dt, desktop, size),
            Stage::Empty(_) => unreachable!(),
        }
    }
}

impl Scene {
    pub fn auto_web(&self) -> bool {
        self.silk.enabled
    }
    pub fn set_auto_web(&mut self, enable: bool) {
        self.silk.enabled = enable;
    }
    pub fn weaving(&self) -> bool {
        self.silk.requested
            || self
                .silk
                .web
                .as_ref()
                .is_some_and(|w| matches!(w.stage, Stage::Travel(_) | Stage::Building))
    }
    pub fn can_weave(&self) -> bool {
        !self.weaving()
            && if self.animals.is_empty() {
                self.population_of(Species::Spider) > 0
            } else {
                self.animals.iter().enumerate().any(|(i, a)| {
                    a.pose.species == Species::Spider
                        && a.pose.maturity >= 1.
                        && !self.cycle.is_partner(i)
                })
            }
    }
    pub fn weave_now(&mut self) {
        if self.can_weave() {
            self.silk.web = None;
            self.silk.requested = true;
        }
    }
    pub fn clear_web(&mut self) {
        self.silk.reset();
        self.silk.delay = COOLDOWN;
    }

    /// A stable revision allows the compositor to leave a tied web untouched.
    pub fn web_layer(&self) -> Option<(i32, u64)> {
        self.silk
            .web
            .as_ref()
            .filter(|w| w.visible())
            .map(|w| (w.side, self.silk.revision))
    }

    pub fn paint_web(&self, pixels: &mut [u32]) -> (i32, i32) {
        let Some(w) = self.silk.web.as_ref() else {
            pixels.fill(0);
            return (0, 0);
        };
        assert_eq!(pixels.len(), (w.side * w.side) as usize);
        w.mesh
            .paint(pixels, w.side, w.sign, w.done, w.tip, w.opacity());
        let origin = w.world(V(
            if w.sign.0 > 0. { 0. } else { 1. },
            if w.sign.1 > 0. { 0. } else { 1. },
        ));
        (origin.0.round() as i32, origin.1.round() as i32)
    }

    pub(super) fn prepare_web(&mut self, dt: f32, mouse: Option<(f32, f32)>) {
        let side = (184. * self.current_scale).round() as i32;
        if self.silk.web.as_ref().is_some_and(|w| w.side != side) {
            self.silk.layout_changed();
        }
        self.prepare_hunt(dt, mouse);
        if let Some(w) = self.silk.web.as_mut() {
            if w.done == w.mesh.passes.len() && w.brush(dt, mouse) {
                self.silk.revision += 1;
            }
            if let Stage::Empty(t) = &mut w.stage {
                *t -= dt;
                if *t <= 0. {
                    self.clear_web();
                } else if *t < FADE {
                    self.silk.revision += 1;
                }
                return;
            }
            let Some(owner) = self.animals.iter_mut().find(|a| a.id == w.owner) else {
                self.clear_web();
                return;
            };
            let p = &owner.pose;
            if mouse
                .is_some_and(|(x, y)| (p.center.0 - x).hypot(p.center.1 - y) < 1.6 * p.length + 12.)
            {
                self.silk.interrupt();
                return;
            }
            match &mut w.stage {
                Stage::Travel(t) => {
                    *t -= dt;
                    if *t <= 0. {
                        self.silk.interrupt();
                    }
                }
                Stage::Guard(t) => {
                    *t -= dt;
                    if *t <= 0. {
                        owner
                            .motion
                            .depart(w.sign.1.atan2(w.sign.0), p.length, false);
                        w.stage = Stage::Empty(48.);
                    }
                }
                _ => {}
            }
            return;
        }
        if !self.silk.requested {
            if !self.silk.enabled {
                return;
            }
            self.silk.delay -= dt;
            if self.silk.delay > 0. {
                return;
            }
        }
        if self.scatter_pending || self.manual || side < 16 {
            return;
        }
        // Choose a reachable exposed corner, never a seam or a display gap.
        let choice = self
            .animals
            .iter()
            .enumerate()
            .filter_map(|(i, a)| {
                let p = &a.pose;
                if p.species != Species::Spider
                    || p.maturity < 1.
                    || self.cycle.is_partner(i)
                    || (p.alert > 0.2 && !self.silk.requested)
                {
                    return None;
                }
                let (corner, sign) = self
                    .desktop
                    .web_corner(p.center, self.bounds, side as f32)?;
                let d = corner - p.center;
                Some((d.dot(d), a.id, corner, sign))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, owner, corner, sign)) = choice else {
            self.silk.delay = 1.;
            self.silk.requested = false;
            return;
        };
        self.silk.requested = false;
        self.silk.revision += 1;
        self.silk.web = Some(Web {
            mesh: Mesh::new(owner.wrapping_add(self.silk.revision)),
            owner,
            corner,
            sign,
            side,
            done: 0,
            tip: None,
            tying: 0.,
            last_mouse: None,
            vibration: None,
            flyby: None,
            next_flight: 1.4,
            recovery: 0.,
            stage: Stage::Travel(14.),
        });
    }
}
