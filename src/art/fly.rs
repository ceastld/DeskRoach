//! A fly drawn from above. The legs, two membranes and three body segments
//! are separate so they can sweep, fold and catch the same screen-space light.
use super::raster::{blend, Canvas, V};
use super::Pose;
use std::f32::consts::{PI, TAU};

fn mix(a: V, b: V, t: f32) -> V {
    a + (b - a) * t
}

fn rgb(r: f32, g: f32, b: f32) -> u32 {
    let byte = |s: f32| s.clamp(0.0, 255.0) as u32;
    byte(r) << 16 | byte(g) << 8 | byte(b)
}

// Rasterize only the oriented patch, using local coordinates in [-1, 1].
// This also lets us shade an entire wing with a single alpha composite.
fn patch(c: &mut Canvas, origin: V, x: V, y: V, sample: impl Fn(f32, f32) -> (u32, f32)) {
    let axis = |v: V| (c.axis * v.0 + c.axis.perp() * v.1) * c.length;
    let u = axis(x);
    let v = axis(y);
    let du = u * (1.0 / u.dot(u).max(0.001));
    let dv = v * (1.0 / v.dot(v).max(0.001));
    let size = V(u.0.abs() + v.0.abs(), u.1.abs() + v.1.abs());
    let lo = origin - size;
    let hi = origin + size;
    for row in (lo.1.floor() as i32).max(0)..(hi.1.ceil() as i32).min(c.stride) {
        for col in (lo.0.floor() as i32).max(0)..(hi.0.ceil() as i32).min(c.stride) {
            let delta = V(col as f32 + 0.5, row as f32 + 0.5) - origin;
            let (color, alpha) = sample(delta.dot(du), delta.dot(dv));
            if alpha > 0.001 {
                blend(&mut c.pixels[(row * c.stride + col) as usize], color, alpha);
            }
        }
    }
}

fn shadow(c: &mut Canvas, flight: f32) {
    let origin = c.origin + V(0.55, 0.82) * (c.length * (0.047 + 0.33 * flight));
    patch(
        c,
        origin,
        V(0.63 + 0.18 * flight, 0.0),
        V(0.0, 0.33 + 0.25 * flight),
        |x, y| {
            let d = (1.0 - x * x - y * y).max(0.0);
            (0x140e09, d * d * (0.60 - 0.47 * flight))
        },
    );
}

#[derive(Copy, Clone)]
enum Plate {
    Abdomen,
    Thorax,
    Head,
    Eye,
}

