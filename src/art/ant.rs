//! Black garden ant. Gait, feelers and the projected shadows are evaluated
//! independently of the dorsal body texture, in units of one body length.
use super::bugs::{cast, foot, ground, joint, key, rgb, tube};
use super::raster::{Canvas, V};
use super::Pose;

pub(super) fn head_angle(p: &Pose) -> f32 {
    0.085 * p.lag + 0.035 * (p.time * 5.1).sin()
}

pub(super) fn abdomen_angle(p: &Pose) -> f32 {
    -0.145 * p.lag - 0.034 * p.phase.sin() * p.activity
}

const DARK: u32 = 0x1e140e;
const AMBER: u32 = 0x905f34;
const WIDTH: [f32; 6] = [0.020, 0.017, 0.017, 0.012, 0.009, 0.005];

// Give the femur and tibia round profiles. The narrow highlight follows the
// light in screen space and softens as the shaft becomes subpixel in width.
fn shaft(c: &mut Canvas, a: V, b: V, r: f32, bulge: f32) {
    let light = key(c).dot((b - a).unit().perp());
    let radius = (r * c.length).max(0.29);
    let detail = radius.min(1.);
    tube(
        c,
        c.screen(a),
        c.screen(b),
        radius * (1. + bulge) + 0.6,
        |t, across, d2| {
            let belly = 4. * t * (1. - t);
            let width = radius * (1. + belly * bulge);
            let coverage = (width + 0.5 - d2.sqrt()).min(1.8 * width);
            if coverage <= 0. {
                return (0, 0.);
            }
            let n = (across / width).clamp(-1., 1.);
            let diffuse = (0.93 + detail * (0.48 * n * light - 0.64 * n * n)).max(0.16);
            let shine = detail * 52. * belly / (1. + 31. * (n - light * 0.47).powi(2));
            let amber = (1. - (t - 0.83).abs() * 7.).max(0.);
            let tone = diffuse * (0.65 + 0.35 * belly);
            (
                rgb(
                    (56. + 76. * amber) * tone + shine,
                    (36. + 48. * amber) * tone + shine * 0.91,
                    (23. + 23. * amber) * tone + shine * 0.72,
                ),
                coverage,
            )
        },
    );
}

struct Leg {
    q: [V; 6],
    z: [f32; 6],
    side: f32,
    mass: f32,
}

impl Leg {
    fn solve(p: &Pose, i: usize) -> Self {
        let side = if i < 3 { -1. } else { 1. };
        let n = i % 3;
        let (hip, knee, rest, tip) = match n {
            0 => (
                V(0.203, 0.038),
                V(0.235, 0.249),
                V(0.384, 0.305),
                V(0.488, 0.371),
            ),
            1 => (
                V(0.116, 0.033),
                V(-0.031, 0.258),
                V(0.027, 0.432),
                V(0.053, 0.551),
            ),
            _ => (
                V(0.019, 0.027),
                V(-0.199, 0.263),
                V(-0.449, 0.342),
                V(-0.604, 0.437),
            ),
        };

        // Alternating tripods. At a slower pace the forefoot touches down a
        // little later. Stance is linear, while the returning foot folds in.
        let idle = 1. - p.activity;
        let phase = [0.048, 0.518, 0.][n] * (1. + 0.06 * idle);
        let (dx, air) = foot(p, side, phase);
        let probe = if n == 0 {
            let t = p.time * (3.42 + side * 0.37) + side * 1.7;
            idle * t.sin().max(0.).powi(8)
        } else {
            0.
        };
        let lift = air * [0.074, 0.056, 0.061][n] + probe * 0.072;
        let drift = V(
            0.94 * dx + 0.046 * probe,
            -0.59 * lift + p.lag * side * tip.0 * 0.073,
        );
        let ankle = rest + drift;
        let coxa = hip + (knee - hip).unit() * 0.058;
        let knee = joint(coxa, knee, rest, ankle, air);
        // The long first tarsomere folds under the tibia during recovery.
        let toe = tip + drift - (tip - rest).unit() * (lift * 0.41);
        let heel = ankle + (ankle - knee).unit() * (0.054 - 0.19 * lift);
        let q = [hip, coxa, knee, ankle, heel, toe].map(|v| V(v.0, side * v.1));
        Self {
            q,
            side,
            mass: [0.93, 0.96, 1.06][n],
            z: [
                0.067,
                0.077,
                0.158 + 0.45 * lift,
                0.028 + lift,
                0.009 + lift,
                lift,
            ],
        }
    }

    fn shadow(&self, c: &mut Canvas) {
        for (i, pair) in self.q.windows(2).enumerate() {
            cast(c, pair[0], pair[1], (self.z[i], self.z[i + 1]), WIDTH[i]);
        }
    }

