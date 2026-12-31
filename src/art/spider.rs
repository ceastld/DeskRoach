//! Field wolf spider. Photographic color is sampled on two rounded body
//! sections and eight articulated legs, all lit in the desktop's frame.
use super::bugs::{cast, foot, ground, key, rgb, tube};
use super::raster::{blend, Canvas, V};
use super::texture::{Level, Texture};
use super::Pose;
use std::sync::OnceLock;

static PELT: OnceLock<Texture> = OnceLock::new();
const MAP: f32 = 1. / 1254.;
const INK: u32 = 0x291910;

// Source coordinates on the four upper legs, from coxa towards tarsus.
// Only surface color comes from here. Each segment has its own radius,
// length, light direction, height and shadow.
const STRIPS: [[V; 6]; 4] = [
    [
        V(728., 502.),
        V(846., 414.),
        V(889., 380.),
        V(1000., 301.),
        V(1150., 224.),
        V(1225., 197.),
    ],
    [
        V(660., 491.),
        V(729., 370.),
        V(753., 312.),
        V(810., 216.),
        V(893., 110.),
        V(938., 51.),
    ],
    [
        V(579., 505.),
        V(534., 387.),
        V(501., 312.),
        V(431., 218.),
        V(345., 115.),
        V(292., 57.),
    ],
    [
        V(499., 508.),
        V(367., 410.),
        V(305., 355.),
        V(227., 306.),
        V(101., 254.),
        V(25., 225.),
    ],
];
const RADIUS: [f32; 6] = [0.044, 0.036, 0.035, 0.024, 0.014, 0.007];

fn noise(i: usize) -> f32 {
    let h = (i as u32).wrapping_mul(0x9e3779b9);
    ((h ^ h.rotate_left(13)).wrapping_mul(0x85ebca6b) >> 16) as f32 / 65536.
}

struct Leg {
    points: [V; 6],
    height: [f32; 6],
    mass: f32,
    index: usize,
}

const HIP: f32 = 0.085;
const ANKLE: f32 = 0.048;

// The knee lies on the intersection of spheres around the hip and ankle.
// Resolve in the sagittal plane of the reach, with a sideways pole to
// retain each leg's natural bend as a foot plants or lifts off the floor.
fn hinge(root: V, knee: V, rest: V, target: V, lift: f32) -> (V, f32) {
    let high = 0.333;
    let femur = knee - root;
    let shin = rest - knee;
    let first = femur.dot(femur) + (high - HIP).powi(2);
    let second = shin.dot(shin) + (high - ANKLE).powi(2);
    let d = target - root;
    let dz = ANKLE + lift - HIP;
    let dist = (d.dot(d) + dz * dz).sqrt();
    let dir = d.unit();
    let cos = d.dot(dir) / dist;
    let sin = dz / dist;
    let along = (first - second + dist * dist) / (2. * dist);
    let radius = (first - along * along).max(0.).sqrt();
    let u = (rest - root).unit();
    let pole = V(femur.dot(u.perp()), high - HIP + 0.019).unit();
    let pole = pole * radius;
    let joint = root + dir * (along * cos - pole.1 * sin) + dir.perp() * pole.0;
    (joint, HIP + along * sin + pole.1 * cos)
}

