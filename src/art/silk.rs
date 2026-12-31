//! A corner web is a continuous walking route. The frame and each spoke
//! exist before the spider can attach a strand of the inner spiral to them.
use super::raster::{blend, V};
use crate::motion::Rng;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Frame,
    Spoke,
    Spiral,
    Walk,
}

pub(crate) struct Pass {
    pub a: V,
    pub b: V,
    bow: V,
    // Fractions of the hub displacement at the two endpoints.
    pull: V,
    kind: Kind,
    glint: f32,
}

impl Pass {
    pub fn tie_time(&self) -> f32 {
        match self.kind {
            Kind::Frame | Kind::Spoke => 0.035 + self.glint * 0.071,
            _ => 0.,
        }
    }
    pub fn walking(&self) -> bool {
        self.kind == Kind::Walk
    }
}

pub(crate) struct Mesh {
    pub passes: Vec<Pass>,
    pub hub: V,
    pub displacement: V,
}

impl Mesh {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng(seed);
        let hub = V(rng.uniform(0.259, 0.294), rng.uniform(0.246, 0.281));
        // The long bridge spans the open side of the corner. Shorter
        // supporting lines reach both walls. Zero coordinates are fixed.
        let mut rim = [
            V(0.95, 0.),
            V(0.716, 0.161),
            V(0.546, 0.262),
            V(0.455, 0.329),
            V(0.398, 0.393),
            V(0.325, 0.468),
            V(0.238, 0.564),
            V(0.161, 0.712),
            V(0., 0.916),
            V(0.061, 0.490),
            V(0., 0.375),
            V(0.05, 0.239),
            V(0., 0.099),
            V(0.065, 0.057),
            V(0.119, 0.),
            V(0.246, 0.051),
            V(0.39, 0.),
            V(0.497, 0.058),
        ];
        for v in &mut rim {
            for k in [&mut v.0, &mut v.1] {
                if *k != 0. {
                    *k += rng.uniform(-0.013, 0.013);
                }
            }
        }
        const TURNS: usize = 5;
        let mut passes = Vec::with_capacity((TURNS + 3) * rim.len());
        let mut prev = rim[0];
        let mut follow = 0.;
        let mut line = |end: V, pull: f32, kind: Kind, slack: f32, glint: f32| {
            let chord = end - prev;
            let mid = (end + prev) * 0.5;
            let n = chord.unit().perp();
            let bow = n * (slack * chord.dot(chord).sqrt() * n.dot(hub - mid).signum());
            passes.push(Pass {
                a: prev,
                b: end,
                bow,
                pull: V(follow, pull),
                kind,
                glint,
            });
            prev = end;
            follow = pull;
        };
        for i in 1..=rim.len() {
            line(
                rim[i % rim.len()],
                0.,
                Kind::Frame,
                rng.uniform(0.018, 0.055),
                rng.uniform(0.24, 0.78),
            );
        }
        // Cross the hub and continue to the opposing anchor, then take
        // one step along the existing rim. Never draw a duplicate spoke.
        let opposite = rim.len() / 2;
        let mut last = 0;
        for i in 0..opposite {
            if i != 0 {
                line(
                    rim[if i % 2 == 0 { i } else { i + opposite }],
                    0.,
                    Kind::Walk,
                    0.,
                    0.,
                );
            }
            line(hub, 1., Kind::Spoke, 0., rng.uniform(0.22, 0.86));
            last = if i % 2 == 0 { i + opposite } else { i };
            line(rim[last], 0., Kind::Spoke, 0., rng.uniform(0.22, 0.86));
        }
        // Wind inward. Each junction lies on a real spoke. Long radii
        // leave an open area between the capture spiral and the wall.
        for i in 0..=TURNS * rim.len() {
            let ray = rim[(last + i) % rim.len()] - hub;
            let length = ray.dot(ray).sqrt();
            let u = i as f32 / (TURNS * rim.len()) as f32;
            let reach = (length * 0.89).min(0.262 + length * 0.119);
            let dist = (0.044 + (reach - 0.044) * (1. - u)) * rng.uniform(0.96, 1.04);
            let kind = if i == 0 { Kind::Walk } else { Kind::Spiral };
            line(
                hub + ray * (dist / length),
                1. - dist / length,
                kind,
                rng.uniform(0.047, 0.124),
                rng.uniform(0.17, 0.84),
            );
        }
        line(hub, 1., Kind::Walk, 0., 0.);
        Self {
            passes,
            hub,
            displacement: V::default(),
        }
    }

    // The free strand follows the spinnerets. Once tied off, its slack is
    // fixed, so the mesh does not shimmer as its owner moves away.
    pub fn paint(
        &self,
        pixels: &mut [u32],
        size: i32,
        sign: V,
        done: usize,
        tip: Option<V>,
        opacity: f32,
    ) {
        pixels.fill(0);
        let side = size as f32;
        let project = |v: V| {
            V(
                if sign.0 > 0. { v.0 } else { 1. - v.0 },
                if sign.1 > 0. { v.1 } else { 1. - v.1 },
            ) * side
        };
        let scale = (side / 184.).clamp(0.8, 3.);
        for (i, line) in self
            .passes
            .iter()
            .enumerate()
            .take(done + usize::from(tip.is_some()))
        {
            if line.walking() {
                continue;
            }
            let a = project(line.a + self.displacement * line.pull.0);
            let b = project(if i == done {
                tip.unwrap()
            } else {
                line.b + self.displacement * line.pull.1
            });
            let d = b - a;
            let len = d.dot(d).sqrt();
            if len < 0.2 {
                continue;
            }
            let bend = if i == done {
                V(0., 0.)
            } else {
                V(line.bow.0 * sign.0, line.bow.1 * sign.1) * side
            };
            let normal = d.unit().perp();
            let along = d * (1. / len.powi(2));
            let sag = bend.dot(normal);
            let width = match line.kind {
                Kind::Frame => 0.38,
                Kind::Spoke => 0.29,
                _ => 0.24,
            };
            let r = width * scale;
            let offset = V(0.37, 0.52).dot(normal) * scale;
            let half = 0.61 + 2. * scale;
            // Rasterize a quadratic in small, disjoint intervals of its
            // longitudinal coordinate. No overlapping round caps: a single
            // uninterrupted hairline, with no dark dots at subdivisions.
            let steps = (len / 14.).ceil() as usize;
            let mut start = a;
            for j in 1..=steps {
                let t0 = (j - 1) as f32 / steps as f32;
                let t1 = j as f32 / steps as f32;
                let end = a + d * t1 + bend * (4. * t1 * (1. - t1));
                let left = ((start.0.min(end.0) - half) as i32).max(0);
                let right = ((start.0.max(end.0) + half).ceil() as i32).min(size);
                let top = ((start.1.min(end.1) - half) as i32).max(0);
                let bottom = ((start.1.max(end.1) + half).ceil() as i32).min(size);
                for y in top..bottom {
                    for x in left..right {
                        let q = V(x as f32 + 0.5, y as f32 + 0.5) - a;
                        let t = q.dot(along);
                        if t < t0 || t >= t1 {
                            continue;
                        }
                        let dist = q.dot(normal) - sag * 4. * t * (1. - t);
                        if dist.abs() > half {
                            continue;
                        }
                        let glint = (1. + 128. * (t - line.glint).powi(2)).recip();
                        let w = r * (0.84 + 0.3 * line.glint + 0.13 * glint);
                        let coverage =
                            |z: f32, w: f32| (0.5 + w - z.abs()).clamp(0., 1.).min(2. * w);
                        let dst = &mut pixels[(y * size + x) as usize];
                        let shade = coverage(dist - offset, w * 1.38);
                        blend(dst, 0x263442, shade * opacity * (0.40 - 0.10 * glint));
                        let sheen = coverage(dist, w);
                        blend(dst, 0xe6eff7, sheen * opacity * (0.49 + 0.43 * glint));
                    }
                }
                start = end;
            }
        }
    }
}
