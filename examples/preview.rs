//! Stand-alone offscreen preview. Writes RGB frames to a file or to FFmpeg.
use deskroach::Scene;
use std::{
    fs::File,
    io::Write,
    process::{Command, Stdio},
};

const W: i32 = 1280;
const H: i32 = 720;

fn backdrop() -> Vec<u8> {
    let mut out = Vec::with_capacity((W * H * 3) as usize);
    for y in 0..H {
        for x in 0..W {
            let dx = (x as f32 / W as f32 - 0.35) * 1.35;
            let dy = y as f32 / H as f32 - 0.22;
            let lum = 249.5 - 13.0 * (dx * dx + dy * dy);
            let noise = (((x * 7919) ^ (y * 65537)) % 29) as f32 / 29.0;
            let g = (lum + noise) as u8;
            out.extend_from_slice(&[g - 1, g, g + 1]);
        }
    }
    out
}

fn overlay(out: &mut [u8], x: i32, y: i32, side: i32, src: &[u32]) {
    for j in (-y).max(0)..side.min(H - y) {
        for i in (-x).max(0)..side.min(W - x) {
            let p = src[(j * side + i) as usize];
            if p == 0 {
                continue;
            }
            let weight = 255 - (p >> 24);
            let offset = (((y + j) * W + x + i) * 3) as usize;
            for k in 0..3 {
                let c = (p >> (16 - 8 * k)) & 255;
                out[offset + k] = (c + (weight * out[offset + k] as u32 + 127) / 255) as u8;
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let path = args.get(1).map_or("preview.png", String::as_str);
    let seed = args.get(2).map_or(Ok(28), |v| v.parse::<u64>())?;
    let scale = args.get(3).map_or(Ok(1.75), |v| v.parse::<f32>())?;
    let still = args.get(4).map_or(Ok(0), |v| v.parse::<usize>())?;
    let mut scene = Scene::new(seed);
    let mode = args.get(5).map_or("roach", String::as_str);
    // Frame only the chosen display corner in the close-up. A full-size
    // virtual desktop lets us render at 400% without enlarging any pixels.
    let (width, height) = if mode == "hunt" {
        (2 * W, 2 * H)
    } else {
        (W, H)
    };
    let tick = |s: &mut Scene| s.tick(1. / 60., width as f32, height as f32, scale, None);
    match mode {
        "mixed" => scene.select(None),
        "spider" => scene.select(Some(deskroach::Species::Spider)),
        "web" | "hunt" => {
            scene.select(Some(deskroach::Species::Spider));
            scene.set_count(1);
            scene.weave_now();
            if mode == "hunt" {
                for _ in 0..60 * 36 {
                    tick(&mut scene);
                    if scene.can_release_fly() {
                        break;
                    }
                }
                assert!(scene.can_release_fly(), "no finished web");
            }
        }
        "ant" => scene.select(Some(deskroach::Species::Ant)),
        "fly" => scene.select(Some(deskroach::Species::Fly)),
        "meal" => scene.set_breeding(false),
        "roach" => {}
        _ => return Err("Use roach, mixed, spider, web, hunt, ant, fly or meal".into()),
    }
    let mut output = if path.ends_with(".mp4") {
        Some(
            Command::new("ffmpeg")
                .args([
                    "-nostdin",
                    "-loglevel",
                    "error",
                    "-n",
                    "-f",
                    "rawvideo",
                    "-pix_fmt",
                    "rgb24",
                    "-s",
                    "1280x720",
                    "-r",
                    "60",
                    "-i",
                    "pipe:0",
                    "-c:v",
                    "libx264",
                    "-crf",
                    "15",
                    "-preset",
                    "fast",
                    "-pix_fmt",
                    "yuv420p",
                    "-movflags",
                    "+faststart",
                    path,
                ])
                .stdin(Stdio::piped())
                .spawn()?,
        )
    } else {
        None
    };
    let bg = backdrop();
    let mut out = bg.clone();
    let mut buf = Vec::new();
    let duration = match mode {
        "web" => 36,
        "hunt" => 8,
        _ => 13,
    };
    for frame in 0..if output.is_some() {
        60 * duration
    } else {
        still + 1
    } {
        if frame == 84 && mode == "meal" {
            scene.expire_one();
        }
        if frame == 54 && mode == "hunt" {
            scene.release_fly();
        }
        tick(&mut scene);
        if output.is_none() && frame != still {
            continue;
        }
        out.copy_from_slice(&bg);
        let mut left = 0;
        if let Some((n, _)) = scene.web_layer() {
            buf.resize((n * n) as usize, 0);
            let (x, y) = scene.paint_web(&mut buf);
            if x > 0 {
                left = width - W;
            }
            overlay(&mut out, x - left, y, n, &buf);
        }
        for i in 0..scene.layers() {
            let n = scene.size(i);
            buf.resize((n * n) as usize, 0);
            let (x, y) = scene.paint(i, &mut buf);
            overlay(&mut out, x - left, y, n, &buf);
        }
        if let Some(child) = &mut output {
            child.stdin.as_mut().unwrap().write_all(&out)?;
        } else {
            let mut encoder = png::Encoder::new(File::create_new(path)?, W as u32, H as u32);
            encoder.set_color(png::ColorType::Rgb);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.write_header()?.write_image_data(&out)?;
        }
    }
    if let Some(mut child) = output {
        assert!(child.wait()?.success());
    }
    Ok(())
}
