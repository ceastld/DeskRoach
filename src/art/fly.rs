//! Dorsal housefly. The membranes and articulated limbs use the same
//! screen-space light as the cuticle, including when a fly banks.
use super::bugs::{cast, foot, joint, key, rgb, tube};
use super::raster::{blend, Canvas, V};
use super::Pose;
use std::f32::consts::TAU;

fn mix(a: V, b: V, t: f32) -> V {
    a + (b - a) * t
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// Rasterize only the oriented patch, using local coordinates in [-1, 1].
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
    let origin = c.origin + V(0.57, 0.82) * (c.length * (0.058 + 0.33 * flight));
    patch(
        c,
        origin,
        V(0.65 + 0.16 * flight, 0.0),
        V(0.0, 0.355 + 0.23 * flight),
        |x, y| {
            let d = (1.0 - x * x - y * y).max(0.0);
            (0x150f09, d * d * (0.68 - 0.55 * flight))
        },
    );
}

// Foot positions are in the fly's local plane. Height controls both the
// contact shadow and how sharply the joint folds during the return stroke.
struct Leg {
    joints: [V; 4],
    heights: [f32; 4],
    side: f32,
    pair: usize,
    wipe: f32,
}
impl Leg {
    fn new(p: &Pose, side: f32, pair: usize, grooming: f32) -> Self {
        let (hip, bend, rest, tip) = match pair {
            0 => (
                V(0.244, 0.092),
                V(0.327, 0.304),
                V(0.492, 0.248),
                V(0.145, 0.064),
            ),
            1 => (
                V(0.125, 0.104),
                V(0.119, 0.344),
                V(-0.022, 0.449),
                V(-0.031, 0.139),
            ),
            _ => (
                V(0.012, 0.099),
                V(-0.214, 0.349),
                V(-0.413, 0.435),
                V(-0.139, 0.078),
            ),
        };
        let f = p.flight;
        let (step, lift) = foot(p, side, 0.486 * pair as f32);
        let lift = lift * p.activity;
        let offset = step * (0.29 + 0.56 * p.activity);
        let mut ankle = rest + V(offset, -0.036 * lift);
        let mut knee = joint(hip, bend, rest, ankle, lift);
        let mut toe = ankle + tip * (1.0 - 0.24 * lift) + V(0.014 * lift, 0.020 * offset);
        let mut wipe = 0.0;
        let mut raised = 0.062 * lift;
        if pair == 0 {
            // Interleave fast opposed tarsal strokes with a slower outward
            // brush over one eye. The two wrists lead each other by half a beat.
            let t = p.time;
            let beat = (31.7 * t + 1.14 * (6.9 * t).sin() + 0.48 * (17.1 * t).sin()).sin();
            let brush = 10.8 * t + 0.64 * (4.17 * t).sin() + side * 0.91;
            let (swipe, arc) = brush.sin_cos();
            wipe = grooming
                * ease((arc + 0.12) * 1.48)
                * ease(0.64 + 0.92 * (3.76 * t + side * 0.8).sin());
            let rub = side * beat;
            knee = mix(knee, V(0.352 + 0.024 * rub, 0.281 + 0.022 * beat), grooming);
            ankle = mix(
                ankle,
                V(0.554 + 0.055 * rub, 0.104 + 0.015 * beat),
                grooming,
            );
            toe = mix(
                toe,
                V(0.635 + 0.071 * rub, -0.027 + 0.016 * swipe),
                grooming,
            );
            knee = mix(knee, V(0.292 - 0.032 * swipe, 0.285), wipe);
            ankle = mix(ankle, V(0.461 - 0.076 * swipe, 0.195 + 0.027 * swipe), wipe);
            toe = mix(toe, V(0.415 - 0.062 * swipe, 0.079 + 0.072 * swipe), wipe);
            raised += 0.105 * grooming + 0.118 * wipe;
        }
        // On takeoff each pair folds at its own rate and trails the airflow.
        let fold = ease(f * 1.17 - 0.077 * pair as f32);
        knee = mix(knee, hip + V(0.035 - 0.060 * pair as f32, 0.127), fold);
        ankle = mix(ankle, knee + V(-0.17, 0.012 + 0.023 * side * p.lag), fold);
        toe = mix(toe, ankle + V(-0.101, -0.052), fold);
        Self {
            joints: [hip, knee, ankle, toe].map(|v| V(v.0, v.1 * side)),
            heights: [0.094, 0.131 + raised * 0.37, 0.016 + raised, 0.003 + raised],
            side,
            pair,
            wipe,
        }
    }

