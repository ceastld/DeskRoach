//! Carpenter ant with a red mesosoma, one petiole node and a polished black
//! gaster. The antennae bend between the scape and the flexible funiculus.
use super::bugs::{cast, dome, foot, ground, joint, key, rgb};
use super::raster::{Canvas, V};
use super::Pose;

const BLACK: u32 = 0x140d0c;
const SORREL: u32 = 0x75351d;
const COPPER: u32 = 0xd38a50;
const RADII: [f32; 5] = [0.018, 0.022, 0.012, 0.009, 0.0055];

struct Leg {
    q: [V; 5],
    z: [f32; 5],
}

impl Leg {
    fn solve(p: &Pose, i: usize) -> Self {
        let side = if i < 3 { -1. } else { 1. };
        let n = i % 3;
        let (dx, air) = foot(p, side, [0.04, 0.523, 0.0][n]);
        let (root, knee, rest, toe) = match n {
            0 => (
                V(0.156, 0.038),
                V(0.210, 0.248),
                V(0.398, 0.284),
                V(0.534, 0.352),
            ),
            1 => (
                V(0.078, 0.037),
                V(-0.078, 0.275),
                V(0.029, 0.460),
                V(0.067, 0.556),
            ),
            _ => (
                V(-0.010, 0.027),
                V(-0.227, 0.275),
                V(-0.465, 0.327),
                V(-0.624, 0.426),
            ),
        };
        let drift = V(dx * 0.91, -0.047 * air);
        let ankle = rest + drift;
        let knee = joint(root, knee, rest, ankle, air);
        let h = air * 0.072;
        let tarsus = ankle + (ankle - knee).unit() * 0.056;
        let q = [root, knee, ankle, tarsus, toe + drift].map(|v| V(v.0, side * v.1));
        Self {
            q,
            z: [0.077, 0.143 + h * 0.42, 0.029 + h, 0.011 + h, h],
        }
    }

    fn shadow(&self, c: &mut Canvas) {
        for (i, pair) in self.q.windows(2).enumerate() {
            cast(c, pair[0], pair[1], (self.z[i], self.z[i + 1]), RADII[i]);
        }
    }

    fn paint(&self, c: &mut Canvas) {
        let light = key(c);
        let [root, knee, ankle, tarsus, toe] = self.q;
        let belly = root + (knee - root) * 0.54;
        let leg = knee - belly;
        c.stroke(root, belly, 0.012, 0.027, BLACK, 1.);
        c.stroke(belly, knee, 0.027, 0.016, BLACK, 1.);
        c.stroke(root, belly, 0.009, 0.019, SORREL, 0.95);
        c.stroke(belly, knee, 0.020, 0.009, SORREL, 0.95);
        let lit = light * 0.010;
        c.stroke(
            belly + lit,
            knee - leg * 0.15 + lit,
            0.006,
            0.004,
            COPPER,
            0.66,
        );
        c.stroke(knee, ankle, 0.0155, 0.011, BLACK, 0.99);
        c.stroke(knee, ankle, 0.008, 0.006, 0x8f4124, 0.91);
        c.stroke(knee, knee, 0.019, 0.019, 0x250e09, 1.);
        c.stroke(ankle, tarsus, 0.012, 0.009, BLACK, 1.);
        c.stroke(tarsus, toe, 0.0095, 0.0063, 0x35180c, 1.);
        for t in [0.17, 0.53, 0.86] {
            let q = tarsus + (toe - tarsus) * t;
            c.stroke(q, q, 0.009, 0.009, BLACK, 0.98);
        }
        let d = (toe - tarsus).unit();
        for sign in [-1., 1.] {
            c.stroke(
                toe,
                toe + d * 0.022 + d.perp() * (sign * 0.009),
                0.007,
                0.002,
                BLACK,
                1.,
            );
        }
    }
}

fn feeler(c: &mut Canvas, p: &Pose, side: f32) {
    let t = p.time * (1.0 + side * 0.13) + side * 1.1;
    let reach = 0.89 + 0.23 * (3.3 * t).sin() + 0.08 * (6.9 * t).cos() - p.alert * 0.24;
    let root = V(0.444, 0.067 * side);
    let elbow = root + V::angle(side * reach - p.lag * 0.19) * 0.262;
    cast(c, root, elbow, (0.083, 0.123), 0.009);
    c.stroke(root, elbow, 0.013, 0.010, BLACK, 1.);
    c.stroke(root, elbow, 0.007, 0.005, SORREL, 0.78);
    c.stroke(elbow, elbow, 0.016, 0.016, BLACK, 1.);
    let flick = (5.6 * t).sin() * 0.24 + (11.6 * t).cos() * 0.10;
    let mut from = elbow;
    for i in 0..10 {
        let u = i as f32 * 0.1;
        let bend = reach - 1.19 + flick + u * (0.25 + 0.26 * (t * 7.1 - 1.8 * u).sin());
        let dir = V::angle(side * bend - p.lag * 0.44);
        let next = from + dir * 0.032;
        let r: f32 = if i >= 7 { 0.011 } else { 0.0085 };
        let width = r.max(0.19 / c.length);
        c.stroke(
            from,
            next,
            width,
            width * 0.81,
            if i % 3 == 0 { 0x492113 } else { BLACK },
            0.99,
        );
        from = next;
    }
}

