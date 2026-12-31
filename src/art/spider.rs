//! A banded wolf spider. Long guard hairs and abdominal chevrons stay
//! attached to the animal; the light remains fixed above the desktop.
use super::bugs::{cast, dome, foot, ground, joint, key, rgb, tube};
use super::raster::{Canvas, V};
use super::Pose;
use std::f32::consts::TAU;

const INK: u32 = 0x130e0b;
const SABLE: u32 = 0x3a2a20;
const FAWN: u32 = 0xbc9461;
const WIDTHS: [f32; 6] = [0.052, 0.043, 0.038, 0.031, 0.021, 0.012];

struct Leg {
    points: [V; 6],
    height: [f32; 6],
    mass: f32,
    seed: usize,
}

impl Leg {
    fn solve(p: &Pose, i: usize) -> Self {
        let side = if i < 4 { -1. } else { 1. };
        let n = i % 4;
        // Adjacent legs alternate, with a slight wave travelling forwards.
        let (dx, air) = foot(p, side, [0.061, 0.537, 0.021, 0.498][n]);
        let (root, knee, rest, toe) = match n {
            0 => (
                V(0.302, 0.09),
                V(0.619, 0.511),
                V(0.941, 0.463),
                V(1.143, 0.399),
            ),
            1 => (
                V(0.232, 0.139),
                V(0.328, 0.607),
                V(0.548, 0.808),
                V(0.708, 0.956),
            ),
            2 => (
                V(0.137, 0.130),
                V(-0.048, 0.607),
                V(-0.268, 0.815),
                V(-0.387, 0.943),
            ),
            _ => (
                V(0.063, 0.077),
                V(-0.408, 0.538),
                V(-0.788, 0.580),
                V(-1.047, 0.557),
            ),
        };
        let probe = if n == 0 {
            (1. - p.activity) * 0.035 * (p.time * (2.4 + side * 0.3) + side).sin()
        } else {
            0.
        };
        let drift = V(dx + probe, -air * 0.065 - probe * 0.40);
        let ankle = rest + drift;
        let knee = joint(root, knee, rest, ankle, air);
        let cap = knee + (ankle - knee).unit() * 0.080;
        let toe = toe + drift;
        let metatarsus = ankle + (toe - ankle) * 0.69;
        let lift = air * 0.085;
        let high = 0.225 + lift * 0.77;
        Self {
            points: [root, knee, cap, ankle, metatarsus, toe].map(|q| V(q.0, side * q.1)),
            height: [0.085, high, high - 0.018, 0.042 + lift, 0.012 + lift, lift],
            mass: [1.02, 0.94, 0.91, 1.04][n] * (0.85 + p.maturity * 0.15),
            seed: i * 59,
        }
    }

    fn shadow(&self, c: &mut Canvas) {
        for (i, pair) in self.points.windows(2).enumerate() {
            cast(
                c,
                pair[0],
                pair[1],
                (self.height[i], self.height[i + 1]),
                WIDTHS[i] * self.mass,
            );
        }
    }

