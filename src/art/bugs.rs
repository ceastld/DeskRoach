//! Body-space lighting, ground shadows and foot placement for ants and spiders.
use super::raster::{blend, Canvas, V};
use super::Pose;
use std::f32::consts::TAU;

pub(super) fn rgb(r: f32, g: f32, b: f32) -> u32 {
    let byte = |v: f32| v.clamp(0., 255.) as u32;
    (byte(r) << 16) | (byte(g) << 8) | byte(b)
}

pub(super) fn key(c: &Canvas) -> V {
    let sun = V(-0.57, -0.82);
    V(sun.dot(c.axis), sun.dot(c.axis.perp()))
}

// Draw an ellipsoid in the body's local reference frame. Its outward normal
// and the highlight direction rotate independently as the animal turns.
pub(super) fn dome(
    c: &mut Canvas,
    center: V,
    radius: V,
    mut paint: impl FnMut(f32, f32, f32) -> u32,
) {
    let origin = c.screen(center);
    let major = c.axis;
    let minor = major.perp();
    let r = radius * c.length;
    let extent = V(
        (r.0 * major.0).hypot(r.1 * minor.0),
        (r.0 * major.1).hypot(r.1 * minor.1),
    ) + V(1., 1.);
    let lo = origin - extent;
    let hi = origin + extent;
    let u = major * (1.0 / r.0);
    let v = minor * (1.0 / r.1);
    let short = r.0.min(r.1);
    let threshold = (1. + 0.56 / short).powi(2);
    for row in (lo.1 as i32).max(0)..(hi.1.ceil() as i32).min(c.stride) {
        for col in (lo.0 as i32).max(0)..(hi.0.ceil() as i32).min(c.stride) {
            let q = V(col as f32 + 0.5, row as f32 + 0.5) - origin;
            let (x, y) = (q.dot(u), q.dot(v));
            let d = x * x + y * y;
            if d > threshold {
                continue;
            }
            let z = (1. - d).max(0.).sqrt();
            let alpha = (0.5 + (1. - d.sqrt()) * short).clamp(0., 1.);
            blend(
                &mut c.pixels[(row * c.stride + col) as usize],
                paint(x, y, z),
                alpha,
            );
        }
    }
}

// Sample a tapered tube. The callback receives distance along the shaft,
// signed lateral distance and squared distance to the nearest centerline point.
pub(super) fn tube(
    c: &mut Canvas,
    a: V,
    b: V,
    extent: f32,
    mut paint: impl FnMut(f32, f32, f32) -> (u32, f32),
) {
    let lo = V(a.0.min(b.0) - extent, a.1.min(b.1) - extent);
    let hi = V(a.0.max(b.0) + extent, a.1.max(b.1) + extent);
    let d = b - a;
    let dt = d * (1. / d.dot(d).max(1e-6));
    let side = d.unit().perp();
    for row in (lo.1 as i32).max(0)..(hi.1.ceil() as i32).min(c.stride) {
        for col in (lo.0 as i32).max(0)..(hi.0.ceil() as i32).min(c.stride) {
            let q = V(col as f32 + 0.5, row as f32 + 0.5) - a;
            let t = q.dot(dt).clamp(0., 1.);
            let v = q - d * t;
            let d2 = v.dot(v);
            if d2 < extent * extent {
                let (color, alpha) = paint(t, q.dot(side), d2);
                if alpha > 0.002 {
                    blend(&mut c.pixels[(row * c.stride + col) as usize], color, alpha);
                }
            }
        }
    }
}

pub(super) fn ground(c: &mut Canvas, center: V, radius: V) {
    let shift = V(0.031, 0.046) * c.length;
    let arm = (radius.0 - radius.1).max(0.);
    let a = c.screen(center - V(arm, 0.));
    let b = c.screen(center + V(arm, 0.));
    let r = radius.1 * 1.55 * c.length;
    let falloff = 1. / (r * r);
    tube(c, a + shift, b + shift, r, |_, _, d2| {
        let fade = 1. - d2 * falloff;
        (0x190f08, 0.65 * fade * fade)
    });
}

pub(super) fn cast(c: &mut Canvas, a: V, b: V, z: (f32, f32), radius: f32) {
    let shift = V(0.23, 0.36) * c.length;
    let (a, b) = (c.screen(a) + shift * z.0, c.screen(b) + shift * z.1);
    let opacity = 0.30 / (1.0 + (z.0 + z.1) * 5.0);
    let width = |h: f32| (radius * 1.3 + h * 0.48) * c.length + 0.57;
    let (ra, rb) = (width(z.0), width(z.1));
    tube(c, a, b, ra.max(rb), |t, _, d2| {
        let r = ra + (rb - ra) * t;
        let fade = (1. - d2 / (r * r)).max(0.);
        (0x231613, opacity * fade * fade)
    });
}

// Half a cycle planted, half a cycle swinging. The foot stays in place
// during stance for the same 0.68-body-length stride used by Motion.
pub(super) fn foot(p: &Pose, side: f32, offset: f32) -> (f32, f32) {
    let t = (p.phase / TAU + offset + if side > 0. { 0.5 } else { 0. }).rem_euclid(1.);
    let a = ((t - 0.5) * TAU).max(0.);
    let dx = if t < 0.5 {
        0.17 - t * 0.68
    } else {
        -0.17 * a.cos()
    };
    let stride = (0.53 + 0.47 * p.activity) * (1. - side * p.lag * 0.13);
    (dx * stride, a.sin() * (0.32 + 0.68 * p.activity))
}

// Keep each bend on the same side of its hip-to-foot axis as the reference
// pose. Raising the ankle also pulls the knee towards the body.
pub(super) fn joint(root: V, knee: V, rest: V, ankle: V, lift: f32) -> V {
    let u = (rest - root).unit();
    let v = (ankle - root).unit();
    let k = knee - root;
    let reach = (ankle - rest).dot(u);
    let along = k.dot(u) + 0.44 * reach - 0.035 * lift;
    root + v * along + v.perp() * (k.dot(u.perp()) * (1. - reach * 0.7))
}