    fn paint(&self, c: &mut Canvas) {
        let [hip, coxa, knee, ankle, heel, toe] = self.q;
        let k = self.mass;
        c.stroke(hip, coxa, 0.021, 0.016, DARK, 1.);
        shaft(c, coxa, knee, 0.015 * k, 0.57);
        shaft(c, knee, ankle, 0.012 * k, 0.18);
        c.stroke(knee, knee, 0.017 * k, 0.017 * k, DARK, 0.91);
        let rim = knee + key(c) * 0.008;
        c.stroke(rim, rim, 0.006, 0.006, AMBER, 0.82);

        // Sparse, backward-leaning tibial hairs and a longer apical spur.
        let s = ankle - knee;
        let dir = s.unit();
        let outer = dir.perp() * self.side;
        for (t, h) in [
            (0.23, 0.024),
            (0.44, 0.033),
            (0.60, 0.029),
            (0.82, 0.021),
            (0.92, -0.038),
        ] {
            let a = knee + s * t;
            c.stroke(a, a + outer * h + dir * h.abs(), 0.0046, 0.0009, DARK, 0.83);
        }
        c.stroke(ankle, heel, 0.012, 0.0085, 0x49301a, 1.);
        let distal = toe - heel;
        let bend = distal.perp() * (self.side * 0.23);
        let mut a = heel;
        for u in [0.34, 0.61, 0.82, 1.] {
            let b = heel + distal * u + bend * (u * (1. - u));
            c.stroke(a, b, 0.009, 0.0053, 0x59361b, 0.98);
            c.stroke(a, a, 0.0076, 0.0076, DARK, 0.86);
            a = b;
        }
        let d = distal.unit();
        for sign in [-1., 1.] {
            c.stroke(
                toe,
                toe + d * 0.018 + d.perp() * (sign * 0.008),
                0.0062,
                0.0016,
                DARK,
                1.,
            );
        }
    }
}

struct Antenna {
    root: V,
    links: [V; 12],
}

impl Antenna {
    fn solve(p: &Pose, side: f32) -> Self {
        let root = V(0.438, 0.040 * side);
        let axis = V::angle(head_angle(p));
        let follow = |v: V| V(0.27, 0.) + axis * (v.0 - 0.27) + axis.perp() * v.1;
        let t = p.time * (1. + side * 0.093) + 1.61 * side;
        let idle = 1. - p.activity;
        let scan = (t * 3.6 + (t * 1.49).sin()).sin();
        let twitch = (t * 2.93).cos().max(0.).powi(6) * (t * 18.7).sin();
        let sweep = 0.84 + (0.19 + idle * 0.086) * scan + 0.059 * (t * 7.1).sin() - 0.13 * p.alert;
        let mut q = root + V::angle(side * sweep + p.lag * 0.056) * 0.249;
        let elbow = q;
        let aim = (sweep - 1.08) * 0.61 + 0.21 * (5.34 * t).cos() + 0.25 * twitch;
        // The distal segments sweep back with a small phase delay. Keep a
        // minimum separation between the two feelers on a tight turn.
        let links = std::array::from_fn(|i| {
            if i == 0 {
                return elbow;
            }
            let u = i as f32 / 11.;
            let bend = aim + u * (0.23 * (7.4 * t - u * 1.81).sin() - 0.09);
            let inward = 0.63 * ((side * q.1 - 0.025) / 0.117).clamp(0., 1.);
            let angle = side * (bend - side * p.lag * (0.15 + 0.19 * u)).max(-inward);
            let span = if i == 1 { 0.043 } else { 0.027 };
            q = q + V::angle(angle) * span;
            q
        });
        Self {
            root: follow(root),
            links: links.map(follow),
        }
    }

    fn shadow(&self, c: &mut Canvas) {
        let q = &self.links;
        cast(c, self.root, q[0], (0.077, 0.122), 0.010);
        cast(c, q[0], q[5], (0.122, 0.085), 0.008);
        cast(c, q[5], q[11], (0.085, 0.035), 0.007);
    }

    fn paint(&self, c: &mut Canvas) {
        let elbow = self.links[0];
        shaft(c, self.root, elbow, 0.0108, 0.10);
        c.stroke(elbow, elbow, 0.015, 0.015, DARK, 1.);
        for (i, pair) in self.links.windows(2).enumerate() {
            let (a, b) = (pair[0], pair[1]);
            let r: f32 = if i > 7 { 0.0106 } else { 0.0081 };
            let width = r.max(0.14 / c.length);
            c.stroke(a, b, width, width * 0.79, 0x392415, 1.);
            let joint = a + (b - a) * 0.17;
            c.stroke(a, joint, r * 0.68, r * 0.55, AMBER, 0.58);
        }
    }
}

pub(super) fn draw(c: &mut Canvas, p: &Pose) {
    let abdomen = V(-0.087, 0.) - V::angle(abdomen_angle(p)) * 0.208;
    let head = V(0.27, 0.) + V::angle(head_angle(p)) * 0.11;
    ground(c, abdomen, V(0.205, 0.15));
    ground(c, V(0.126, 0.), V(0.144, 0.074));
    ground(c, head, V(0.12, 0.11));
    let legs: [Leg; 6] = std::array::from_fn(|i| Leg::solve(p, i));
    let feelers = [-1., 1.].map(|side| Antenna::solve(p, side));
    for leg in &legs {
        leg.shadow(c);
    }
    for feeler in &feelers {
        feeler.shadow(c);
    }
    for leg in &legs {
        leg.paint(c);
    }
    super::cuticle::ant(c, p);
    for feeler in &feelers {
        feeler.paint(c);
    }
}