    fn paint(&self, c: &mut Canvas) {
        let sun = key(c);
        for (i, pair) in self.points.windows(2).enumerate() {
            let (a, b) = (pair[0], pair[1]);
            let (ra, rb) = (WIDTHS[i] * self.mass, WIDTHS[i + 1] * self.mass);
            let dir = (b - a).unit();
            let normal = dir.perp();
            let light = normal.dot(sun);
            let span = b - a;
            // Fine setae point toward the tip of each segment. Their spacing,
            // length and color are static across frames, even at low speed.
            let count = if c.length > 66. {
                [21, 2, 14, 7, 3][i]
            } else {
                [11, 1, 7, 4, 1][i]
            };
            for j in 0..count {
                let k = self.seed + i * 23 + j;
                let t = (j as f32 + noise(k) * 0.73) / count as f32;
                let sign = if j % 2 == 0 { -1. } else { 1. };
                let r = ra + t * (rb - ra);
                let edge = a + span * t + normal * (sign * r * 0.74);
                let tip = edge
                    + (dir * (0.61 + noise(k + 3)) + normal * sign) * (r * (0.56 + noise(k + 8)));
                let col = if k.is_multiple_of(7) { 0x876442 } else { SABLE };
                c.stroke(edge, tip, 0.0063, 0.0015, col, 0.85);
            }
            // Curved highlights and irregular annulations follow the limb.
            let (ra, rb) = (ra * c.length, rb * c.length);
            let skew = (noise(self.seed + 7 * i) - 0.5) * 0.14;
            tube(
                c,
                c.screen(a),
                c.screen(b),
                ra.max(rb) + 0.6,
                |t, lateral, d2| {
                    let r = ra + t * (rb - ra);
                    let alpha = (r + 0.5 - d2.sqrt()).min(1.).min(1.8 * r);
                    if alpha <= 0. {
                        return (0, 0.);
                    }
                    let x = (lateral / r).clamp(-1., 1.);
                    let u = t + x * skew + 0.04 * x * x;
                    let band = match i {
                        0 => ((u - 0.28).abs() * 4.1).min((u - 0.79).abs() * 7.0),
                        1 => (u - 0.46).abs() * 1.9,
                        2 => ((u - 0.16).abs() * 7.2).min((u - 0.67).abs() * 4.2),
                        _ => (u - 0.37).abs() * 3.9,
                    };
                    let tone = (1.0 - band).max(0.) * if i == 4 { 0.28 } else { 1. };
                    let diffuse = (1.0 - 0.68 * x * x + 0.36 * x * light).max(0.20);
                    let shine = 22. / (1. + 28. * (x - light * 0.44).powi(2));
                    let k = ((1. - t) * 8.).clamp(0.53, 1.) * diffuse;
                    (
                        rgb(
                            (55. + 127. * tone) * k + shine,
                            (39. + 99. * tone) * k + shine * 0.85,
                            (27. + 70. * tone) * k + 0.73 * shine,
                        ),
                        alpha,
                    )
                },
            );
        }
        let [_, knee, _, _, _, toe] = self.points;
        c.stroke(knee, knee, 0.037 * self.mass, 0.037 * self.mass, INK, 0.74);
        let lit = knee + sun * 0.021;
        c.stroke(lit, lit, 0.011, 0.011, 0xb59970, 0.62);
        for sign in [-1., 1.] {
            let axis = (toe - self.points[4]).unit();
            c.stroke(
                toe,
                toe + axis * 0.024 + axis.perp() * (0.009 * sign),
                0.008,
                0.002,
                INK,
                1.,
            );
        }
    }
}

fn noise(i: usize) -> f32 {
    let h = (i as u32).wrapping_mul(0x9e3779b9);
    ((h ^ h.rotate_left(13)).wrapping_mul(0x85ebca6b) >> 16) as f32 / 65536.
}

fn fur(c: &mut Canvas, center: V, radius: V, count: usize) {
    for i in 0..count {
        let theta = (i as f32 + 0.72 * noise(i)) * TAU / count as f32;
        let n = V::angle(theta);
        let q = V(radius.0 * n.0, radius.1 * n.1);
        let dir = n - V(0.55, 0.) + n.perp() * (noise(i + 82) - 0.5);
        let a = center + q * 0.91;
        let b = center + q + dir * (0.019 + 0.050 * noise(i + 34));
        c.stroke(
            a,
            b,
            0.0068,
            0.001,
            if i % 5 == 0 { FAWN } else { SABLE },
            0.86,
        );
    }
}