    fn shadow(&self, c: &mut Canvas, flight: f32) {
        if flight > 0.42 {
            return;
        }
        for (i, pair) in self.joints.windows(2).enumerate() {
            let z = flight * 0.64;
            cast(
                c,
                pair[0],
                pair[1],
                (self.heights[i] + z, self.heights[i + 1] + z),
                [0.022, 0.012, 0.009][i],
            );
        }
    }

    // Variable-width dark chitin. A narrow warm catch light follows the
    // curved section, with a paler cuticle ring just before each joint.
    fn segment(&self, c: &mut Canvas, i: usize) {
        let (a, b) = (self.joints[i], self.joints[i + 1]);
        let normal = (b - a).unit().perp();
        let across = normal.dot(key(c));
        let radius = [0.026, 0.015, 0.010][i] * c.length * (0.94 + 0.055 * self.pair as f32);
        tube(
            c,
            c.screen(a),
            c.screen(b),
            radius * 1.15 + 0.61,
            |t, dist, d2| {
                let width = match i {
                    0 => 0.67 + 1.33 * t * (1.0 - t) - 0.12 * t,
                    1 => 0.76 + 0.16 * t + 0.13 * ease((t - 0.81) * 8.0),
                    _ => 0.94 - 0.34 * t + 0.18 * (t * 4.8).fract(),
                };
                let r = radius * width;
                let cover = (0.5 + r - d2.sqrt()).min(r * 1.9).clamp(0.0, 1.0);
                if cover < 0.001 {
                    return (0, 0.0);
                }
                let y = dist / r.max(0.1);
                let light = (1.0 + 16.0 * (y - 0.35 * across).powi(2)).recip();
                let spec = (0.25 + 0.75 * (4.0 * t * (1.0 - t))) * light * light;
                let band = if i == 2 {
                    ease(((t * 4.8).fract() - 0.76) * 5.4)
                } else {
                    ease(1.0 - (t - 0.90).abs() * 19.0)
                };
                let base = 12.0 + 8.0 * (1.0 - y * y + across * y).max(0.0);
                (
                    rgb(
                        base + 68.0 * spec + 70.0 * band,
                        base + 62.0 * spec + 40.0 * band,
                        base + 54.0 * spec + 18.0 * band,
                    ),
                    cover,
                )
            },
        );
        if i == 2 {
            let dir = (b - a).unit();
            for sign in [-1.0, 1.0] {
                let pad = b + normal * (sign * 0.007);
                c.stroke(pad - dir * 0.012, pad, 0.007, 0.010, 0x483526, 0.92);
                c.stroke(
                    pad,
                    pad + dir * 0.018 + normal * (sign * 0.005),
                    0.0047,
                    0.0014,
                    0x161310,
                    0.89,
                );
            }
        } else {
            let dir = (b - a).unit();
            let count = if c.length < 68.0 { 4 } else { 8 };
            for j in 0..count {
                let t = (j as f32 + 0.68) / count as f32;
                let h = mix(a, b, t);
                let sign = if (j + i).is_multiple_of(3) {
                    -self.side
                } else {
                    self.side
                };
                let len = 0.028 + 0.013 * (11.4 * t + sign).sin().abs();
                c.stroke(
                    h,
                    h + dir * 0.023 + normal * (sign * len),
                    0.0044,
                    0.0007,
                    0x171413,
                    0.77,
                );
            }
        }
    }
}

// The small lobes at the wing base and the cream tip of the haltere sit
// behind the wing. Their angular travel is smaller than the main membrane's.
fn hinge_details(c: &mut Canvas, base: V, side: f32, beat: f32) {
    let tip = base + V(-0.147, side * (0.080 + 0.033 * beat));
    c.stroke(base + V(-0.103, 0.0), tip, 0.011, 0.007, 0x5c4123, 0.94);
    c.stroke(
        tip,
        tip + V(-0.008, side * 0.012),
        0.018,
        0.014,
        0xcfae6c,
        0.94,
    );
    for (pos, scale) in [
        (V(-0.109, side * 0.035), 0.90),
        (V(-0.070, side * 0.016), 1.0),
    ] {
        let axis = V(-0.91, side * (0.40 + beat * 0.11)).unit();
        let shade = key(c).dot(axis);
        patch(
            c,
            c.screen(base + pos),
            axis * (0.069 * scale),
            axis.perp() * (0.041 * scale),
            |x, y| {
                let d = 1.0 - x * x - y * y;
                if d < 0.0 {
                    return (0, 0.0);
                }
                let v = 97.0 + 86.0 * ease(d * 3.5) + 27.0 * shade * x;
                (rgb(v + 29.0, v + 19.0, v), 0.64 + 0.17 * d)
            },
        );
    }
}