// A soft light toward the upper left with a sharper reflected strip. The
// striations follow the curved cuticle rather than the screen axes.
fn plate(c: &mut Canvas, part: Plate, center: V, r: V, tint: f32) {
    let key = V(-0.52, -0.85);
    let light = V(key.dot(c.axis), key.dot(c.axis.perp()));
    let px = r.0.min(r.1) * c.length;
    let detail = ((px - 3.0) * 0.18).clamp(0.0, 1.0);
    patch(c, c.screen(center), V(r.0, 0.0), V(0.0, r.1), |x, y| {
        let taper = match part {
            Plate::Abdomen => 1.0 - 0.21 * x,
            Plate::Thorax => 1.0 - 0.07 * x,
            _ => 1.0,
        };
        let y = y * taper;
        let d = 1.0 - x * x - y * y;
        if d <= 0.0 {
            return (0, 0.0);
        }
        let z = d.sqrt();
        let lum = (0.45 * z + 0.55 * (x * light.0 + y * light.1) + 0.12).max(0.0);
        let sheen = (1.0 + 15.0 * ((x - light.0 * 0.44).powi(2) + (y - light.1 * 0.44).powi(2)))
            .recip()
            .powi(2);
        let rim = 0.32 + 0.68 * (z * 1.73).min(1.0);
        // A small and deterministic field of setae follicles and eye facets.
        let j = (y * 21.0).floor() as i32;
        let i = (x * 21.0 + 0.5 * (j & 1) as f32).floor() as i32;
        let hash = ((i * 103 + j) as u32).wrapping_mul(0x9e3779b9);
        let grain = (((hash ^ (hash >> 13)).wrapping_mul(0x37cb9b75) >> 27) as f32 - 15.0) * detail;
        let color = match part {
            Plate::Eye => {
                let v = (49.0 + lum * 111.0 + grain * 1.25) * rim;
                let shine = sheen * 128.0;
                rgb(v + shine, 0.18 * v + shine, 0.10 * v + 0.94 * shine)
            }
            Plate::Abdomen => {
                // Five gently curved segments with a dark dorsal band.
                let s = (x * 2.52 + 0.26 * y * y + 3.0).fract();
                let band = (s * 11.0).min(1.0) * (1.0 - s * 0.38);
                let stripe = (y.abs() * 5.0).min(1.0);
                let v =
                    (16.0 + 67.0 * lum * band * (0.46 + 0.54 * stripe) + grain * 0.62) * rim * tint;
                let gold = 22.0 * band * stripe * (x + 0.69).max(0.0);
                rgb(
                    v + gold + sheen * 38.0,
                    v * 1.05 + gold * 0.64 + sheen * 54.0,
                    v * 0.89 + sheen * 59.0,
                )
            }
            Plate::Thorax => {
                let q = (y.abs() + 0.053 * x * x - 0.053 * x).abs();
                let stripe = ((q - 0.17).abs().min((q - 0.525).abs()) * 8.0).clamp(0.0, 1.0);
                let ribs = 0.47 + 0.53 * stripe * (0.9 - 0.35 * x * x);
                let base = (13.0 + (107.0 * lum + grain) * ribs) * rim * tint;
                let shine = sheen * 70.0 * ribs;
                rgb(
                    base * 0.89 + shine * 0.8,
                    base * 1.07 + shine,
                    base * 1.11 + shine * 1.08,
                )
            }
            Plate::Head => {
                let v = (19.0 + lum * 62.0 + grain) * rim;
                rgb(v, v * 1.04, v * 1.02)
            }
        };
        (color, (d * px * 0.68 + 0.25).min(1.0))
    });
}

fn body(c: &mut Canvas, p: &Pose, rub: f32) {
    let head = V(0.367, 0.009 * rub * (p.time * 17.8).sin());
    // Fine hairs along the outer margins, then the overlapping plates.
    for side in [-1.0, 1.0] {
        for i in 0..26 {
            let q = (i as f32 + 0.5) / 26.0;
            let t = PI * q;
            let (s, v) = t.sin_cos();
            let (mid, r) = if i % 2 == 0 {
                (V(-0.254, 0.0), V(0.242, 0.171))
            } else {
                (V(0.074, 0.0), V(0.193, 0.187))
            };
            let root = mid + V(v * r.0, s * r.1 * side);
            let vec = V(v * 0.52 - 0.58, side * s) * (0.034 + 0.017 * (t * 19.0).sin().abs());
            c.stroke(root, root + vec, 0.0061, 0.001, 0x191a18, 0.81);
        }
    }
    plate(c, Plate::Abdomen, V(-0.249, 0.0), V(0.253, 0.183), p.tint);
    plate(c, Plate::Thorax, V(0.074, 0.0), V(0.209, 0.204), p.tint);
    plate(c, Plate::Head, head, V(0.139, 0.183), p.tint);
    for side in [-1.0, 1.0] {
        let eye = head + V(0.004, 0.103 * side);
        plate(c, Plate::Eye, eye, V(0.112, 0.095), p.tint);
        let palp = head + V(0.167, side * (0.033 + 0.007 * (p.time * 21.0).sin()));
        c.stroke(
            head + V(0.105, 0.022 * side),
            palp,
            0.019,
            0.012,
            0x2b1d14,
            1.0,
        );
        c.stroke(
            palp,
            palp + V(0.028, 0.051 * side),
            0.006,
            0.001,
            0x141312,
            0.93,
        );
        // Stout dorsocentral bristles.
        for i in 0..6 {
            let start = V(
                0.21 - 0.046 * i as f32,
                side * (0.101 + 0.009 * (i as f32).sin()),
            );
            c.stroke(
                start,
                start + V(-0.031, 0.018 * side),
                0.008,
                0.001,
                0x0d0e0e,
                0.87,
            );
        }
    }
}

