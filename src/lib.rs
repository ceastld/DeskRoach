//! DeskRoach — animation independent of the desktop or the video frame rate.
mod art;
mod colony;
mod desktop;
mod life;
mod motion;
mod web;

use art::{Pose, Remains, Shell, V};
use life::Cycle;
use motion::Motion;
use std::f32::consts::{PI, TAU};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub enum Species {
    #[default]
    Roach,
    Spider,
    Ant,
    Fly,
}

impl Species {
    pub const ALL: [Self; 4] = [Self::Roach, Self::Spider, Self::Ant, Self::Fly];
    pub fn label(self) -> &'static str {
        match self {
            Self::Roach => "蟑螂",
            Self::Spider => "蜘蛛",
            Self::Ant => "蚂蚁",
            Self::Fly => "苍蝇",
        }
    }
    // Logical pixels at 100% scale, excluding legs, wings and antennae.
    fn adult_length(self, ordinal: usize, seed: u64) -> f32 {
        let reference = self.reference_length();
        if self == Self::Roach {
            // Retain the wider range of sizes of the original colony.
            return [
                reference, 62., 71., 84., 56., 69., 73., 64., 54., 82., 78., 59.,
            ][ordinal % 12];
        }
        if self == Self::Spider {
            // A separate draw keeps size independent of motion and spawn
            // position. About one in 32 reaches a roach-length leg span.
            let roll = motion::Rng(seed ^ 0xa18c_7de4_456f_290b).uniform(0., 32.);
            if roll < 1. {
                return Self::LARGE_SPIDER_MIN + 3. * roll;
            }
        }
        reference * [1.0, 0.94, 1.06, 1.08, 0.92, 1.02, 0.96, 1.04][ordinal % 8]
    }
    const LARGE_SPIDER_MIN: f32 = 31.;

    fn reference_length(self) -> f32 {
        match self {
            Self::Roach => 72.0,
            Self::Spider => 22.0,
            Self::Ant => 8.0,
            Self::Fly => 14.0,
        }
    }
}

struct Insect {
    motion: Motion,
    pose: Pose,
    base_len: f32,
    grow_seconds: f32,
    last_brood: u32,
    canvas: i32,
    life_left: f32,
    digesting: f32,
    feeding: Option<(V, f32)>,
    id: u64,
    trail_wait: f32,
}

impl Insect {
    fn large_spider(&self) -> bool {
        self.pose.species == Species::Spider && self.base_len >= Species::LARGE_SPIDER_MIN
    }

    fn current_length(&self, scale: f32) -> f32 {
        let age = self.pose.maturity;
        // Large spiders hatch at ordinary size. Extra growth is most
        // noticeable as they approach maturity, with no sudden size jump.
        let length = if self.large_spider() {
            let ordinary = Species::Spider.reference_length();
            ordinary + (self.base_len - ordinary) * age * age
        } else {
            self.base_len
        };
        length * scale * life::growth(age)
    }
}

pub struct Scene {
    pub count: usize,
    pub scale: f32,
    pub paused: bool,
    pub flee: bool,
    pub breeding: bool,
    pub limit: usize,
    pub aging: bool,
    pub scavenging: bool,
    species: Option<Species>,
    start_count: usize,
    current_scale: f32,
    remains: Vec<Remains>,
    kill_pending: bool,
    trail: Vec<(V, f32, u64)>,
    cycle: Cycle,
    manual: bool,
    broods: u32,
    shell: Shell,
    animals: Vec<Insect>,
    seed: u64,
    bounds: V,
    desktop: desktop::Desktop,
    silk: web::Silk,
    scatter_pending: bool,
}