impl Leg {
    fn solve(p: &Pose, i: usize) -> Self {
        let side = if i < 4 { -1. } else { 1. };
        let n = i % 4;
        let (dx, air) = foot(p, side, [0.054, 0.538, 0.008, 0.479][n]);
        let (root, knee, rest, tip) = match n {
            0 => (
                V(0.35, 0.088),
                V(0.679, 0.385),
                V(0.938, 0.303),
                V(1.14, 0.227),
            ),
            1 => (
                V(0.28, 0.129),
                V(0.436, 0.524),
                V(0.590, 0.695),
                V(0.767, 0.806),
            ),
            2 => (
                V(0.193, 0.134),
                V(0.065, 0.532),
                V(-0.112, 0.774),
                V(-0.247, 0.926),
            ),
            _ => (
                V(0.105, 0.089),
                V(-0.295, 0.435),
                V(-0.716, 0.531),
                V(-1.052, 0.562),
            ),
        };
        // Brief unilateral probing, then a long, nearly motionless wait.
        let beat = (p.time * (1.51 + side * 0.17) + side * 1.8)
            .cos()
            .max(0.)
            .powi(6);
        let probe = if n == 0 {
            (1. - p.activity) * 0.078 * beat
        } else {
            0.
        };
        let splay = (noise(83 + i) - 0.5) * 0.098;
        let mut lift = 0.094 * air + probe * 0.41;
        let drift = V(dx + probe - side * p.lag * 0.054, splay - lift * 0.75);
        let mut ankle = rest + drift;
        let mut toe = tip + drift + V(-lift * 0.17, splay * 0.55 - lift * 0.15);
        if p.bite > 0.0 && n < 2 {
            // Brace with the second pair while the first pair alternates
            // between gripping and drawing the bundle towards the palps.
            let (reach, close) = grip(p, side);
            let (wrist, end, rise) = if n == 0 {
                (
                    V(0.731 + 0.081 * reach, 0.313 - 0.042 * close),
                    V(0.789 + 0.118 * reach, 0.140 - 0.075 * close),
                    0.085 + 0.046 * reach,
                )
            } else {
                (
                    V(0.623 + 0.018 * reach, 0.674),
                    V(0.827 + 0.029 * reach, 0.704),
                    0.008,
                )
            };
            let weight = p.bite;
            ankle = ankle + (wrist - ankle) * weight;
            toe = toe + (end - toe) * weight;
            lift += (rise - lift) * weight;
        }
        let (knee, high) = hinge(root, knee, rest, ankle, lift);
        let cap = knee + (ankle - knee) * 0.235;
        let metatarsus = ankle + (toe - ankle) * 0.655;
        Self {
            points: [root, knee, cap, ankle, metatarsus, toe].map(|q| V(q.0, side * q.1)),
            height: [HIP, high, high - 0.031, ANKLE + lift, 0.015 + lift, lift],
            mass: [1., 0.935, 0.87, 1.03][n] * (0.86 + p.maturity * 0.14),
            index: i,
        }
    }
    fn shadow(&self, c: &mut Canvas) {
        for (i, pair) in self.points.windows(2).enumerate() {
            cast(
                c,
                pair[0],
                pair[1],
                (self.height[i] * 0.58, self.height[i + 1] * 0.58),
                RADIUS[i] * self.mass,
            );
        }
    }

    fn paint(&self, c: &mut Canvas, level: &Level, tint: f32) {
        let sun = key(c);
        let uv = &STRIPS[self.index % 4];
        for (i, pair) in self.points.windows(2).enumerate() {
            let (a, b) = (pair[0], pair[1]);
            let (ra, rb) = (RADIUS[i] * self.mass, RADIUS[i + 1] * self.mass);
            let dir = (b - a).unit();
            let normal = dir.perp();
            let light = normal.dot(sun);
            let seed = self.index * 239 + i * 41;
            // A few isolated guard hairs break the outline. At desktop
            // sizes many of these are well below a pixel wide.
            let count = [17, 3, 12, 8, 3][i];
            for j in 0..count {
                let k = seed + j;
                let t = (j as f32 + noise(k) * 0.8) / count as f32;
                let side = if j % 2 == 0 { -1. } else { 1. };
                let r = ra + t * (rb - ra);
                let edge = a + (b - a) * t + normal * (r * side * 0.76);
                let len = if k.is_multiple_of(9) {
                    0.051
                } else {
                    0.012 + noise(k + 3) * 0.022
                };
                let end = edge + (dir * (0.24 + noise(k + 7)) + normal * side) * len;
                c.stroke(
                    edge,
                    end,
                    0.0038,
                    0.0006,
                    if k % 3 == 1 { 0x947551 } else { INK },
                    0.76,
                );
            }
            let source = uv[i + 1] - uv[i];
            let cross = source.unit().perp() * if self.index < 4 { 1. } else { -1. };
            let (ra, rb) = (ra * c.length, rb * c.length);
            let bright = tint * (0.94 + 0.09 * noise(seed + 6));
            let taper = [1., 1.07, 1., 0.97, 0.83][i];
            tube(
                c,
                c.screen(a),
                c.screen(b),
                ra.max(rb) + 0.6,
                |t, lateral, d2| {
                    let r = (ra + t * (rb - ra)) * taper;
                    let alpha = (r + 0.5 - d2.sqrt()).min(1.).min(1.9 * r);
                    if alpha <= 0. {
                        return (0, 0.);
                    }
                    let x = (lateral / r).clamp(-1., 1.);
                    let map = uv[i] + source * t + cross * (x * [22., 21., 17., 11., 6.][i]);
                    let [red, green, blue, a] = level.sample(map.0 * MAP, map.1 * MAP);
                    let edge = (1. - 0.62 * x * x + 0.28 * x * light).max(0.18);
                    let ring =
                        0.96 - (1. - 9. * (1. - t)).max(0.) * 0.51 - (1. - 13. * t).max(0.) * 0.27;
                    let k = bright * edge * ring;
                    let shade = |channel: f32, base: f32| (channel + base * (1. - a)) * k;
                    (
                        rgb(shade(red, 106.), shade(green, 78.), shade(blue, 50.)),
                        alpha,
                    )
                },
            );
        }
        let tip = self.points[5];
        c.stroke(
            tip,
            tip + (tip - self.points[4]).unit() * 0.018,
            0.009,
            0.002,
            INK,
            1.,
        );
    }
}

