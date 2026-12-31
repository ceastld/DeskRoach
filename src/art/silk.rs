//! A corner web is a continuous walking route. The frame and each spoke
//! exist before the spider can attach a strand of the inner spiral to them.
use super::raster::{blend, V};
use crate::motion::Rng;

const REFERENCE_SIDE: f32 = 184.;
const SPIRAL_RADIUS: f32 = 0.24;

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

// Earliest time at which a moving disk touches the segment [a, b].
// Sweep the center against the side of the capsule, then its round ends.
fn entry(from: V, travel: V, radius: f32, a: V, b: V) -> f32 {
    let edge = b - a;
    let len2 = edge.dot(edge);
    let rel = from - a;
    let closest = rel - edge * (rel.dot(edge) / len2.max(1e-16)).clamp(0., 1.);
    if closest.dot(closest) <= radius * radius {
        return 0.;
    }
    let speed2 = travel.dot(travel);
    if speed2 == 0. {
        return f32::INFINITY;
    }
    let normal = edge.perp();
    let height = rel.dot(normal);
    let rate = travel.dot(normal);
    let gap = height.abs() - radius * len2.sqrt();
    if gap >= 0. && height * rate < 0. {
        let t = gap / rate.abs();
        let u = (rel + travel * t).dot(edge);
        if (0.0..=len2).contains(&u) {
            return t;
        }
    }
    let mut first = f32::INFINITY;
    for q in [a - from, b - from] {
        let along = q.dot(travel);
        let chord2 = radius * radius * speed2 - q.dot(travel.perp()).powi(2);
        if along > 0. && chord2 >= 0. {
            first = first.min((along - chord2.sqrt()).max(0.) / speed2);
        }
    }
    first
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

    /// First contact with a capture thread, in unmirrored corner coordinates.
    /// Return the fly's center, not the nearest point on the thread.
    pub fn snag(&self, from: V, to: V, radius: f32) -> Option<V> {
        let radius = radius.max(0.) + SPIRAL_RADIUS / REFERENCE_SIDE;
        let travel = to - from;
        let mut first = f32::INFINITY;
        for line in &self.passes {
            if line.kind != Kind::Spiral {
                continue;
            }
            let a = line.a + self.displacement * line.pull.0;
            let b = line.b + self.displacement * line.pull.1;
            // Reject distant strands before evaluating the curved centerline.
            let pad = radius + line.bow.0.abs() + line.bow.1.abs();
            if a.0.min(b.0) > from.0.max(to.0) + pad
                || a.0.max(b.0) < from.0.min(to.0) - pad
                || a.1.min(b.1) > from.1.max(to.1) + pad
                || a.1.max(b.1) < from.1.min(to.1) - pad
            {
                continue;
            }
            let d = b - a;
            if d.dot(d) < (0.2 / REFERENCE_SIDE).powi(2) {
                continue;
            }
            let normal = d.unit().perp();
            let sag = line.bow.dot(normal);
            // The painter measures sag perpendicular to the displaced chord.
            // A quadratic split into N chords has error at most |sag| / N².
            let steps = (sag.abs() / 0.00025).sqrt().ceil().max(1.) as usize;
            let mut start = a;
            for j in 1..=steps {
                let t = j as f32 / steps as f32;
                let end = a + d * t + normal * (sag * 4. * t * (1. - t));
                first = first.min(entry(from, travel, radius, start, end));
                if first == 0. {
                    return Some(from);
                }
                start = end;
            }
        }
        (first <= 1.).then(|| from + travel * first)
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
        let scale = (side / REFERENCE_SIDE).clamp(0.8, 3.);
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
                _ => SPIRAL_RADIUS,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn thread(a: V, b: V) -> Pass {
        Pass {
            a,
            b,
            bow: V::default(),
            pull: V::default(),
            kind: Kind::Spiral,
            glint: 0.5,
        }
    }

    fn mesh(passes: Vec<Pass>) -> Mesh {
        Mesh {
            passes,
            hub: V::default(),
            displacement: V::default(),
        }
    }

    #[test]
    fn flight_hits_the_first_strand_in_either_direction() {
        let net = mesh(vec![
            thread(V(0.75, 0.3), V(0.75, 0.7)),
            thread(V(0.25, 0.3), V(0.25, 0.7)),
        ]);
        let (a, b) = (V(-0.5, 0.5), V(1.5, 0.5));
        let pad = 0.02 + SPIRAL_RADIUS / REFERENCE_SIDE;
        let left = net.snag(a, b, 0.02).unwrap();
        let right = net.snag(b, a, 0.02).unwrap();
        assert!((left.0 - (0.25 - pad)).abs() < 0.00001);
        assert!((right.0 - (0.75 + pad)).abs() < 0.00001);
        assert!(net.snag(a, V(0.22, 0.5), 0.02).is_none());
    }

    #[test]
    fn a_wing_can_brush_the_endpoint_of_a_parallel_strand() {
        let net = mesh(vec![thread(V(0.25, 0.20), V(0.75, 0.20))]);
        let a = V(0.1, 0.23);
        let b = V(0.9, 0.23);
        assert!(net.snag(a, b, 0.02).is_none());
        let hit = net.snag(a, b, 0.04).unwrap();
        let r = 0.04 + SPIRAL_RADIUS / REFERENCE_SIDE;
        let x = 0.25 - (r * r - 0.03 * 0.03).sqrt();
        assert!((hit.0 - x).abs() < 0.00001 && hit.1 == a.1);
        let inside = V(0.4, 0.23);
        assert_eq!(net.snag(inside, b, 0.04).unwrap().0, inside.0);
    }

    #[test]
    fn contact_follows_the_displaced_quadratic_not_its_chord() {
        let mut strand = thread(V(0.1, 0.2), V(0.9, 0.2));
        strand.pull = V(0., 1.);
        strand.bow = V(0., 0.08);
        let mut net = mesh(vec![strand]);
        let old = V(0.5, 0.28);
        assert!(net.snag(old, old, 0.).is_some());
        assert!(net.snag(V(0.5, 0.2), V(0.5, 0.25), 0.).is_none());
        net.displacement = V(0., 0.2);
        assert!(net.snag(old, old, 0.01).is_none());
        let normal = V(-0.2, 0.8).unit();
        let midpoint = V(0.5, 0.3) + normal * (0.08 * normal.1);
        assert!(net.snag(midpoint, midpoint, 0.).is_some());
    }

    #[test]
    fn the_frame_bare_spokes_and_open_hub_do_not_catch_flies() {
        for seed in 0..20 {
            let net = Mesh::new(seed);
            let rim = net.passes[0].a;
            let along_spoke = rim + (net.hub - rim) * 0.3;
            assert!(net.snag(rim, along_spoke, 0.012).is_none());
            assert!(net.snag(net.hub, net.hub, 0.006).is_none());
            assert!(net.snag(V(0.66, 0.71), V(0.8, 0.85), 0.015).is_none());
            assert!(net.snag(along_spoke, net.hub, 0.012).is_some());
        }
    }
}
