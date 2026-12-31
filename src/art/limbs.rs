use super::raster::{Canvas, V};
use super::Pose;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Default)]
struct Joint {
    xy: V,
    height: f32,
}
impl Joint {
    fn new(x: f32, y: f32, height: f32) -> Self {
        Self {
            xy: V(x, y),
            height,
        }
    }
    fn shadow(self, canvas: &Canvas) -> V {
        canvas.screen(self.xy) + V(0.23, 0.36) * (self.height * canvas.length)
    }
}

struct Leg {
    side: f32,
    index: usize,
    joints: [Joint; 5],
}
impl Leg {
    fn solve(pose: &Pose, side: f32, index: usize) -> Self {
        // Left front/back feet and right middle foot land together. Keep the
        // foot in place during stance, then return on a lifted, rounded arc.
        let stride =
            (pose.phase / TAU + if side > 0.0 { 0.5 } else { 0.0 } + index as f32 * 0.478).fract();
        let swing = ((stride - 0.5) * 2.0).max(0.0);
        let air = (swing * PI).sin();
        let dx = if stride < 0.5 {
            0.17 - stride * 0.68
        } else {
            -0.17 * (swing * PI).cos()
        };
        let step = [0.61, 0.65, 0.74][index]
            * dx
            * (0.54 + 0.46 * pose.activity)
            * (1.0 - 0.15 * pose.lag * side);
        // Hip, ankle, lengths of femur and tibia, distal foot vector.
        let (hip, ankle, upper, lower, foot) = match index {
            0 => (
                V(0.349, 0.068),
                V(0.479, 0.249),
                0.172,
                0.153,
                V(0.097, 0.057),
            ),
            1 => (
                V(0.052, 0.078),
                V(0.032, 0.366),
                0.196,
                0.171,
                V(-0.042, 0.092),
            ),
            _ => (
                V(-0.152, 0.091),
                V(-0.512, 0.312),
                0.237,
                0.310,
                V(-0.154, 0.083),
            ),
        };
        let lift = air * (0.022 + pose.activity * 0.036);
        let ankle = ankle
            + V(
                step,
                -0.015 * air + 0.014 * (pose.phase + index as f32 * 0.42).sin() * side,
            );
        let bend = if index == 0 { 1.0 } else { -1.0 };
        let knee_height = 0.092 + 0.024 * air + if index == 2 { 0.028 } else { 0.0 };
        // Project constant-length segments onto the floor, then intersect
        // their two circles. Front knees fold opposite the other pairs.
        let a_sq = upper * upper - (knee_height - 0.051_f32).powi(2);
        let b_sq = lower * lower - (knee_height - lift).powi(2);
        let delta = ankle - hip;
        let dist = delta.dot(delta).sqrt().max(0.001);
        let along = (a_sq - b_sq + dist * dist) / (2.0 * dist);
        let out = (a_sq - along * along).max(0.00001).sqrt() * bend;
        let knee = hip + delta * (along / dist) + delta.perp() * (out / dist);
        let direction = (ankle - knee).unit();
        let tarsus = ankle + direction * if index == 2 { 0.067 } else { 0.037 };
        let twitch = 0.0042 * (pose.time * 8.7 + side * 3.2 + index as f32 * 1.5).sin();
        let toe = tarsus + foot * (0.86 - 0.20 * air) + V(0.018 * dx, twitch);
        let joint = |v: V, z| Joint::new(v.0, v.1 * side, z);
        Self {
            side,
            index,
            joints: [
                joint(hip, 0.051),
                joint(knee, knee_height),
                joint(ankle, lift + 0.012),
                joint(tarsus, lift + 0.005),
                joint(toe, lift),
            ],
        }
    }
    fn project_shadow(&self, c: &mut Canvas) {
        for (i, pair) in self.joints.windows(2).enumerate() {
            let (a, b) = (pair[0], pair[1]);
            let radius = [0.021, 0.012, 0.009, 0.006][i];
            let blur = (a.height + b.height) * 0.115;
            // Variable penumbra. The top of the joint casts a lighter, wider
            // shadow than the foot, which is almost in contact with the floor.
            for width in [0.32, 0.82, 1.37] {
                c.segment(
                    a.shadow(c),
                    b.shadow(c),
                    (radius * 0.75 + blur * width) * c.length,
                    (radius * 0.65 + blur * width) * c.length,
                    0x20100a,
                    0.052 / (1.0 + blur * 91.0),
                );
            }
        }
    }
    fn draw(&self, c: &mut Canvas) {
        let [hip, knee, ankle, tarsus, toe] = self.joints.map(|j| j.xy);
        let mass = [0.85, 0.92, 1.06][self.index];
        let brown = 0x3e170a;
        let black = 0x1b0c06;
        let rust = 0x60240b;
        let amber = 0xc67b46;
        // Spines grow toward the distal end of the leg. Adjacent rows
        // have different lengths and insertion points.
        let shaft = ankle - knee;
        let dir = shaft.unit();
        let outward = dir.perp() * self.side;
        let count = [4, 5, 7][self.index];
        for i in 0..count {
            let t = 0.13 + 0.81 * i as f32 / (count - 1) as f32;
            let p = knee + shaft * t;
            let size = (0.63 + 0.27 * (2.2 * i as f32 + self.side * 1.4).sin().abs()) * mass;
            c.stroke(
                p,
                p + (dir * 0.028 + outward * 0.037) * size,
                0.0061 * mass,
                0.0012,
                black,
                0.99,
            );
            let p = p - shaft * 0.052;
            c.stroke(
                p,
                p + (dir * 0.019 - outward * 0.025) * size,
                0.0048 * mass,
                0.0012,
                brown,
                0.94,
            );
        }
        for i in 0..5 {
            let p = hip + (knee - hip) * (0.49 + i as f32 * 0.097);
            let v = (knee - hip).unit();
            c.stroke(
                p,
                p + v * 0.025 + v.perp() * (0.037 * self.side),
                0.005,
                0.0011,
                black,
                0.90,
            );
        }
        // Bulbous upper leg, dark knee, amber tibia and articulated tarsus.
        let belly = hip + (knee - hip) * 0.52;
        c.stroke(hip, belly, 0.014, 0.026 * mass, black, 1.0);
        c.stroke(belly, knee, 0.026 * mass, 0.014 * mass, black, 1.0);
        c.stroke(hip, belly, 0.010, 0.019 * mass, 0x42170b, 1.0);
        c.stroke(belly, knee, 0.018 * mass, 0.009 * mass, rust, 1.0);
        let lit = V(-0.004, -0.008 * self.side);
        c.stroke(
            belly + lit,
            knee + (belly - knee) * 0.23 + lit,
            0.004,
            0.0025,
            amber,
            0.65,
        );
        c.stroke(knee, ankle, 0.0128 * mass, 0.0091 * mass, black, 1.0);
        c.stroke(
            knee + shaft * 0.06,
            ankle - shaft * 0.07,
            0.0078 * mass,
            0.0062 * mass,
            rust,
            0.94,
        );
        c.stroke(
            knee + shaft * 0.14,
            ankle - shaft * 0.25,
            0.0027,
            0.0016,
            amber,
            0.72,
        );
        c.stroke(knee, knee, 0.013, 0.013, brown, 0.95);
        c.stroke(
            knee + lit * 0.54,
            knee + lit * 0.76,
            0.005,
            0.003,
            0xeeac69,
            0.80,
        );
        c.stroke(ankle, tarsus, 0.008, 0.006, black, 1.0);
        c.stroke(tarsus, toe, 0.0068, 0.0033, 0x411c0c, 1.0);
        for t in [0.15, 0.42, 0.67, 0.88] {
            let p = tarsus + (toe - tarsus) * t;
            c.stroke(p, p, 0.0059, 0.0059, black, 0.96);
        }
        let nail = (toe - tarsus).unit();
        for d in [-1.0, 1.0] {
            c.stroke(
                toe,
                toe + nail * 0.015 + nail.perp() * (d * 0.010),
                0.0046,
                0.0016,
                black,
                1.0,
            );
        }
    }
}