fn body(c: &mut Canvas, p: &Pose, rear: V, radius: V) {
    let light = key(c);
    let fresh = (1.0 - p.maturity).powi(2);
    let tint = p.tint;
    let shine = |x: f32, y: f32| {
        let glint = (x - 0.41 * light.0).powi(2) * 0.54 + (y - 0.46 * light.1).powi(2);
        1.0 / (1.0 + glint * 24.0).powi(2)
    };
    let red = |x: f32, y: f32, z: f32| {
        let k = tint * (0.15 + 0.85 * z + 0.35 * V(x, y).dot(light)).max(0.14);
        let g = 98. * shine(x, y);
        rgb(
            (161. + 33. * fresh) * k + g,
            (44. + fresh * 31.) * k + g * 0.82,
            19. * k + g * 0.62,
        )
    };

    // Narrow petiole and the neck connector remain visible between lobes.
    c.stroke(rear, V(0.077, 0.), 0.029, 0.022, BLACK, 1.);
    c.stroke(V(0.153, 0.), V(0.314, 0.), 0.055, 0.028, BLACK, 1.);
    dome(c, V(-0.087, 0.003 * p.lag), V(0.030, 0.042), red);
    dome(c, rear, radius, |x, y, z| {
        let q = V(x, y);
        let plate = (x + 0.30 * y * y + 0.05) * 2.05;
        let d = (plate - plate.round()).abs();
        let seam = (1. - d * 7.0).max(0.);
        let ridge = (1. - (d - 0.15).abs() * 9.).max(0.);
        let k = (0.23 + z * 0.84 + q.dot(light) * 0.36).max(0.18) * tint;
        let rim = (1. - (z - 0.43).abs() * 6.).max(0.) * 28.;
        let g = (147. * shine(x, y) + rim + 17. * ridge) * (1. - seam * 0.79);
        let v = k * (1.0 - seam * 0.63);
        rgb(
            (41. + 90. * fresh) * v + g,
            (30. + 32. * fresh) * v + g,
            26. * v + g * 1.05,
        )
    });
    dome(c, V(0.021, 0.), V(0.075, 0.063), red);
    dome(c, V(0.123, 0.), V(0.100, 0.088), red);
    dome(c, V(0.361, 0.), V(0.128, 0.126), |x, y, z| {
        let k = (0.12 + z * 0.95 + V(x, y).dot(light) * 0.38).max(0.13) * tint;
        let cheeks = (1.0 - (y.abs() - 0.60).abs() * 2.1).max(0.) * 0.65 + (x + 1.) * 0.19;
        let glint = 109. * shine(x, y) + 20. * (1. - (y.abs() - 0.36).abs() * 6.).max(0.);
        rgb(
            k * (58. + 73. * cheeks + 64. * fresh) + glint,
            k * (22. + 20. * cheeks) + glint,
            k * 15. + glint * 0.94,
        )
    });
    for side in [-1., 1.] {
        let eye = V(0.372, side * 0.104);
        let spot = eye + light * 0.009;
        c.stroke(eye, eye, 0.029, 0.029, 0x090607, 1.);
        c.stroke(spot, spot, 0.009, 0.009, 0xded4b8, 0.85);
    }
}

pub(super) fn draw(c: &mut Canvas, p: &Pose) {
    let rear = V(-0.311, p.lag * 0.037 + 0.009 * p.phase.sin() * p.activity);
    let radius = V(0.201, 0.147 + 0.017 * (1. - p.maturity));
    ground(c, rear, radius);
    ground(c, V(0.10, 0.), V(0.153, 0.091));
    ground(c, V(0.353, 0.), V(0.141, 0.126));
    let legs: [Leg; 6] = std::array::from_fn(|i| Leg::solve(p, i));
    for leg in &legs {
        leg.shadow(c);
    }
    for leg in &legs {
        leg.paint(c);
    }
    for side in [-1., 1.] {
        feeler(c, p, side);
        let spread = 0.006 * (p.time * 14.).sin() + 0.021 * p.alert;
        let tip = V(0.525, side * (0.048 + spread));
        c.stroke(V(0.436, side * 0.044), tip, 0.033, 0.017, BLACK, 1.);
        c.stroke(
            tip,
            V(0.541, side * (0.004 + spread)),
            0.019,
            0.004,
            0x28130c,
            1.,
        );
    }
    body(c, p, rear, radius);
}