// Evaluate the vein network in the wing's own coordinates. Taking a
// single strongest vein avoids dark knots at polyline joins on tiny wings.
fn veins(t: f32, y: f32, px: f32) -> f32 {
    let line = |dist: f32, r: f32| {
        let w = r * px;
        (0.5 + w - dist.abs() * px).clamp(0.0, 1.0).min(w * 1.93)
    };
    let radial = 0.094 * t - 0.074 * t * t - 0.013 * ease((t - 0.83) * 5.9);
    let medial = -0.116 * t + 0.071 * ease((t - 0.712) * 7.9) + 0.036 * ease((t - 0.79) * 4.8);
    let mut ink = line(y - radial, 0.0054 - 0.0025 * t);
    ink = ink.max(line(y - medial, 0.0046 - 0.0019 * t));
    if (0.19..0.893).contains(&t) {
        let branch = 0.014 + 0.086 * (t - 0.19) + 0.039 * (t - 0.19).powi(2);
        ink = ink.max(line(y - branch, 0.0038 - 0.0012 * t));
    }
    let cubital = -0.211 * t + 0.042 * t * t;
    if t < 0.85 {
        ink = ink.max(line(y - cubital, 0.0036));
    }
    if t < 0.449 {
        ink = ink.max(0.83 * line(y + 0.35 * t, 0.0038));
    }
    if y > medial && y < radial {
        ink = ink.max(line(t - 0.423 - 0.19 * y, 0.0033));
    }
    if y > cubital && y < medial {
        ink = ink.max(line(t - 0.599 + 0.31 * y, 0.0036));
    }
    ink
}

// A continuous shutter footprint covers the arc swept between strokes.
// Accumulation is stronger close to the hinge and at stroke reversals.
fn exposure(c: &mut Canvas, base: V, axis: V, normal: V, flight: f32, beat: f32) {
    let span = 0.91;
    let spread = 0.21 + 0.43 * flight;
    patch(
        c,
        c.screen(base + axis * (span * 0.5)),
        axis * (span * 0.5),
        normal * spread,
        |u, v| {
            let x = 0.5 * (u + 1.0);
            let d = x * x + (v * spread / span).powi(2);
            if d >= 1.0 || x < 0.0 {
                return (0, 0.0);
            }
            let fan = v / (x + 0.088);
            let strength = ease((1.10 - fan.abs()) * 2.75) * ease((1.0 - d) * 5.8);
            let ridge = (1.0 + 26.0 * (fan - 0.61 * beat).powi(2)).recip();
            (
                rgb(
                    116.0 + 37.0 * ridge,
                    126.0 + 44.0 * ridge,
                    135.0 + 48.0 * ridge,
                ),
                flight * strength * (0.124 + 0.103 * ridge + 0.092 * (1.0 - x)),
            )
        },
    );
}

