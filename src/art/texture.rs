use std::array::from_fn;

type Texel = [f32; 4];

pub(super) struct Level {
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
    pub(super) fn sample(&self, u: f32, v: f32) -> Texel {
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

pub(super) struct Texture(Vec<Level>);
impl Texture {
    pub(super) fn decode(data: &[u8]) -> Self {
        let mut decoder = png::Decoder::new(data).read_info().unwrap();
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
        while let Some(level) = levels.last() {
            if level.width.min(level.height) < 32 {
                break;
            }
            levels.push(level.half());
        }
        Self(levels)
    }

    pub(super) fn level(&self, width: f32) -> &Level {
        self.0
            .iter()
            .rev()
            .find(|l| l.width as f32 >= width)
            .unwrap_or(&self.0[0])
    }
}
