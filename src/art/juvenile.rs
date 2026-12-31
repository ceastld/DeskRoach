//! Curved abdominal plates, developing wing pads and a ridged egg case.
//! Shape and lighting are evaluated in body space at the current pixel size.
use super::raster::{blend, Canvas, V};
use super::shell;

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(super) fn rgb(r: f32, g: f32, b: f32) -> u32 {
    let byte = |c: f32| c.clamp(0.0, 255.0) as u32;
    (byte(r) << 16) | (byte(g) << 8) | byte(b)
}

// Metallic glints are tied to the light, not painted into the plates.
fn glint(dx: f32, dy: f32) -> f32 {
    1.0 / (1.0 + dx * dx + dy * dy).powi(2)
}

// Walk only the bounding rectangle of the projected body. This is important
// for hatchlings, which occupy a small part of their retained adult surface.
pub(super) fn shade(c: &mut Canvas, bounds: V, mut sample: impl FnMut(f32, f32) -> (u32, f32)) {
    let axis = c.axis;
    let side = axis.perp();
    let extent = V(
        axis.0.abs() * bounds.0 + side.0.abs() * bounds.1,
        axis.1.abs() * bounds.0 + side.1.abs() * bounds.1,
    ) * c.length
        + V(1.0, 1.0);
    let low = c.origin - extent;
    let high = c.origin + extent;
    let inv = 1.0 / c.length;
    for y in (low.1 as i32).max(0)..(high.1.ceil() as i32).min(c.stride) {
        for x in (low.0 as i32).max(0)..(high.0.ceil() as i32).min(c.stride) {
            let rel = (V(x as f32 + 0.5, y as f32 + 0.5) - c.origin) * inv;
            let (color, alpha) = sample(rel.dot(axis), rel.dot(side));
            if alpha > 0.002 {
                blend(&mut c.pixels[(y * c.stride + x) as usize], color, alpha);
            }
        }
    }
}

pub(super) struct Juvenile {
    pub fresh: f32,
    pub width: f32,
    wings: f32,
}

impl Juvenile {
    pub fn new(maturity: f32) -> Self {
        Self {
            fresh: 1.0 - smooth(0.0, 0.17, maturity),
            width: 0.30 * (1.0 - smooth(0.36, 1.0, maturity)),
            wings: smooth(0.65, 1.0, maturity),
        }
    }