fn legs(c: &mut Canvas, p: &Pose, rub: f32) {
    let ground = 1.0 - p.flight;
    let clean = (p.time * 33.0 + 0.75 * (p.time * 8.0).sin()).sin();
    for side in [-1.0, 1.0] {
        for i in 0..3 {
            let phase = p.phase + if side < 0.0 { PI } else { 0.0 } + i as f32 * 3.02;
            let stride = phase.cos() * p.activity * ground;
            let lift = phase.sin().max(0.0) * p.activity * ground;
            let root = V(0.193 - 0.13 * i as f32, 0.10);
            let (mut knee, mut ankle, mut toe) = match i {
                0 => (V(0.322, 0.315), V(0.5, 0.275), V(0.66, 0.302)),
                1 => (V(0.12, 0.35), V(0.013, 0.489), V(-0.019, 0.596)),
                _ => (V(-0.232, 0.365), V(-0.404, 0.434), V(-0.53, 0.535)),
            };
            knee = knee + V(0.047 * stride, -0.023 * lift);
            ankle = ankle + V(0.123 * stride, -0.034 * lift);
            toe = toe + V(0.141 * stride, -0.042 * lift);
            if i == 0 {
                // Bring the forelegs together, alternating which tarsus slides
                // over the other just in front of the mouthparts.
                knee = mix(knee, V(0.389, 0.272 + 0.018 * side * clean), rub);
                ankle = mix(ankle, V(0.56 + 0.057 * side * clean, 0.083), rub);
                toe = mix(toe, V(0.662 + 0.066 * side * clean, -0.018), rub);
            }
            // In flight the feet tuck back below the thorax.
            knee = mix(knee, root + V(-0.03, 0.14), p.flight);
            ankle = mix(ankle, knee + V(-0.174, 0.019), p.flight);
            toe = mix(toe, ankle + V(-0.085, -0.04), p.flight);
            let joints = [root, knee, ankle, toe].map(|v| V(v.0, v.1 * side));
            for (j, segment) in joints.windows(2).enumerate() {
                let (a, b) = (segment[0], segment[1]);
                let radius = [0.024, 0.015, 0.010][j];
                let off = V(0.021, 0.039) * (c.length * (1.0 + lift));
                if ground > 0.2 {
                    c.segment(
                        c.screen(a) + off,
                        c.screen(b) + off,
                        radius * c.length + 0.57,
                        radius * c.length + 0.41,
                        0x151210,
                        ground * 0.091,
                    );
                }
                c.stroke(a, b, radius, radius * 0.72, 0x121111, 1.0);
                c.stroke(
                    mix(a, b, 0.17),
                    mix(a, b, 0.79),
                    radius * 0.51,
                    radius * 0.31,
                    0x75664c,
                    0.71,
                );
                if j == 1 {
                    for k in 0..4 {
                        let v = mix(a, b, 0.20 + k as f32 * 0.216);
                        let outward = (b - a).unit().perp() * side;
                        c.stroke(
                            v,
                            v + outward * 0.025 + (b - a) * 0.074,
                            0.006,
                            0.001,
                            0x191715,
                            0.88,
                        );
                    }
                }
            }
            c.stroke(joints[3], joints[3], 0.012, 0.012, 0x201a13, 1.0);
        }
    }
}

