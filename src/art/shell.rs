use super::raster::{blend, Canvas, V};
use std::array::from_fn;

type Texel = [f32; 4];

struct Level {
    width: usize,
    height: usize,
    pixels: Vec<Texel>,
}
impl Level {
    fn half(&self) -> Self {
        let (width, height) = (self.width / 2, self.height / 2);
        let mut pixels = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                let i = 2 * (y * self.width + x);
                pixels.push(from_fn(|c| {
                    (self.pixels[i][c]
                        + self.pixels[i + 1][c]
                        + self.pixels[i + self.width][c]
                        + self.pixels[i + self.width + 1][c])
                        * 0.25
                }));
            }
        }
        Self {
            width,
            height,
            pixels,
        }
    }
    #[inline]
    fn sample(&self, u: f32, v: f32) -> Texel {
        let x = u * (self.width - 1) as f32;
        let y = v * (self.height - 1) as f32;
        let index =
            (y as usize).min(self.height - 2) * self.width + (x as usize).min(self.width - 2);
        let (dx, dy) = (x.fract(), y.fract());
        let p = &self.pixels;
        from_fn(|c| {
            let a = p[index][c] + (p[index + 1][c] - p[index][c]) * dx;
            let b = p[index + self.width][c]
                + (p[index + self.width + 1][c] - p[index + self.width][c]) * dx;
            a + (b - a) * dy
        })
    }
}

pub(crate) struct Shell(Vec<Level>);
impl Shell {
    pub fn new() -> Self {
        let data = include_bytes!(concat!(env!("OUT_DIR"), "/shell.png"));
        let mut decoder = png::Decoder::new(&data[..]).read_info().unwrap();
        let mut bytes = vec![0; decoder.output_buffer_size()];
        let info = decoder.next_frame(&mut bytes).unwrap();
        let pixels = bytes
            .chunks_exact(4)
            .map(|p| {
                let a = p[3] as f32 / 255.0;
                [p[0] as f32 * a, p[1] as f32 * a, p[2] as f32 * a, a]
            })
            .collect();
        let mut levels = vec![Level {
            width: info.width as usize,
            height: info.height as usize,
            pixels,
        }];
        while levels.last().unwrap().width >= 100 {
            levels.push(levels.last().unwrap().half());
        }
        Self(levels)
    }

    pub(super) fn draw(&self, canvas: &mut Canvas, tint: f32, roll: f32, fresh: f32) {
        // A mip just above display resolution preserves wing veins in motion.
        let level = self
            .0
            .iter()
            .rev()
            .find(|l| l.width as f32 >= canvas.length * 0.98)
            .unwrap_or(&self.0[0]);
        let axis = canvas.axis;
        let side = axis.perp();
        let scale = canvas.length;
        let stride = canvas.stride;
        let light = V(-0.57, -0.82);
        let along = light.dot(axis);
        let across = light.dot(side);
        let extent = V(
            axis.0.abs() * 0.52 + side.0.abs() * 0.20,
            axis.1.abs() * 0.52 + side.1.abs() * 0.20,
        ) * scale;
        let low = canvas.origin - extent;
        let high = canvas.origin + extent;
        for y in (low.1 as i32).max(0)..(high.1.ceil() as i32).min(stride) {
            for x in (low.0 as i32).max(0)..(high.0.ceil() as i32).min(stride) {
                let r = (V(x as f32 + 0.5, y as f32 + 0.5) - canvas.origin) * (1.0 / scale);
                let (s, t) = (r.dot(axis), r.dot(side));
                let (u, v) = (0.5005 + s * 0.971, 0.501 + t * 2.578);
                if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                    continue;
                }
                let [r, g, b, a] = level.sample(u, v);
                if a < 0.004 {
                    continue;
                }
                // Rounded, ridged wing covers and a separate domed pronotum.
                // The light is fixed to the screen as the body turns under it.
                let plate = s > 0.277 + 0.8 * t * t;
                let nx = if plate {
                    (s - 0.378) * 9.1
                } else {
                    (s - 0.06) * 1.8
                };
                let ny = t * if plate { 6.6 } else { 5.55 } + roll;
                let k = (nx - along * 0.39).powi(2) * if plate { 1.0 } else { 0.31 }
                    + (ny - across * 0.50).powi(2);
                let sheen = 1.0 / (1.0 + 45.0 * k).powi(2);
                let gloss = sheen * (39.0 + 0.31 * g / a);
                let diffuse = 0.96 + 0.16 * (nx * along + ny * across).clamp(-1.0, 1.0);
                let lift = diffuse * tint / a;
                let channel = |col: f32, gain: f32, amber: f32| {
                    ((col * lift * gain + gloss + amber * fresh).min(255.0)) as u32
                };
                let rgb = (channel(r, 0.94, 56.0) << 16)
                    | (channel(g, 1.03, 37.0) << 8)
                    | channel(b, 0.99, 8.0);
                blend(&mut canvas.pixels[(y * stride + x) as usize], rgb, a);
            }
        }
    }
}

// Soft projected shadow and a small, denser contact core. The offset follows
// the light rather than rotating with the insect.
pub(super) fn shadow(canvas: &mut Canvas, bob: f32, breadth: f32) {
    let len = canvas.length;
    let center = canvas.origin + V(0.024, 0.038 + 0.009 * bob) * len;
    let a = canvas.axis;
    let width = 0.26 * breadth;
    let extent = V(
        a.0.abs() * 0.60 + a.1.abs() * width,
        a.1.abs() * 0.60 + a.0.abs() * width,
    ) * len;
    let low = center - extent;
    let high = center + extent;
    let stride = canvas.stride;
    for y in (low.1 as i32).max(0)..(high.1.ceil() as i32).min(stride) {
        for x in (low.0 as i32).max(0)..(high.0.ceil() as i32).min(stride) {
            let r = (V(x as f32 + 0.5, y as f32 + 0.5) - center) * (1.0 / len);
            let (s, t) = (r.dot(a), r.dot(a.perp()));
            let d = (s * 1.92).powi(2) + (t * (4.85 / breadth)).powi(2);
            if d < 1.56 {
                let broad = (1.0 - 0.64 * d).max(0.0);
                let core = (1.0 - 0.95 * d).max(0.0);
                let alpha = (0.47 * broad * broad + 0.34 * core) * (1.0 - 0.08 * bob);
                blend(
                    &mut canvas.pixels[(y * stride + x) as usize],
                    0x1e0e07,
                    alpha,
                );
            }
        }
    }
}