fn body(c: &mut Canvas, p: &Pose, abdomen: V, radius: V) {
    let light = key(c);
    let tone = p.tint * (1.25 - 0.25 * p.maturity);
    let carapace = V(0.204, 0.);
    let head_size = V(0.239, 0.208);
    fur(c, abdomen, radius, 92);
    fur(c, carapace, head_size, 66);
    dome(c, abdomen, radius, |x, y, z| {
        // A lance on the front half, then successively smaller, paired
        // V-shaped markings and a pale lateral fringe on the rear.
        let u = y.abs();
        let v = (x - u * 0.71 + 0.043 * (y * 19.).sin()) * 3.25;
        let bar = ((v - v.round()).abs() - 0.27).max(0.) * 4.3;
        let taper = (1.0 - (x + 0.14).max(0.) * 5.).max(0.);
        let spear = (1.0 - ((u - 0.235 + (x - 0.39).abs() * 0.49) * 8.8).abs()).max(0.);
        let fringe = (1. - (u - 0.68).abs() * 5.4).max(0.);
        let pattern = (0.92 * bar * taper + spear * (1. - taper) + 0.50 * fringe).min(1.);
        let diffuse = (0.30 + 0.68 * z + 0.31 * V(x, y).dot(light)).max(0.18);
        let shade = tone * diffuse;
        let warm = pattern * shade;
        rgb(
            63. * shade + 134. * warm,
            45. * shade + 111. * warm,
            33. * shade + 75. * warm,
        )
    });
    dome(c, carapace, head_size, |x, y, z| {
        let q = y.abs();
        let stripe = (1. - (q - 0.135 + x * 0.12).max(0.) * 7.2).max(0.);
        let lateral = (1. - (q - 0.71 + x * 0.08).abs() * 8.6).max(0.);
        let groove = ((x + 0.22) * (20. - 9. * q)).cos() * 0.12;
        let value = (0.36 + 0.74 * z + V(x, y).dot(light) * 0.35 + groove).max(0.20);
        let mask = 1.0 - ((x - 0.48) * 2.25).clamp(0., 0.83);
        let shade = value * tone * mask;
        let tan = (stripe * 0.83 + lateral * 0.95) * shade;
        rgb(
            64. * shade + 116. * tan,
            43. * shade + 101. * tan,
            29. * shade + 73. * tan,
        )
    });
    // Short high-contrast hairs catch the light across the velvety back.
    for i in 0..92 {
        let angle = V::angle(2.39996 * i as f32);
        let pos = angle * (0.12 + noise(i + 9) * 0.86);
        let (center, r) = if i < 53 {
            (abdomen, radius)
        } else {
            (carapace, head_size)
        };
        let a = center + V(pos.0 * r.0, pos.1 * r.1);
        let d = (angle - V(1.16, 0.)) * 0.019;
        let (color, opacity) = if i % 3 == 1 {
            (0xe2c79d, 0.62)
        } else {
            (INK, 0.78)
        };
        c.stroke(a, a + d, 0.006, 0.001, color, opacity);
    }
    for side in [-1., 1.] {
        for (x, y, r) in [
            (0.306, 0.105, 0.021),
            (0.372, 0.046, 0.035),
            (0.416, 0.014, 0.012),
            (0.410, 0.047, 0.011),
        ] {
            let eye = V(x, y * side);
            c.stroke(eye, eye, r * 1.17, r * 1.17, 0x25180e, 1.);
            c.stroke(eye, eye, r, r, 0x060507, 1.);
            let gleam = eye + light * (r * 0.34);
            c.stroke(gleam, gleam, r * 0.34, r * 0.34, 0xf8e5bc, 0.96);
        }
    }
}

pub(super) fn draw(c: &mut Canvas, p: &Pose) {
    let abdomen = V(-0.242, 0.028 * p.lag + 0.009 * p.phase.sin() * p.activity);
    let radius = V(0.270, 0.197 + (1. - p.maturity) * 0.039);
    let legs: [Leg; 8] = std::array::from_fn(|i| Leg::solve(p, i));
    ground(c, abdomen, radius);
    ground(c, V(0.214, 0.), V(0.251, 0.217));
    for leg in &legs {
        leg.shadow(c);
    }
    for leg in &legs {
        leg.paint(c);
    }
    // Spinnerets, chelicerae, and the two short, independently moving palps.
    for side in [-1., 1.] {
        let base = abdomen + V(-0.21, side * 0.029);
        c.stroke(base, base - V(0.087, 0.), 0.024, 0.012, SABLE, 1.);
        let twitch = (p.time * (6.1 + side * 0.84) + side * 1.8).sin() * 0.028;
        let a = V(0.355, side * 0.083);
        let b = V(0.491, side * (0.189 + twitch));
        let tip = V(0.595 + twitch, side * (0.124 + twitch));
        cast(c, b, tip, (0.10, 0.028), 0.029);
        c.stroke(a, b, 0.046, 0.027, INK, 1.);
        c.stroke(a, b, 0.031, 0.017, 0x725039, 0.89);
        c.stroke(b, tip, 0.028, 0.035, INK, 1.);
        c.stroke(b, tip, 0.017, 0.014, 0x765438, 0.85);
        c.stroke(
            V(0.356, side * 0.049),
            V(0.475, side * 0.038),
            0.052,
            0.034,
            INK,
            1.,
        );
        c.stroke(
            V(0.424, side * 0.044),
            V(0.476, side * 0.043),
            0.024,
            0.010,
            0x82472c,
            0.94,
        );
    }
    body(c, p, abdomen, radius);
}