// Map the coat to a convex surface, letting the hair tips break the edge.
// The abdominal and thoracic ellipses exclude the fixed legs in the atlas.
fn coat(c: &mut Canvas, p: &Pose, level: &Level, center: V, radius: V, abdomen: bool) {
    let pos = c.screen(center);
    let scale = radius * c.length;
    let light = key(c);
    let tint = p.tint * (1.14 - 0.14 * p.maturity);
    let d = scale.0 * 1.13 + 1.;
    let (uv, size) = if abdomen {
        (V(351., 614.), V(215., 136.))
    } else {
        (V(680., 608.), V(139., 102.))
    };
    for y in ((pos.1 - d) as i32).max(0)..((pos.1 + d).ceil() as i32).min(c.stride) {
        for x in ((pos.0 - d) as i32).max(0)..((pos.0 + d).ceil() as i32).min(c.stride) {
            let q = V(x as f32 + 0.5, y as f32 + 0.5) - pos;
            let u = q.dot(c.axis) / scale.0;
            let v = q.dot(c.axis.perp()) / scale.1;
            let width = if abdomen {
                1. + 0.055 * u
            } else {
                1. - 0.16 * u
            };
            let dist = (u * u + (v / width).powi(2)).sqrt();
            let coverage = (0.5 + (1.015 - dist) * scale.1).clamp(0., 1.);
            if coverage < 0.001 {
                continue;
            }
            let [r, g, b, a] = level.sample(
                (uv.0 + size.0 * u) * MAP,
                (uv.1 + size.1 * v - 4. * u) * MAP,
            );
            if a < 0.015 {
                continue;
            }
            let roll = p.lag * 0.08;
            let diffuse = 0.99 + 0.23 * V(u, v + roll).dot(light) - 0.31 * dist.powi(4);
            let k = tint * diffuse.max(0.26) / a;
            let col = rgb(r * k, g * k, b * k);
            blend(
                &mut c.pixels[(y * c.stride + x) as usize],
                col,
                coverage * a,
            );
        }
    }
}

// Outward, down, then in. The two sides are staggered so one tarsus can
// keep holding while the other changes its purchase on the silk.
fn grip(p: &Pose, side: f32) -> (f32, f32) {
    let t = p.time;
    let stroke = 10.34 * t + 0.64 * (4.37 * t).sin() + side * 1.37;
    let (reach, angle) = stroke.sin_cos();
    (reach, 0.5 - 0.5 * angle)
}

