//! Dorsal color maps for the small species. Each body section has its own
//! pivot and rounded surface. Lighting stays fixed as the insect turns.
use super::ant::{abdomen_angle, head_angle};
use super::bugs::rgb;
use super::raster::{blend, Canvas, V};
use super::texture::{Level, Texture};
use super::Pose;
use std::sync::OnceLock;

static ANT: OnceLock<Texture> = OnceLock::new();
static FLY: OnceLock<Texture> = OnceLock::new();

struct Coat<'a> {
    level: &'a Level,
    // Texture center and span of one body length in UV coordinates.
    center: V,
    span: V,
    tint: f32,
}

enum Surface {
    Chitin,
    Down,
    Eyes,
}

impl Coat<'_> {
    // Adjacent sections overlap just inside the dark neck/waist. Rotating
    // about that joint keeps the cuticle continuous even during fast turns.
    fn section(
        &self,
        c: &mut Canvas,
        x: (f32, f32),
        hinge: f32,
        angle: f32,
        half_width: f32,
        material: Surface,
    ) {
        let (sin, cos) = angle.sin_cos();
        let axis = c.axis * cos + c.axis.perp() * sin;
        let cross = axis.perp();
        let mid = (x.0 + x.1) * 0.5;
        let radius = (x.1 - x.0) * 0.5;
        let origin = c.screen(V(hinge, 0.)) + axis * ((mid - hinge) * c.length);
        let half_height = 0.5 / self.span.1 + 0.012;
        let extent = V(
            axis.0.abs() * radius + cross.0.abs() * half_height,
            axis.1.abs() * radius + cross.1.abs() * half_height,
        ) * c.length;
        let sun = V(-0.57, -0.82);
        let light = V(sun.dot(axis), sun.dot(cross));
        let low = origin - extent;
        let high = origin + extent;
        for y in (low.1 as i32).max(0)..(high.1.ceil() as i32).min(c.stride) {
            for x in (low.0 as i32).max(0)..(high.0.ceil() as i32).min(c.stride) {
                let delta = V(x as f32 + 0.5, y as f32 + 0.5) - origin;
                let along = delta.dot(axis) / c.length;
                if along.abs() > radius {
                    continue;
                }
                let across = delta.dot(cross) / c.length;
                let u = self.center.0 + (mid + along) * self.span.0;
                let v = self.center.1 + across * self.span.1;
                if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                    continue;
                }
                let [r, g, b, a] = self.level.sample(u, v);
                if a < 0.005 {
                    continue;
                }
                let mut normal = V(along / radius, across / half_width);
                let gloss = match material {
                    Surface::Chitin => 26.,
                    Surface::Down => 4.,
                    Surface::Eyes if r > g * 1.42 => {
                        // Compound eyes sit on either side of a matte frons.
                        normal = V(
                            (mid + along - 0.414) / 0.074,
                            (across - 0.093 * across.signum()) / 0.062,
                        );
                        36.
                    }
                    Surface::Eyes => 5.,
                };
                let reflected = normal - light * 0.48;
                let spec = gloss / (1. + 14. * reflected.dot(reflected)).powi(2);
                let diffuse = (0.96 + 0.24 * normal.dot(light)).clamp(0.64, 1.20);
                let k = self.tint * diffuse / a;
                let color = rgb(r * k + spec, g * k + spec, b * k + 1.05 * spec);
                blend(&mut c.pixels[(y * c.stride + x) as usize], color, a);
            }
        }
    }
}

pub(super) fn ant(c: &mut Canvas, p: &Pose) {
    let tex =
        ANT.get_or_init(|| Texture::decode(include_bytes!(concat!(env!("OUT_DIR"), "/ant.png"))));
    let coat = Coat {
        level: tex.level(c.length * 1.18),
        center: V(0.5, 350. / 724.),
        span: V(1., 3.),
        tint: p.tint * (1. + 0.30 * (1. - p.maturity)),
    };
    coat.section(
        c,
        (-0.50, -0.080),
        -0.087,
        abdomen_angle(p),
        0.15,
        Surface::Chitin,
    );
    coat.section(c, (-0.094, 0.280), 0., 0., 0.084, Surface::Chitin);
    coat.section(
        c,
        (0.262, 0.50),
        0.27,
        head_angle(p),
        0.111,
        Surface::Chitin,
    );
}

pub(super) fn fly(c: &mut Canvas, p: &Pose, grooming: f32) {
    let tex =
        FLY.get_or_init(|| Texture::decode(include_bytes!(concat!(env!("OUT_DIR"), "/fly.png"))));
    let coat = Coat {
        level: tex.level(c.length * 1.38),
        center: V(875. / 1774., 448. / 887.),
        span: V(1590. / 1774., 1590. / 887.),
        tint: p.tint * (1. + 0.11 * (1. - p.maturity)),
    };
    let watch = 0.05 * grooming * (p.time * 17.8).sin() + 0.032 * p.lag;
    coat.section(c, (-0.536, 0.012), 0., -0.043 * p.lag, 0.188, Surface::Down);
    coat.section(c, (-0.009, 0.32), 0., 0., 0.189, Surface::Down);
    coat.section(c, (0.290, 0.54), 0.305, watch, 0.164, Surface::Eyes);
}

#[cfg(test)]
mod tests {
    use super::super::{Shell, V};
    use super::Pose;
    use crate::Species;

    #[test]
    fn joints_stay_connected_and_wings_clear_the_bitmap() {
        let shell = Shell::new();
        for species in [Species::Ant, Species::Fly] {
            let mut p = Pose {
                species,
                flight: 0.,
                caught: 0.,
                bite: 0.,
                center: V(0., 0.),
                bounds: V(800., 600.),
                heading: 0.,
                length: 64.,
                time: 0.,
                phase: 0.,
                activity: 0.,
                alert: 0.,
                lag: 0.,
                tint: 1.,
                maturity: 1.,
            };
            let n = p.size() as usize;
            let mut pixels = vec![0; n * n];
            for i in 0..72 {
                p.time = i as f32 / 60.;
                p.phase = p.time * 18.;
                p.lag = (p.time * 9.).sin();
                p.flight = if i < 24 {
                    0.
                } else {
                    ((i - 24) as f32 / 12.).min(1.)
                };
                p.activity = p.flight;
                p.heading = if i < 24 { 0. } else { p.time * 10. };
                p.paint(&shell, &mut pixels, n as i32);
                if i < 24 {
                    // Include both pivots. The dark neck must not open onto
                    // the desktop when the head and abdomen turn apart.
                    let mid = (n / 2) * n + n / 2;
                    assert!(
                        pixels[mid - 22..mid + 24].iter().all(|c| c >> 24 > 190),
                        "{species:?} frame {i}"
                    );
                }
                for j in 0..n {
                    let edges = [
                        pixels[j],
                        pixels[(n - 1) * n + j],
                        pixels[j * n],
                        pixels[j * n + n - 1],
                    ];
                    assert_eq!(edges, [0; 4], "{species:?} frame {i}");
                }
            }
        }
    }
}
