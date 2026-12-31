mod ant;
mod bugs;
mod fly;
mod juvenile;
mod limbs;
mod raster;
mod remains;
mod shell;
mod spider;

use crate::Species;
pub(crate) use juvenile::Egg;
use raster::Canvas;
pub(crate) use raster::V;
pub(crate) use remains::Remains;
pub(crate) use shell::Shell;

pub(crate) struct Pose {
    pub species: Species,
    pub flight: f32,
    pub center: V,
    pub bounds: V,
    pub heading: f32,
    pub length: f32,
    pub time: f32,
    pub phase: f32,
    pub activity: f32,
    pub alert: f32,
    pub lag: f32,
    pub tint: f32,
    pub maturity: f32,
}

impl Pose {
    pub fn size_for(length: f32) -> i32 {
        (1.56 * length).ceil() as i32 * 2 + 4
    }
    pub fn size(&self) -> i32 {
        Self::size_for(self.length)
    }
    pub fn paint(&self, shell: &Shell, pixels: &mut [u32], stride: i32) -> (i32, i32) {
        // A growing nymph keeps one DIB sized for its eventual adult length.
        debug_assert!(stride >= self.size());
        debug_assert_eq!(pixels.len(), (stride * stride) as usize);
        pixels.fill(0);
        let x = self.center.0.round() as i32 - stride / 2;
        let y = self.center.1.round() as i32 - stride / 2;
        let axis = V::angle(self.heading);
        let bob = (2.0 * self.phase).cos() * self.activity;
        let lean = self.phase.sin() * self.activity;
        let sway = 0.008 * lean;
        let mut canvas = Canvas {
            pixels,
            stride,
            origin: self.center - V(x as f32, y as f32) + axis.perp() * (sway * self.length),
            axis,
            length: self.length,
        };
        match self.species {
            Species::Ant => ant::draw(&mut canvas, self),
            Species::Spider => spider::draw(&mut canvas, self),
            Species::Fly => fly::draw(&mut canvas, self),
            Species::Roach => {
                let juvenile = juvenile::Juvenile::new(self.maturity);
                shell::shadow(&mut canvas, bob, 1.0 + juvenile.width);
                limbs::legs(&mut canvas, self);
                limbs::feelers(&mut canvas, self);
                let roll = lean * 0.045 + self.lag * 0.048;
                shell.draw(&mut canvas, self.tint, roll, juvenile.fresh);
                if self.maturity < 1.0 {
                    juvenile.draw(&mut canvas, self.tint, roll);
                }
            }
        }
        (x, y)
    }
}
