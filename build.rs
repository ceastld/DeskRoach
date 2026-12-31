use std::{fs::File, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=assets/roach.ico");
    println!("cargo:rerun-if-changed=assets/shell.png");
    println!("cargo:rerun-if-changed=assets/wolf.png");
    println!("cargo:rerun-if-changed=assets/ant.png");
    println!("cargo:rerun-if-changed=assets/fly.png");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        winresource::WindowsResource::new()
            .set_icon("assets/roach.ico")
            .set("FileDescription", "桌面宠物 · DeskRoach")
            .set("ProductName", "桌面宠物")
            .set("OriginalFilename", "DeskRoach.exe")
            .compile()
            .expect("Windows SDK resource compiler (rc.exe) required");
    }
    bake_texture("shell.png", 4).expect("Could not bake the shell texture");
    bake_texture("wolf.png", 2).expect("Could not bake the spider texture");
    bake_texture("ant.png", 4).expect("Could not bake the ant texture");
    bake_texture("fly.png", 4).expect("Could not bake the fly texture");
}

// Pre-filter the original RGBA cutout, keeping the transparent edge free of
// color bleed. Only this smaller texture is bundled in the executable.
fn bake_texture(name: &str, step: usize) -> Result<(), Box<dyn std::error::Error>> {
    let mut reader =
        png::Decoder::new(File::open(PathBuf::from("assets").join(name))?).read_info()?;
    let mut source = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut source)?;
    assert_eq!(info.color_type, png::ColorType::Rgba);
    assert_eq!(info.bit_depth, png::BitDepth::Eight);
    let (w, h) = (info.width as usize, info.height as usize);
    let samples = (step * step) as u32;
    let mut pixels = Vec::with_capacity((w / step) * (h / step) * 4);
    for row in 0..h / step {
        for column in 0..w / step {
            let mut sums = [0u32; 4];
            for y in 0..step {
                for x in 0..step {
                    let i = 4 * ((row * step + y) * w + column * step + x);
                    let a = source[i + 3] as u32;
                    for c in 0..3 {
                        sums[c] += source[i + c] as u32 * a;
                    }
                    sums[3] += a;
                }
            }
            let total = sums[3].max(1);
            for c in &sums[..3] {
                pixels.push(((c + total / 2) / total) as u8);
            }
            pixels.push(((sums[3] + samples / 2) / samples) as u8);
        }
    }
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join(name);
    let mut png = png::Encoder::new(File::create(out)?, (w / step) as u32, (h / step) as u32);
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header()?.write_image_data(&pixels)?;
    Ok(())
}