    pub fn draw(&self, c: &mut Canvas, tint: f32, roll: f32) {
        let light = V(-0.57, -0.82);
        let key = V(light.dot(c.axis), light.dot(c.axis.perp()));
        let half_width = 0.181 * (1.0 + self.width);
        let aa = 1.0 / c.length;
        let fresh = self.fresh;
        let detail = smooth(14.0, 62.0, c.length);
        shade(c, V(0.51, 0.25), |x, y| {
            let nx = (x + 0.062) / 0.439;
            let ny = y / half_width;
            let radius2 = nx * nx + ny * ny;
            if radius2 > 1.0 + aa * 5.0 || x > 0.31 {
                return (0, 0.0);
            }
            // The wing tips advance from the thorax, gradually obscuring
            // the abdominal plates but retaining the head and its sockets.
            let bud = 4.0 * self.wings * (1.0 - self.wings);
            let wing_edge = 0.276 + 0.045 * ny * ny - self.wings * (0.90 - 0.12 * ny * ny)
                + bud * (0.155 * (ny.abs() - 0.30).powi(2) + 0.018 * ny);
            let cover = 1.0
                - smooth(
                    wing_edge - 0.034 - 0.041 * bud,
                    wing_edge + 0.008 + 0.018 * bud,
                    x,
                );
            if cover <= 0.0 {
                return (0, 0.0);
            }
            // Leave some of the original chitin microtexture visible between
            // plate seams. The broader juvenile silhouette stays opaque.
            let texture = 1.0 - (0.14 + 0.11 * bud) * (1.0 - smooth(0.22, 0.61, radius2));
            let alpha = cover * texture * (1.0 - smooth(1.0 - 4.0 * aa, 1.0 + 4.0 * aa, radius2));
            let arc = x + 0.039 * ny * ny + 0.041 * (x.abs() - 0.075) * ny * ny;
            let plates = if arc < 0.09 {
                (arc - 0.09) * 12.2
            } else {
                (arc - 0.09) * 10.0
            };
            let u = plates.rem_euclid(1.0);
            let seam = u.min(1.0 - u);
            let relief = 0.57 + 0.43 * detail;
            let groove = 1.0 - smooth(0.0, 0.15 + 0.12 * (1.0 - detail), seam);
            let rim = 1.0 - smooth(0.0, 0.11 + 0.08 * (1.0 - detail), (u - 0.18).abs());
            let ridge = (u - 0.5) * 0.43;
            let top = nx * 0.56 + ridge;
            let across = ny + roll;
            let diffuse = 0.97 + 0.26 * (top * key.0 + across * key.1) - 0.27 * radius2;
            let varnish = glint((top - 0.29 * key.0) * 3.4, (across - 0.50 * key.1) * 5.4);
            let twin = glint((nx + 0.08) * 1.3, (ny.abs() - 0.51) * 8.0);
            let shine = (89.0 * varnish + 28.0 * twin) * (1.0 - 0.78 * groove);
            let edge = 1.0 - smooth(0.0, 0.125, (radius2 - 0.77).abs());
            let fleck = edge * (0.42 + 0.58 * rim) * ny.abs();
            let amber = 0.68 * fleck + 0.26 * rim * relief;
            let lightness = diffuse
                * tint
                * (1.0 - 0.58 * groove * relief)
                * (1.0 - 0.69 * smooth(0.82, 0.99, radius2));
            let r = lightness * (75.0 + 106.0 * fresh + 119.0 * amber) + shine;
            let g = lightness * (28.0 + 68.0 * fresh + 73.0 * amber) + shine * 0.92;
            let b = lightness * (15.0 + 19.0 * fresh + 24.0 * amber) + shine * 0.80;
            (rgb(r, g, b), alpha)
        });
    }
}

pub(crate) struct Egg {
    pub species: crate::Species,
    pub center: V,
    pub heading: f32,
    pub length: f32,
    pub progress: f32,
}

