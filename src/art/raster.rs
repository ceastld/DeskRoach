//! Software painter for small premultiplied Windows bitmaps.
//! All lengths are measured in units of one insect body.
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct V(pub f32, pub f32);
impl Add for V {
    type Output = Self;
    fn add(self, p: V) -> Self {
        V(self.0 + p.0, self.1 + p.1)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, p: V) -> Self {
        V(self.0 - p.0, self.1 - p.1)
    }
}
impl Mul<f32> for V {
    type Output = Self;
    fn mul(self, s: f32) -> Self {
        V(self.0 * s, self.1 * s)
    }
}
impl V {
    pub fn dot(self, v: V) -> f32 {
        self.0 * v.0 + self.1 * v.1
    }
    pub fn unit(self) -> V {
        self * (1.0 / self.dot(self).max(1e-9).sqrt())
    }
    pub fn perp(self) -> V {
        V(-self.1, self.0)
    }
    pub fn angle(a: f32) -> V {
        let (s, c) = a.sin_cos();
        V(c, s)
    }
}

// Source-over in premultiplied BGRA, handling two 8-bit channels in
// parallel. A transparent input is exactly the identity.
#[inline(always)]
fn weighted(col: u32, k: u32) -> u32 {
    let pair = |x: u32| {
        let q = (x & 0x00ff00ff) * k + 0x00800080;
        ((q + ((q >> 8) & 0x00ff00ff)) >> 8) & 0x00ff00ff
    };
    pair(col) | (pair(col >> 8) << 8)
}
#[inline(always)]
pub(super) fn blend(dst: &mut u32, col: u32, alpha: f32) {
    let a = (alpha * 255.0 + 0.5).clamp(0.0, 255.0) as u32;
    *dst = weighted(col | 0xff000000, a) + weighted(*dst, 255 - a);
}

pub(super) struct Canvas<'a> {
    pub pixels: &'a mut [u32],
    pub stride: i32,
    pub origin: V,
    pub axis: V,
    pub length: f32,
}

impl Canvas<'_> {
    pub(super) fn supersample<const N: usize>(self, draw: impl FnOnce(Canvas)) {
        let side = self.stride as usize;
        let pitch = side * N;
        let mut samples = vec![0; pitch * pitch];
        draw(Canvas {
            pixels: &mut samples,
            stride: pitch as i32,
            origin: self.origin * N as f32,
            length: self.length * N as f32,
            axis: self.axis,
        });
        // Sum pairs of channels independently. At most 16 samples per
        // pixel, so no sum can carry into the next 16-bit lane.
        const MASK: u32 = 0x00ff00ff;
        let count = (N * N) as u32;
        let round = (count / 2) * 0x00010001;
        for (y, row) in self.pixels.chunks_exact_mut(side).enumerate() {
            for (x, px) in row.iter_mut().enumerate() {
                let (mut rb, mut ag) = (round, round);
                for j in 0..N {
                    let i = (y * N + j) * pitch + x * N;
                    for &s in &samples[i..i + N] {
                        rb += s & MASK;
                        ag += (s >> 8) & MASK;
                    }
                }
                *px = ((rb / count) & MASK) | (((ag / count) & MASK) << 8);
            }
        }
    }

    pub fn screen(&self, point: V) -> V {
        self.origin + (self.axis * point.0 + self.axis.perp() * point.1) * self.length
    }
    pub fn stroke(&mut self, a: V, b: V, ra: f32, rb: f32, color: u32, opacity: f32) {
        self.segment(
            self.screen(a),
            self.screen(b),
            ra * self.length,
            rb * self.length,
            color,
            opacity,
        );
    }
    // Analytic tapered capsule with round caps and subpixel coverage.
    pub fn segment(&mut self, a: V, b: V, ra: f32, rb: f32, color: u32, opacity: f32) {
        let extent = ra.max(rb) + 0.65;
        let top = ((a.1.min(b.1) - extent).floor() as i32).max(0);
        let bottom = ((a.1.max(b.1) + extent).ceil() as i32).min(self.stride);
        let left = ((a.0.min(b.0) - extent).floor() as i32).max(0);
        let right = ((a.0.max(b.0) + extent).ceil() as i32).min(self.stride);
        let d = b - a;
        let dt = d * (1.0 / d.dot(d).max(0.000001));
        for y in top..bottom {
            let dy = y as f32 + 0.5 - a.1;
            for x in left..right {
                let rel = V(x as f32 + 0.5 - a.0, dy);
                let u = rel.dot(dt).clamp(0.0, 1.0);
                let r = ra + (rb - ra) * u;
                let delta = rel - d * u;
                let dist2 = delta.dot(delta);
                if dist2 >= (r + 0.58) * (r + 0.58) {
                    continue;
                }
                let cover = ((r - dist2.sqrt()) * 0.9 + 0.5).min(r * 1.8).min(1.0);
                if cover > 0.0 {
                    blend(
                        &mut self.pixels[(y * self.stride + x) as usize],
                        color,
                        cover * opacity,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alpha_roundtrip() {
        for i in 0..256_u32 {
            for k in 0..256 {
                let col = i * 0x01010101;
                let want = ((i * k + 127) / 255) * 0x01010101;
                assert_eq!(weighted(col, k), want);
            }
        }
    }
}