fn palps(c: &mut Canvas, p: &Pose, level: &Level) {
    for side in [-1., 1.] {
        let t = p.time * (4.5 + 0.71 * side) + side;
        let flick = t.sin() * 0.023 * (0.3 + (t * 0.19).cos().max(0.));
        let root = V(0.393, side * 0.066);
        let mut joint = V(0.475, side * (0.110 + flick));
        let mut tip = V(0.577 + flick, side * (0.068 + flick));
        let (reach, close) = grip(p, side);
        let snap = (18.4 * p.time + 0.53 * (5.8 * p.time).sin() + 0.48 * side).sin();
        let bite = p.bite;
        joint = joint + (V(0.507 + 0.021 * reach, side * (0.142 - 0.037 * close)) - joint) * bite;
        tip = tip
            + (V(
                0.632 + 0.039 * reach + 0.018 * snap,
                side * (0.095 - 0.056 * close),
            ) - tip)
                * bite;
        cast(c, joint, tip, (0.096, 0.024), 0.032);
        c.stroke(root, joint, 0.035, 0.027, 0x412c1d, 1.);
        let radius = 0.036 * c.length;
        tube(
            c,
            c.screen(joint),
            c.screen(tip),
            radius + 0.65,
            |u, v, d2| {
                let r = radius * (0.8 + 0.2 * (u * 3.).sin());
                let x = (v / r).clamp(-1., 1.) * side;
                let [red, green, blue, a] =
                    level.sample((784. + 95. * u) * MAP, (543. + 10. * u - 18. * x) * MAP);
                let k = (1. - 0.51 * x * x) * p.tint;
                let opacity = (r + 0.5 - d2.sqrt()).min(1.).min(1.9 * r);
                let shade = |val: f32| (val + 59. * (1. - a)) * k;
                (rgb(shade(red), shade(green), shade(blue)), opacity)
            },
        );
        let jaw = V(
            0.518 + bite * (0.031 + 0.013 * snap),
            side * (0.028 + bite * (0.012 - 0.009 * snap)),
        );
        c.stroke(V(0.448, side * 0.031), jaw, 0.038, 0.019, INK, 1.);
        if bite > 0.0 {
            let bend = jaw + V(0.032 + 0.009 * reach, -0.009 * side) * bite;
            let hook = bend + V(0.015, -side * (0.022 + 0.009 * snap)) * bite;
            c.stroke(jaw, bend, 0.021, 0.014, 0x311b0d, bite);
            c.stroke(bend, hook, 0.014, 0.002, 0x1b0d08, bite);
            let bright = key(c) * 0.008;
            c.stroke(
                jaw + bright,
                bend + bright,
                0.006,
                0.003,
                0xb38653,
                bite * 0.77,
            );
            c.stroke(tip, tip + V(0.017, -0.029 * side), 0.015, 0.004, INK, bite);
        }
    }
}

pub(super) fn draw(c: &mut Canvas, p: &Pose) {
    let pelt =
        PELT.get_or_init(|| Texture::decode(include_bytes!(concat!(env!("OUT_DIR"), "/wolf.png"))));
    let level = pelt.level(c.length * 2.3);
    let abdomen = V(-0.224, 0.027 * p.lag + 0.006 * p.phase.sin() * p.activity);
    let radius = V(0.28, 0.176 + (1. - p.maturity) * 0.023);
    let carapace = V(0.271, 0.);
    let head = V(0.231, 0.169);
    let legs: [Leg; 8] = std::array::from_fn(|i| Leg::solve(p, i));
    ground(c, abdomen, radius);
    ground(c, carapace, head);
    for leg in &legs {
        leg.shadow(c);
    }
    let hair = pelt.level(c.length * 3.5);
    for leg in &legs {
        leg.paint(c, hair, p.tint);
    }
    palps(c, p, hair);
    for i in 0..107 {
        let n = V::angle((i as f32 + noise(i + 8)) * std::f32::consts::TAU / 107.);
        let a = abdomen + V(radius.0 * n.0, radius.1 * n.1);
        let tip =
            a + (n - V(0.71, 0.) + n.perp() * (noise(i + 73) - 0.5)) * (0.007 + noise(i) * 0.018);
        c.stroke(
            a - n * 0.019,
            tip,
            0.004,
            0.0008,
            if i % 3 == 0 { 0xa69075 } else { INK },
            0.76,
        );
    }
    coat(c, p, level, carapace, head, false);
    coat(c, p, level, abdomen, radius, true);
    let light = key(c);
    for side in [-1., 1.] {
        for (x, y, r) in [(0.436, 0.061, 0.013), (0.471, 0.023, 0.016)] {
            let pos = V(x, y * side);
            c.stroke(pos, pos, r, r, 0x120e0a, 0.94);
            let spot = pos + light * (r * 0.43);
            c.stroke(spot, spot, r * 0.38, r * 0.38, 0xeee6cf, 0.86);
        }
    }
}