impl Egg {
    pub fn size(&self) -> i32 {
        (0.80 * self.length).ceil() as i32 * 2 + 4
    }
    pub fn paint(&self, pixels: &mut [u32]) -> (i32, i32) {
        let stride = self.size();
        debug_assert_eq!(pixels.len(), (stride * stride) as usize);
        pixels.fill(0);
        let x = self.center.0.round() as i32 - stride / 2;
        let y = self.center.1.round() as i32 - stride / 2;
        let p = self.progress.clamp(0.0, 1.0);
        let shake = smooth(0.74, 1.0, p) * ((p * 114.0).sin() + 0.46 * (p * 191.0).sin());
        let axis = V::angle(self.heading + 0.062 * shake);
        let mut c = Canvas {
            pixels,
            stride,
            axis,
            length: self.length,
            origin: self.center - V(x as f32, y as f32)
                + axis.perp() * (0.025 * shake * self.length),
        };
        shell::shadow(&mut c, 0.5 * shake, 1.31);
        let key = V(-0.57, -0.82);
        let along = key.dot(axis);
        let across = key.dot(axis.perp());
        let aa = 1.0 / self.length;
        let split = smooth(0.88, 1.0, p);
        if self.species != crate::Species::Roach {
            if self.species == crate::Species::Spider {
                shade(&mut c, V(0.5, 0.49), |s, t| {
                    let radius = (s * 2.18).powi(2) + (t * 2.36).powi(2);
                    let fiber = 0.035 * (s * 130.0 + (t * 30.0).sin() * 5.0).sin();
                    let light = (1.0 - 0.47 * radius + 0.3 * (s * along + t * across) + fiber)
                        .clamp(0.0, 1.0);
                    let crack = (1.0
                        - smooth(0.01, 0.08, (s + t * 0.24 + 0.027 * (34.0 * t).sin()).abs()))
                        * split;
                    let l = light * (1.0 - 0.9 * crack);
                    (
                        rgb(236.0 * l, 209.0 * l, 160.0 * l),
                        1.0 - smooth(1.0 - aa * 2.4, 1.0 + aa * 2.4, radius),
                    )
                });
            } else {
                for i in 0..5 {
                    let u = i as f32;
                    let a = V((u - 2.0) * 0.177, 0.065 * (u * 3.7).cos());
                    let b = V::angle(1.0 + 0.25 * (u * 2.6).sin()) * (0.19 + 0.06 * split);
                    c.stroke(a - b, a + b, 0.103, 0.092, 0x593a24, 0.92);
                    c.stroke(
                        a - b,
                        a + b,
                        0.079,
                        0.071,
                        if self.species == crate::Species::Ant {
                            0xe5c396
                        } else {
                            0xd5c5a8
                        },
                        1.0,
                    );
                    c.stroke(a - b * 0.8, a + b * 0.3, 0.038, 0.022, 0xffefcf, 0.84);
                }
            }
            return (x, y);
        }
        let detail = smooth(10.0, 37.0, self.length);
        shade(&mut c, V(0.51, 0.30), |s, t| {
            let lx = 2.03 * s;
            let ey = t - 0.032 * lx * lx;
            let ny = ey / 0.235;
            // Rounded ends and slight taper. Short scallops along the top
            // form the serrated longitudinal crest of the capsule.
            let arc = s + 0.023 * ny * ny;
            let u = (arc * 10.6 + 0.40).rem_euclid(1.0);
            let fold = (2.0 * u - 1.0).abs();
            let height = ny + smooth(-0.65, -1.03, ny) * 0.085 * (1.0 - fold);
            let radius2 = lx.powi(4) + height * height * (1.0 + 0.115 * lx);
            if radius2 > 1.0 + aa * 4.0 {
                return (0, 0.0);
            }
            let alpha = 1.0 - smooth(1.0 - 4.0 * aa, 1.0 + 4.0 * aa, radius2);
            let ridge = 1.0 - smooth(0.0, 0.20, (ny + 0.87).abs());
            let furrow = fold.powi(4) * (0.39 + 0.61 * detail);
            let nx = lx.powi(3) + 0.28 * (u - 0.5);
            let shine = glint((nx - 0.32 * along) * 3.4, (ny - 0.47 * across) * 4.1);
            let exposure = (0.94 + 0.21 * (along * nx + across * ny) - 0.41 * radius2)
                * (1.0 - 0.47 * furrow)
                + 0.19 * ridge;
            let highlight = 66.0 * shine + ridge * (24.0 + 28.0 * (1.0 - fold));
            let seam = (ny + 0.64 + 0.046 * fold).abs();
            let gap = split * (1.0 - smooth(0.16, 0.95, lx.abs())) * 0.24;
            let crack = 1.0 - smooth(gap, gap + 0.10 + 1.1 * aa, seam);
            let weight = 1.0 - crack * (0.47 + 0.44 * split);
            let r = weight * (142.0 * exposure + highlight);
            let g = weight * (60.0 * exposure + highlight * 0.86);
            let b = weight * (21.0 * exposure + highlight * 0.67);
            (rgb(r, g, b), alpha)
        });
        (x, y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn egg_shakes_open_without_clipping_or_resizing() {
        for len in [11.0, 26.0, 65.0] {
            let mut egg = Egg {
                species: crate::Species::Roach,
                center: V(521.3, 120.8),
                heading: 1.29,
                length: len,
                progress: 0.0,
            };
            let n = egg.size() as usize;
            let mut pixels = vec![0; n * n];
            let origin = egg.paint(&mut pixels);
            let initial = pixels.clone();
            for i in 0..=12 {
                egg.progress = 0.75 + i as f32 / 48.0;
                assert_eq!(egg.size(), n as i32);
                assert_eq!(egg.paint(&mut pixels), origin);
                assert_eq!(pixels[n / 2 * n + n / 2] >> 24, 255);
                for j in 0..n {
                    assert_eq!(pixels[j] | pixels[(n - 1) * n + j], 0);
                    assert_eq!(pixels[j * n] | pixels[(j + 1) * n - 1], 0);
                }
            }
            assert_ne!(initial, pixels);
        }
    }
}