// Wings attach laterally to the thorax. Leading edge, cross-veins, and
// membrane all use the same rotating local frame and foreshortening.
fn wing(c: &mut Canvas, side: f32, sweep: f32, foreshorten: f32, opacity: f32, veins: bool) {
    let hinge = V(0.102, 0.138 * side);
    let (s, k) = sweep.sin_cos();
    let span = V(-k, side * s) * 0.926;
    let chord = V(s, side * k) * foreshorten;
    let spot = |t: f32, v: f32| hinge + span * t + chord * v;
    let px = c.length * 0.15 * foreshorten;
    let light = V(-0.52, -0.85).dot(c.axis * chord.0 + c.axis.perp() * chord.1);
    patch(
        c,
        c.screen(spot(0.5, 0.0)),
        span * 0.50,
        chord * 0.204,
        |u, v| {
            let t = 0.5 + 0.5 * u;
            if !(0.0..1.0).contains(&t) {
                return (0, 0.0);
            }
            let bulge = (1.0 - u * u).sqrt() * (0.51 + 0.58 * t);
            let y = v * 0.204;
            let d = (0.125 * bulge - y).min(y + 0.216 * bulge);
            if d < 0.0 {
                return (0, 0.0);
            }
            let coverage = (d * px * 7.0 + 0.22).min(1.0);
            let reflect = (1.0 - ((v + 0.16 + 0.29 * light + 0.22 * u * u) * 4.9).abs()).max(0.0);
            let sheen = reflect * reflect;
            let blue = (0.5 + 0.5 * (u * 5.0 + v * 2.7).sin()) * 19.0;
            let level = 133.0 + sheen * 93.0 + light * 29.0;
            (
                rgb(level + 14.0 - blue, level + 10.0, level + blue),
                coverage * (0.255 + 0.26 * sheen) * opacity,
            )
        },
    );
    if !veins {
        return;
    }
    // The costa is stronger than the radial veins that fan out behind it.
    let path = |c: &mut Canvas, pts: &[(f32, f32)], r: f32, a: f32| {
        for ab in pts.windows(2) {
            let a0 = spot(ab[0].0, ab[0].1);
            let a1 = spot(ab[1].0, ab[1].1);
            c.stroke(a0, a1, r, r * 0.85, 0x302c21, a * opacity);
        }
    };
    let n = if c.length > 100.0 { 21 } else { 12 };
    let mut prev = [hinge; 2];
    for step in 1..=n {
        let (s, k) = (PI * step as f32 / n as f32).sin_cos();
        let t = (1.0 - k) * 0.5;
        let arc = s * (0.51 + 0.58 * t);
        for (i, (width, radius, density)) in [(0.125, 0.009, 0.81), (-0.216, 0.006, 0.62)]
            .into_iter()
            .enumerate()
        {
            let next = spot(t, width * arc);
            c.stroke(prev[i], next, radius, radius, 0x302c21, opacity * density);
            prev[i] = next;
        }
    }
    path(
        c,
        &[
            (0.02, 0.0),
            (0.275, 0.018),
            (0.598, 0.039),
            (0.834, 0.045),
            (0.974, 0.018),
        ],
        0.007,
        0.79,
    );
    path(
        c,
        &[(0.18, 0.009), (0.417, 0.054), (0.65, 0.107)],
        0.0052,
        0.72,
    );
    path(
        c,
        &[
            (0.0, 0.0),
            (0.31, -0.04),
            (0.682, -0.054),
            (0.783, -0.017),
            (0.992, -0.006),
        ],
        0.0064,
        0.79,
    );
    path(
        c,
        &[
            (0.0, 0.0),
            (0.263, -0.078),
            (0.571, -0.131),
            (0.785, -0.173),
        ],
        0.006,
        0.71,
    );
    path(c, &[(0.433, 0.031), (0.422, -0.045)], 0.005, 0.89);
    path(c, &[(0.578, -0.05), (0.564, -0.132)], 0.005, 0.89);
    c.stroke(
        spot(0.163, 0.048),
        spot(0.66, 0.097),
        0.0065,
        0.0045,
        0xf1f8ff,
        0.70 * opacity,
    );
}

pub(super) fn draw(c: &mut Canvas<'_>, p: &Pose) {
    let ground = 1.0 - p.flight;
    let grooming =
        ground * (1.0 - p.activity).powi(3) * ((p.time * 3.28).sin() * 2.8 + 0.55).clamp(0.0, 1.0);
    shadow(c, p.flight);
    legs(c, p, grooming);
    body(c, p, grooming);
    // Exposure integrates two adjacent wing positions at speed, with the
    // projected span and transparent veins still visible in the main pose.
    let phase = p.time * TAU * 12.7;
    let sweep = 0.242 + 0.035 * (p.time * 3.0).sin() + 1.13 * p.flight;
    for side in [-1.0, 1.0] {
        let base = sweep + side * 0.076 * p.lag;
        if p.flight > 0.04 {
            for lead in [-1.18, 1.18] {
                wing(
                    c,
                    side,
                    base + 0.56 * p.flight * (phase + lead).sin(),
                    0.89,
                    0.54 * p.flight,
                    false,
                );
            }
        }
        wing(
            c,
            side,
            base + 0.56 * p.flight * phase.sin(),
            1.0 - 0.31 * p.flight * phase.cos().abs(),
            1.0 - 0.25 * p.flight,
            true,
        );
    }
}