impl Scene {
    pub fn new(seed: u64) -> Self {
        Self {
            count: 3,
            scale: 1.0,
            paused: false,
            flee: true,
            breeding: true,
            limit: 24,
            aging: true,
            scavenging: true,
            species: Some(Species::Roach),
            start_count: 3,
            current_scale: 1.0,
            remains: Vec::new(),
            kill_pending: false,
            trail: Vec::new(),
            cycle: Cycle::Waiting(2.2),
            manual: false,
            broods: 0,
            shell: Shell::new(),
            animals: Vec::new(),
            seed,
            bounds: V(0.0, 0.0),
            desktop: desktop::Desktop::default(),
            silk: web::Silk::default(),
            scatter_pending: false,
        }
    }
    pub fn set_displays(&mut self, screens: &[(f32, f32, f32, f32)]) {
        self.silk.layout_changed();
        self.desktop = desktop::Desktop::new(screens);
    }
    pub fn scatter(&mut self) {
        self.silk.interrupt();
        self.scatter_pending = true;
        self.manual = false;
        if !matches!(self.cycle, Cycle::Hatching(_)) {
            self.cycle = Cycle::Waiting(3.0);
        }
    }
    pub fn layers(&self) -> usize {
        self.animals.len() + self.remains.len() + usize::from(self.cycle.egg().is_some())
    }
    pub fn size(&self, index: usize) -> i32 {
        if let Some(a) = self.animals.get(index) {
            a.canvas
        } else if let Some(body) = self.remains.get(index - self.animals.len()) {
            body.size()
        } else {
            self.cycle.egg().expect("invalid layer").size()
        }
    }
    pub fn paint(&self, index: usize, pixels: &mut [u32]) -> (i32, i32) {
        if let Some(a) = self.animals.get(index) {
            a.pose.paint(&self.shell, pixels, a.canvas)
        } else if let Some(body) = self.remains.get(index - self.animals.len()) {
            body.paint(pixels)
        } else {
            self.cycle.egg().expect("invalid layer").paint(pixels)
        }
    }
    fn add(&mut self, scale: f32, species: Species) {
        let seed = self.seed;
        let i = self.animals.len();
        let ordinal = self
            .animals
            .iter()
            .filter(|a| a.pose.species == species)
            .count();
        let base_len = species.adult_length(ordinal, seed);
        let length = base_len * scale;
        let (left, top, right, bottom) = self.desktop.spawn_rect(i, self.bounds);
        let create = |s| {
            let mut m = Motion::new(s, right - left, bottom - top, length);
            m.x += left;
            m.y += top;
            m
        };
        let mut motion = create(seed);
        for _ in 0..16 {
            if self
                .animals
                .iter()
                .all(|b| (motion.x - b.motion.x).hypot(motion.y - b.motion.y) > length * 1.8)
            {
                break;
            }
            self.seed = self.seed.wrapping_add(1);
            motion = create(self.seed);
        }
        if i == 0 {
            if let Some((start, heading)) =
                self.desktop.first_crossing(V(motion.x, motion.y), length)
            {
                motion.x = start.0;
                motion.y = start.1;
                motion.depart(heading, length, false);
            }
        }
        self.seed = self.seed.wrapping_add(1);
        motion.kind = species;
        let pose = Pose {
            species,
            flight: 0.0,
            caught: 0.,
            bite: 0.,
            center: V(motion.x, motion.y),
            bounds: self.bounds,
            heading: motion.angle,
            length,
            time: motion.phase * 3.37,
            phase: motion.phase,
            activity: 1.0,
            alert: 0.0,
            lag: 0.0,
            tint: [0.94, 1.10, 0.82, 0.97, 1.04, 0.79][i % 6],
            maturity: 1.0,
        };
        self.animals.push(Insect {
            id: self.seed,
            trail_wait: 0.0,
            life_left: 62.0 + motion.phase / TAU * 31.0 + (i % 6) as f32 * 16.0,
            feeding: None,
            digesting: 0.,
            motion,
            canvas: pose.size(),
            pose,
            base_len,
            grow_seconds: 1.0,
            last_brood: 0,
        })
    }
    pub fn tick(&mut self, dt: f32, w: f32, h: f32, dpi_scale: f32, mouse: Option<(f32, f32)>) {
        if self.paused || w <= 0.0 || h <= 0.0 {
            return;
        }
        self.count = self.count.min(24);
        let dt = dt.clamp(0.0, 0.10);
        let scale = (dpi_scale * self.scale)
            .clamp(0.5, 4.0)
            .min(w.min(h) / 360.0)
            .max(0.3);
        let old = self.bounds;
        self.current_scale = scale;
        self.bounds = V(w, h);
        if self.count < self.animals.len() {
            self.animals.truncate(self.count);
            self.cycle = Cycle::Waiting(2.2);
        }
        if old.0 > 0.0 && old.1 > 0.0 && (old.0 != w || old.1 != h) {
            self.silk.layout_changed();
            self.trail.clear();
            for body in &mut self.remains {
                body.center.0 *= w / old.0;
                body.center.1 *= h / old.1;
            }
            for a in &mut self.animals {
                a.motion.x *= w / old.0;
                a.motion.y *= h / old.1;
            }
        }
        while self.animals.len() < self.count {
            let kind = self.kind_at(self.animals.len());
            self.add(scale, kind);
        }
        let mouse = mouse.filter(|_| self.flee);
        for a in &mut self.animals {
            a.digesting = (a.digesting - dt).max(0.);
            a.pose.bite *= (-12. * dt).exp();
            if a.pose.bite < 0.001 {
                a.pose.bite = 0.;
            }
            a.pose.maturity = (a.pose.maturity + dt / a.grow_seconds).min(1.0);
            a.pose.length = a.current_length(scale);
            let p = &mut a.pose;
            p.center = self.desktop.walkable(V(a.motion.x, a.motion.y));
            a.motion.x = p.center.0;
            a.motion.y = p.center.1;
            a.motion.walls = self.desktop.walls(p.center);
            let adult_len = a.base_len * scale;
            // A growing nymph keeps a single bitmap and HWND for its entire life.
            a.canvas = Pose::size_for(adult_len);
        }
        self.age_colony(dt, scale);
        self.prepare_web(dt, mouse);
        self.advance_cycle(dt, scale, mouse);
        self.assign_food(dt, mouse);
        self.ant_paths(dt);
        for (index, a) in self.animals.iter_mut().enumerate() {
            let m = &mut a.motion;
            let p = &mut a.pose;
            p.bounds = self.bounds;
            if p.caught > 0. && !self.silk.trapped(a.id) {
                p.caught = 0.;
                m.scatter();
            }
            let previous = m.angle;
            if self.scatter_pending {
                m.scatter();
            }
            if self.silk.trapped(a.id) {
                p.time += dt;
                continue;
            }
            if let Some((target, face)) = self.cycle.goal(index, p.length).or(a.feeding) {
                let target = self
                    .desktop
                    .route(p.center, target, p.length)
                    .unwrap_or(p.center);
                m.meet(dt, (w, h, p.length), target, face);
            } else if self.silk.owns(a.id) {
                self.silk
                    .advance(m, p.length, dt, &self.desktop, self.bounds);
            } else if let Some(target) = self.silk.flyby_target(a.id) {
                if let Some(waypoint) = self.desktop.route(p.center, target, p.length) {
                    m.swoop(dt, waypoint, p.length, p.time);
                }
            } else {
                m.step(dt, w, h, p.length, mouse);
            }
            let turn = (m.angle - previous + PI).rem_euclid(TAU) - PI;
            p.lag = (p.lag * (-14.0 * dt).exp() + turn * 0.94).clamp(-1.0, 1.0);
            p.time += dt;
            p.phase = m.phase;
            p.alert = m.alert;
            if p.species == Species::Fly {
                let air = ((m.speed / p.length - 2.0) / 3.0).clamp(0.0, 1.0);
                p.flight += (air - p.flight) * (1.0 - (-14.0 * dt).exp());
            }
            let effort = (m.speed / (p.length * 3.0) + 0.35 * p.lag.abs()).clamp(0.0, 1.0);
            p.activity += (effort - p.activity) * (1.0 - (-20.0 * dt).exp());
            p.heading = m.angle + 0.024 * m.phase.sin() * p.activity;
        }
        self.catch_crossing();
        self.scatter_pending = false;
        self.separate(dt);
        for a in &mut self.animals {
            a.pose.center = self.desktop.walkable(V(a.motion.x, a.motion.y));
            a.motion.x = a.pose.center.0;
            a.motion.y = a.pose.center.1;
            if a.pose.bite > 0. {
                let p = &mut a.pose;
                p.center = p.center
                    + V::angle(p.heading) * (p.length * p.bite * 0.026 * (p.time * 24.).sin());
            }
            if a.feeding.is_some() && a.motion.speed < a.pose.length * 0.25 {
                let bite = (a.pose.time * 28.0).sin();
                a.pose.center =
                    a.pose.center + V::angle(a.pose.heading) * (a.pose.length * 0.014 * bite);
                a.pose.heading += 0.027 * (a.pose.time * 14.0).sin();
            }
        }
    }
    // Separate touching elliptical bodies along their line of centers. Limit
    // displacement per step so a resize never catapults the animals apart.
    fn separate(&mut self, dt: f32) {
        for i in 1..self.animals.len() {
            let (left, right) = self.animals.split_at_mut(i);
            let a = &mut right[0];
            for (j, b) in left.iter_mut().enumerate() {
                let d = V(a.motion.x - b.motion.x, a.motion.y - b.motion.y);
                if a.pose.flight > 0.45 || b.pose.flight > 0.45 {
                    continue;
                }
                let dist2 = d.dot(d);
                if dist2 > (a.pose.length + b.pose.length).powi(2) * 0.38 {
                    continue;
                }
                let fixed_a = self.cycle.is_partner(i)
                    || a.feeding.is_some()
                    || self.silk.owns(a.id)
                    || self.silk.trapped(a.id);
                let fixed_b = self.cycle.is_partner(j)
                    || b.feeding.is_some()
                    || self.silk.owns(b.id)
                    || self.silk.trapped(b.id);
                if fixed_a && fixed_b {
                    continue;
                }
                let bearing = d.1.atan2(d.0);
                if !fixed_a {
                    a.motion.sidestep(bearing + PI);
                }
                if !fixed_b {
                    b.motion.sidestep(bearing);
                }
                let dist = dist2.sqrt();
                let n = if dist < 0.001 {
                    V(1.0, 0.0)
                } else {
                    d * (1.0 / dist)
                };
                let support = |p: &Pose| {
                    let width = if p.species == Species::Spider {
                        0.129
                    } else {
                        0.041
                    };
                    p.length * (width + (0.25 - width) * n.dot(V::angle(p.heading)).powi(2)).sqrt()
                };
                let overlap = support(&a.pose) + support(&b.pose) - dist;
                if overlap <= 0.0 {
                    continue;
                }
                let push = n * (0.5 * overlap).min(4.8 * dt * a.pose.length.min(b.pose.length));
                if !fixed_a {
                    a.motion.x += push.0;
                    a.motion.y += push.1;
                }
                if !fixed_b {
                    b.motion.x -= push.0;
                    b.motion.y -= push.1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unusually_large_spiders_are_rare_and_keep_their_size() {
        let mut large = 0;
        for seed in 0..32768 {
            let length = Species::Spider.adult_length(seed as usize % 8, seed);
            if length >= Species::LARGE_SPIDER_MIN {
                assert!((31.0..=34.0).contains(&length));
                large += 1;
            } else {
                assert!((20.0..24.0).contains(&length));
            }
        }
        assert!((900..1150).contains(&large), "{large} large spiders");

        let seed = (0..1024)
            .find(|&i| Species::Spider.adult_length(0, i) >= Species::LARGE_SPIDER_MIN)
            .unwrap();
        let mut s = Scene::new(seed);
        s.select(Some(Species::Spider));
        s.set_count(1);
        for dpi in [1., 2., 1.25, 1.] {
            s.tick(1. / 60., 2560., 1440., dpi, None);
            let a = &s.animals[0];
            assert!(a.large_spider());
            assert_eq!(a.pose.length, Species::Spider.adult_length(0, seed) * dpi);
            assert_eq!(a.canvas, a.pose.size());
        }
    }

    #[test]
    fn mixed_adults_scale_from_the_same_logical_ruler() {
        let mut s = Scene::new(81);
        s.select(None);
        for (zoom, dpi) in [(1., 1.), (0.7, 1.), (1.5, 1.5), (1., 2.)] {
            s.scale = zoom;
            s.tick(1. / 60., 3840., 2160., dpi, None);
            for (species, size) in [
                (Species::Roach, 72.),
                (Species::Spider, 22.),
                (Species::Fly, 14.),
                (Species::Ant, 8.),
            ] {
                let a = s
                    .animals
                    .iter()
                    .find(|a| a.pose.species == species)
                    .unwrap();
                let expected = size * zoom * dpi;
                assert!((a.pose.length - expected).abs() < 0.001, "{species:?}");
                assert_eq!(a.canvas, Pose::size_for(expected));
            }
        }
    }

    #[test]
    fn small_animals_can_cross_at_subpixel_speeds_and_raise_a_brood() {
        for species in Species::ALL {
            let mut s = Scene::new(23);
            s.set_displays(&[(0., 0., 2560., 1440.), (2560., 0., 4480., 1200.)]);
            s.select(Some(species));
            s.set_count(2);
            s.set_breeding(false);
            s.scale = 0.7;
            let tick = |s: &mut Scene| s.tick(1. / 120., 4480., 1440., 1., None);
            tick(&mut s);
            assert!(s.animals[0].pose.center.0 < 2560.);
            for _ in 0..64 {
                tick(&mut s);
            }
            assert!(
                s.animals[0].pose.center.0 > 2560.,
                "stuck at seam: {species:?}"
            );
            s.pair_now();
            for _ in 0..120 * 15 {
                tick(&mut s);
            }
            assert_eq!(s.population_of(species), 5, "failed to hatch: {species:?}");
            for a in &s.animals[2..] {
                let size = a.base_len / species.reference_length();
                assert!((0.75..1.2).contains(&size) || a.large_spider());
                assert!(a.pose.length < a.base_len * s.scale);
                assert_eq!(a.canvas, Pose::size_for(a.base_len * s.scale));
            }
        }
    }

    #[test]
    fn ants_on_distant_displays_can_finish_a_meeting() {
        let mut s = Scene::new(9);
        s.select(Some(Species::Ant));
        s.set_count(2);
        s.set_breeding(false);
        s.scale = 0.7;
        s.set_displays(&[(0., 0., 3840., 2160.), (3840., 0., 7680., 2160.)]);
        let tick = |s: &mut Scene| s.tick(1. / 60., 7680., 2160., 1., None);
        tick(&mut s);
        s.animals[0].motion.x = 100.;
        s.animals[0].motion.y = 100.;
        s.animals[1].motion.x = 7000.;
        s.animals[1].motion.y = 2000.;
        s.pair_now();
        for _ in 0..60 * 21 {
            tick(&mut s);
        }
        assert_eq!(s.population_of(Species::Ant), 5);
    }

    #[test]
    fn first_adult_walks_over_the_seam_and_no_eggs_land_in_gaps() {
        for seed in 1..9 {
            let mut scene = Scene::new(seed);
            scene.set_displays(&[(0., 0., 2560., 1440.), (2560., 0., 4480., 1200.)]);
            let mut crossed = false;
            let mut last_x = 0.0;
            for frame in 0..60 * 24 {
                scene.tick(1.0 / 60.0, 4480., 1440., 1.25, None);
                let x = scene.animals[0].pose.center.0;
                if frame > 0 && last_x < 2560.0 && x >= 2560.0 && x - last_x < 34.0 {
                    crossed = true;
                }
                last_x = x;
                for a in &scene.animals {
                    let p = a.pose.center;
                    assert!(p.0 < 2560.0 || p.1 < 1200.0);
                }
                if let Some(egg) = scene.cycle.egg() {
                    assert!(egg.center.0 < 2560.0 || egg.center.1 < 1200.0);
                }
            }
            assert!(crossed, "did not cross for seed {seed}");
            assert!(scene.count >= 6, "no offspring for seed {seed}");
        }
    }
    #[test]
    fn valid_premultiplied_pixels_and_motion_at_rest() {
        let mut scene = Scene::new(99);
        scene.count = 1;
        scene.tick(1.0 / 60.0, 1920.0, 1080.0, 1.0, None);
        let n = scene.size(0) as usize;
        let mut buffer = vec![0; n * n];
        scene.paint(0, &mut buffer);
        assert!(buffer.iter().filter(|&&p| p >> 24 > 230).count() > 900);
        for &p in &buffer {
            for s in [0, 8, 16] {
                assert!(((p >> s) & 255) <= p >> 24);
            }
        }
        let old = buffer.clone();
        scene.animals[0].pose.time += 0.4;
        scene.paint(0, &mut buffer);
        assert_ne!(old, buffer);
    }

    #[test]
    fn change_screen_density_and_population() {
        let mut scene = Scene::new(21);
        scene.scatter();
        scene.tick(0.017, 1600.0, 900.0, 1.0, None);
        assert_eq!(scene.animals.len(), 3);
        let before = scene.size(0);
        scene.count = 12;
        scene.tick(0.017, 3840.0, 2160.0, 2.0, None);
        assert_eq!(scene.animals.len(), 12);
        assert!((scene.size(0) - 2 * before).abs() < 8);
        scene.count = 1;
        scene.tick(0.017, 1280.0, 720.0, 1.0, None);
        assert_eq!(scene.animals.len(), 1);
    }
}