pub(super) fn legs(c: &mut Canvas, p: &Pose) {
    let legs: [Leg; 6] =
        std::array::from_fn(|i| Leg::solve(p, if i < 3 { -1.0 } else { 1.0 }, i % 3));
    for leg in &legs {
        leg.project_shadow(c);
    }
    for leg in &legs {
        leg.draw(c);
    }
}

// Two flexible flagella. At speed both stream more nearly forward, while at
// rest the tips search independently. A fast turn trails through the links.
pub(super) fn feelers(c: &mut Canvas, p: &Pose) {
    for side in [-1.0, 1.0] {
        let time = p.time * (1.0 + side * 0.069) + side * 2.1;
        let rest = 1.0 - p.activity;
        let flick = (time * 3.15).sin().max(0.0).powi(10) * (time * 17.0).sin();
        let sweep = 0.26
            + 0.18 * rest
            + 0.18 * (time * 4.03).sin()
            + 0.095 * (time * 7.14 + 0.09).sin()
            + 0.22 * flick;
        let mut a = V(0.473, side * 0.042);
        let mut heading = side * (sweep + 0.60);
        let mut curl = 0.0;
        const PARTS: usize = 24;
        let span = (0.992 + 0.024 * side - 0.036 * p.alert) / PARTS as f32;
        for i in 0..PARTS {
            let u = i as f32 / PARTS as f32;
            let ripple =
                0.11 * (time * 6.2 - u * 4.1).sin() + 0.041 * (time * 14.5 - u * 7.5).sin();
            let desired = side
                * (sweep + 0.40 * (1.0 - u).powi(6) + 0.30 * u * u * (time * 2.4).cos() + ripple)
                - p.lag * u * 0.77;
            heading += (desired - heading) * 0.37;
            // When the tip reaches glass, slide it along the edge.
            let world = p.center + (c.screen(a) - c.origin);
            let dir = V::angle(heading + p.heading);
            let room = 0.073 * c.length;
            let near_x =
                (world.0 < room && dir.0 < 0.0) || (world.0 > p.bounds.0 - room && dir.0 > 0.0);
            let near_y =
                (world.1 < room && dir.1 < 0.0) || (world.1 > p.bounds.1 - room && dir.1 > 0.0);
            if near_x || near_y {
                curl = (curl + 0.29_f32).min(1.39);
            }
            let b = a + V::angle(heading + side * curl) * span;
            let r = if i == 0 { 0.012 } else { 0.0066 - 0.0045 * u };
            let r2 = if i == 0 { 0.0074 } else { r - 0.00020 };
            let shade = V(0.026, 0.042) * (1.0 + u * 0.55);
            c.segment(
                c.screen(a) + shade * c.length,
                c.screen(b) + shade * c.length,
                r * c.length + 0.6,
                r2 * c.length + 0.6,
                0x331808,
                0.038 * (1.0 - 0.65 * u),
            );
            c.stroke(
                a,
                b,
                r.max(0.19 / c.length),
                r2.max(0.18 / c.length),
                if i % 4 == 1 { 0x512513 } else { 0x1c0d07 },
                0.99 - 0.14 * u,
            );
            a = b;
        }
        // Short palps near the mouth, and paired sensory cerci at the tail.
        let feel = 0.008 * (time * 28.0).sin();
        let tip = V(0.522 + feel, side * (0.045 + 0.007 * (time * 21.0).cos()));
        c.stroke(V(0.47, side * 0.022), tip, 0.011, 0.0074, 0x321405, 1.0);
        c.stroke(
            tip,
            tip + V(0.024, -0.015 * side + feel),
            0.006,
            0.002,
            0x50240d,
            0.95,
        );
        let base = V(-0.35, side * 0.075);
        let tuft = (1.0 - p.maturity) * 0.053;
        c.stroke(
            base,
            V(-0.485 - tuft, side * (0.104 + 0.52 * tuft)),
            0.017,
            0.0025,
            0x391704,
            1.0,
        );
    }
}