fn wing(c: &mut Canvas, p: &Pose, side: f32) {
    let f = p.flight;
    let t = p.time;
    let base = V(0.110, 0.165 * side);
    let phase = t * TAU * 12.51 + 0.63 * (13.3 * t).sin() + 0.28 * p.lag * side;
    let (beat, velocity) = phase.sin_cos();
    let flick = (4.13 * t + side * 0.93).sin().max(0.0).powi(16);
    let settle = 0.012 * (3.63 * t + side * 1.36).sin() + 0.086 * flick * (1.0 - p.activity);
    let rest = 0.212 + 0.016 * side + settle;
    let sweep = rest + (1.29 - rest) * f + side * 0.11 * p.lag;
    let direction = |a: f32| {
        let (s, k) = a.sin_cos();
        (V(-k, side * s), V(s, side * k))
    };
    let (ax, n) = direction(sweep);
    hinge_details(c, base, side, f * beat);
    if f > 0.04 {
        exposure(c, base, ax, n, f, beat);
    }
    let (ax, n) = direction(sweep + 0.53 * f * beat);
    let span = ax * (0.909 - 0.065 * f * velocity.abs());
    let foreshorten = 1.0 - f * (0.19 + 0.39 * velocity.abs());
    let chord = n * foreshorten;
    let px = c.length * foreshorten;
    let light = key(c);
    let along = light.dot(ax);
    let across = light.dot(n);
    let bank = 0.13 * p.lag * side + 0.20 * f * velocity + settle * 0.54;
    let opacity = 1.0 - f * (0.31 + 0.43 * velocity.abs());
    // The curve narrows at the insertion and rounds off asymmetrically at
    // the tip. Draw rim, veins, transparent film and highlights in one pass.
    patch(
        c,
        c.screen(base + span * 0.5),
        span * 0.50,
        chord * 0.226,
        |u, v| {
            if u.abs() >= 1.0 {
                return (0, 0.0);
            }
            let t = 0.5 * (u + 1.0);
            let y = 0.226 * v;
            let bulge = (1.0 - u * u).sqrt() * (0.51 + 0.55 * t);
            let crown = 0.014 * t * (1.0 - t) + 0.013 * bank * t;
            let upper = 0.119 * bulge + crown;
            let lower = -0.222 * bulge + crown;
            let a = upper - y;
            let b = y - lower;
            let d = a.min(b);
            let edge = if a < b { 0.0088 - 0.0047 * t } else { 0.0035 };
            let cov = (0.5 + (d + edge) * px).clamp(0.0, 1.0);
            if cov == 0.0 {
                return (0, 0.0);
            }
            let rim = (0.5 + (edge - d) * px)
                .clamp(0.0, 1.0)
                .min(1.92 * edge * px);
            let ink = (rim * if a < b { 0.93 } else { 0.67 }).max(veins(t, y - crown, px) * 0.86);
            let z = (y - crown) / bulge.max(0.06);
            let curve = z + 0.07 + 0.045 * u * u + 0.073 * across + 0.23 * bank;
            let ridge = (1.0 + 775.0 * curve * curve).recip();
            // A slight change in film thickness shifts the interference colour
            // along the span. Keep the shift subtle outside the specular band.
            let hue = 13.5 * t + 16.0 * z + 15.0 * bank + 3.5 * along + 0.92 * ridge;
            let (s, k) = hue.sin_cos();
            let base = 126.0 + 12.0 * along + 18.0 * across + 87.0 * ridge;
            let irid = 7.0 + 13.0 * ridge;
            let glass = 0.188 + 0.22 * ridge + 0.050 * (1.0 - t);
            let alpha = glass + (1.0 - glass) * ink;
            let film = (1.0 - ink) * glass / alpha;
            let root = 1.0 - t;
            let vein = 39.0 + 19.0 * root + 24.0 * ridge;
            let channel = |pigment: f32, glow: f32| pigment * (1.0 - film) + film * glow;
            let rgb = rgb(
                channel(vein + 10.0 * root, base + irid * s),
                channel(vein, base + 8.0 + irid * (0.87 * k - 0.50 * s)),
                channel(
                    vein - 11.0 * root,
                    base + 7.0 - irid * (0.87 * k + 0.50 * s),
                ),
            );
            (rgb, alpha * cov * opacity)
        },
    );
}

pub(super) fn draw(c: &mut Canvas<'_>, p: &Pose) {
    let t = p.time;
    let idle = (1.0 - p.flight) * (1.0 - p.activity).powi(2);
    let grooming = idle
        * ease(0.91 + 1.5 * (3.26 * t + 0.61 * (1.57 * t).sin()).sin() + 0.47 * (6.9 * t).cos());
    let legs: [Leg; 6] =
        std::array::from_fn(|i| Leg::new(p, if i < 3 { -1.0 } else { 1.0 }, i % 3, grooming));
    shadow(c, p.flight);
    for leg in &legs {
        leg.shadow(c, p.flight);
    }
    for leg in &legs {
        leg.segment(c, 0);
        if leg.wipe < 0.04 {
            leg.segment(c, 1);
            leg.segment(c, 2);
        }
    }
    super::cuticle::fly(c, p, grooming);
    for side in [-1.0, 1.0] {
        wing(c, p, side);
    }
    // Only the raised forelegs pass above the face.
    for leg in &legs {
        if leg.wipe >= 0.04 {
            leg.segment(c, 1);
            leg.segment(c, 2);
        }
    }
}
