//! The pale, segmented underside is visible after a short roll.
//! Fold the legs at their joints. Keep feet and antennae still after spasms.
use super::{
    bugs::{cast, dome, key},
    juvenile::{rgb, shade},
    raster::{Canvas, V},
    shell, Pose,
};

pub(crate) struct Remains {
    pub center: V,
    pub heading: f32,
    pub length: f32,
    pub base_len: f32,
    pub age: f32,
    pub consumed: f32,
    pub eater: Option<u64>,
}
impl Remains {
    pub fn size(&self) -> i32 {
        Pose::size_for(self.length)
    }
    pub fn paint(&self, pixels: &mut [u32]) -> (i32, i32) {
        let stride = self.size();
        pixels.fill(0);
        let x = self.center.0.round() as i32 - stride / 2;
        let y = self.center.1.round() as i32 - stride / 2;
        let t = self.age.min(3.5);
        let curl = (t * 1.7).min(1.0);
        let spasm = (1.0 - t / 3.5).powi(3);
        let roll = (t * 5.65).min(std::f32::consts::PI);
        let length = self.length * (1.0 - 0.62 * self.consumed);
        let mut c = Canvas {
            pixels,
            stride,
            origin: self.center - V(x as f32, y as f32),
            axis: V::angle(self.heading + 0.13 * (22.0 * t).sin() * spasm),
            length,
        };
        shell::shadow(&mut c, 0.0, 0.92);
        for side in [-1.0, 1.0] {
            let twitch = side * spasm * 0.09 * (19.0 * t + side).sin();
            let mut start = V(0.423, side * 0.035);
            for i in 0..16 {
                let u = i as f32 / 16.0;
                let angle = 0.69 * side + side * u * (0.82 + 0.41 * side) * curl + twitch;
                let next = start + V::angle(angle) * (0.043 - 0.011 * curl);
                c.stroke(
                    start,
                    next,
                    0.006 - 0.0035 * u,
                    0.0055 - 0.0035 * u,
                    0x31180e,
                    0.94,
                );
                start = next;
            }
            c.stroke(
                V(-0.35, 0.05 * side),
                V(-0.486, 0.112 * side),
                0.016,
                0.003,
                0x371707,
                1.0,
            );
        }
        let thickness = 0.109 + 0.063 * roll.cos().abs();
        let aa = 3.4 / length;
        let belly = (0.5 - 0.5 * roll.cos()).powf(0.6);
        let sun = key(&c);
        shade(&mut c, V(0.51, 0.21), |s, t| {
            let u = (s + 0.015) * 2.05;
            let v = t / thickness;
            let d = u * u + v * v;
            if d > 1.0 + aa {
                return (0, 0.0);
            }
            let segment = ((s + 0.46 + 0.032 * v * v) * 12.9).rem_euclid(1.0);
            let seam = 1.0 - (segment.min(1.0 - segment) * 9.2).min(1.0);
            let side = 1.0 - 0.7 * v.abs().powi(3);
            let glow = (1.0 - d).max(0.0).sqrt();
            let plate = if s < 0.04 {
                1.0 - 0.52 * seam + 0.14 * (segment * std::f32::consts::PI).sin()
            } else if s > 0.35 {
                0.26
            } else {
                0.69
            };
            let texture = 0.03 * ((s * 270.0 + (v * 4.2).cos()).sin() + (v * 99.0).sin());
            let ridge =
                1.0 / (1.0 + 65.0 * (v - sun.1 * 0.53).powi(2) + 13.0 * (u - sun.0 * 0.47).powi(2));
            let rim = (0.6 + 0.4 * glow) * (1.0 - 0.55 * d.powi(5));
            let light = (0.46 + 0.46 * glow + 0.25 * (v * sun.1 + u * sun.0) + texture)
                * side
                * plate
                * belly
                * rim;
            let glint = 84.0 * ridge * plate;
            (
                rgb(
                    32.0 + 158.0 * light + glint,
                    10.0 + 90.0 * light + glint,
                    4.0 + 40.0 * light + glint * 0.88,
                ),
                ((1.0 + aa - d) / (2.0 * aa)).clamp(0.0, 1.0),
            )
        });
        dome(&mut c, V(0.415, 0.0), V(0.081, 0.077), |x, y, z| {
            let glint =
                58.0 / (1.0 + 45.0 * ((x - sun.0 * 0.4).powi(2) + (y - sun.1 * 0.55).powi(2)));
            rgb(
                21.0 + 36.0 * z + glint,
                9.0 + 12.0 * z + glint,
                5.0 + 6.0 * z + glint,
            )
        });
        for sign in [-1.0, 1.0] {
            c.stroke(
                V(0.474, 0.029 * sign),
                V(0.523, 0.054 * sign),
                0.011,
                0.005,
                0x381808,
                1.0,
            );
            c.stroke(
                V(0.523, 0.054 * sign),
                V(0.539, 0.038 * sign),
                0.005,
                0.002,
                0x311708,
                1.0,
            );
            for j in 0..5 {
                let s = -0.355 + j as f32 * 0.078;
                let v = sign * thickness * 0.76 * (1.0 - (2.05 * s).powi(2)).sqrt();
                let spot = V(s, v);
                c.stroke(spot, spot + V(0.009, 0.0), 0.011, 0.006, 0x2a1006, 0.76);
            }
            for i in 0..3 {
                let idx = i as f32;
                let shake = (t * (37.0 - idx * 4.3) + idx * 2.7 + sign).sin() * spasm;
                let sweep = 1.0 - idx + 0.16 * (idx * 3.6 + sign * 1.4).sin();
                let hip = V(0.285 - idx * 0.156, sign * 0.034);
                let knee = hip
                    + V(
                        0.10 * sweep + 0.028 * shake,
                        sign * (0.217 - 0.07 * curl + 0.061 * shake),
                    );
                let ankle = knee
                    + V(
                        sweep * (0.143 - 0.072 * curl) + 0.034 * shake - 0.014,
                        sign * (0.13 - 0.264 * curl + 0.031 * shake),
                    );
                let foot = ankle + V(-0.063 + 0.018 * sign, sign * (0.074 + 0.064 * shake));
                let socket = hip + V(-0.018, sign * 0.019);
                dome(&mut c, socket, V(0.068, 0.052), |x, y, z| {
                    let l = 0.4 + z * 0.55 + (x * sun.0 + y * sun.1) * 0.24;
                    rgb(135.0 * l, 63.0 * l, 27.0 * l)
                });
                cast(&mut c, hip, knee, (0.03, 0.09), 0.023);
                cast(&mut c, knee, ankle, (0.09, 0.12), 0.014);
                c.stroke(hip, knee, 0.026, 0.017, 0x291309, 1.0);
                c.stroke(hip, knee, 0.014, 0.008, 0x87421e, 0.98);
                c.stroke(
                    hip + (knee - hip) * 0.12,
                    knee + (hip - knee) * 0.28,
                    0.006,
                    0.003,
                    0xf9be6b,
                    0.63,
                );
                c.stroke(knee, ankle, 0.013, 0.009, 0x321509, 1.0);
                c.stroke(knee, ankle, 0.006, 0.004, 0xbf723b, 0.94);
                c.stroke(ankle, foot, 0.008, 0.003, 0x170b06, 0.98);
                for j in 1..5 {
                    let p = knee + (ankle - knee) * (0.19 * j as f32);
                    c.stroke(p, p + V(0.034, 0.016 * sign), 0.005, 0.001, 0x210e03, 0.94);
                }
            }
        }
        let fade = ((16.0 - self.age) / 1.6)
            .min((1.0 - self.consumed) / 0.26)
            .clamp(0.0, 1.0);
        if fade < 1.0 {
            for px in c.pixels.iter_mut().filter(|x| **x != 0) {
                *px = u32::from_le_bytes(px.to_le_bytes().map(|k| (k as f32 * fade).round() as u8));
            }
        }
        (x, y)
    }
}
