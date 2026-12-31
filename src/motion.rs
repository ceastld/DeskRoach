//! Distances used by the steering logic are in body lengths.
use crate::art::V;
use crate::Species;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

pub(super) struct Rng(pub(super) u64);

impl Rng {
    // Separate streams even for bugs created with adjacent seeds.
    pub(super) fn uniform(&mut self, low: f32, high: f32) -> f32 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        let u = ((z ^ (z >> 31)) >> 40) as f32 / 16777216.0;
        low + (high - low) * u
    }
}

#[derive(Copy, Clone, PartialEq)]
enum Mode {
    Rest,
    Roam,
    Follow(usize, f32),
    Hide(usize),
}

pub struct Motion {
    pub kind: Species,
    pub trail_heading: Option<f32>,
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub speed: f32,
    pub phase: f32,
    pub alert: f32,
    rng: Rng,
    mode: Mode,
    aim: f32,
    pace: f32,
    time_left: f32,
    veer: f32,
    veer_time: f32,
    last_mouse: Option<(f32, f32)>,
    size: (f32, f32, f32),
    pub walls: Option<crate::desktop::Rect>,
}

impl Motion {
    pub fn new(seed: u64, width: f32, height: f32, len: f32) -> Self {
        let mut rng = Rng(seed);
        let x = width * rng.uniform(0.09, 0.91);
        let y = height * rng.uniform(0.12, 0.88);
        let inward = (height * 0.5 - y).atan2(width * 0.5 - x);
        let angle = wrap(inward + rng.uniform(-1.85, 1.85));
        Self {
            kind: Species::Roach,
            trail_heading: None,
            x,
            y,
            angle,
            speed: len * rng.uniform(2.1, 4.3),
            phase: rng.uniform(0.0, TAU),
            alert: 0.0,
            mode: Mode::Roam,
            aim: angle,
            pace: rng.uniform(4.3, 7.8),
            time_left: rng.uniform(0.29, 0.86),
            veer: 0.0,
            veer_time: 0.0,
            last_mouse: None,
            size: (width, height, len),
            walls: None,
            rng,
        }
    }

    // Indexed by the outward normal's angle in quarter turns clockwise.
    fn gaps(&self) -> [f32; 4] {
        let (w, h, len) = self.size;
        let (left, top, right, bottom) = self.walls.unwrap_or((0.0, 0.0, w, h));
        [
            (right - self.x) / len,
            (bottom - self.y) / len,
            (self.x - left) / len,
            (self.y - top) / len,
        ]
    }

    pub fn scatter(&mut self) {
        let direction = self.angle + self.rng.uniform(-2.6, 2.6);
        self.flee(direction);
    }

    // A longer, wavering flight toward an edge. Bank into the new heading
    // instead of snapping to it, and keep flying at the point of impact.
    pub fn swoop(&mut self, dt: f32, target: V, len: f32, time: f32) {
        let steps = (dt * 120.).ceil().max(1.);
        let h = dt / steps;
        for i in 0..steps as u32 {
            let d = target - V(self.x, self.y);
            let distance = d.dot(d).sqrt();
            let t = time + i as f32 * h;
            let drift =
                (0.4 * (t * 9.).sin() + 0.23 * (t * 16.).cos()) * (distance / (len * 9.)).min(1.);
            let error = wrap(d.1.atan2(d.0) + drift - self.angle);
            let turn = error.clamp(-17. * h, 17. * h);
            self.angle = wrap(self.angle + turn);
            let speed = (len * 17. + (distance * 0.68).min(len * 32.)) * error.cos().max(0.);
            self.speed += (speed - self.speed) * (1. - (-25. * h).exp());
            let step = distance.min(self.speed * h);
            let v = V::angle(self.angle) * step;
            self.x += v.0;
            self.y += v.1;
            self.advance_gait(step, turn, len, h);
        }
        self.aim = self.angle;
        self.mode = Mode::Roam;
        self.time_left = 0.;
    }

    // Follow a designated meeting point with the same foot cadence as normal
    // walking. The final change of heading is made only once the body arrives.
    pub fn meet(&mut self, dt: f32, size: (f32, f32, f32), target: V, face: f32) {
        self.size = size;
        let len = size.2;
        self.alert = 0.0;
        self.last_mouse = None;
        let steps = ((dt * 120.0).ceil() as u32).max(1);
        let h = dt / steps as f32;
        for _ in 0..steps {
            let dx = target.0 - self.x;
            let dy = target.1 - self.y;
            let distance = dx.hypot(dy);
            let arrived = distance < 0.021 * len;
            let aim = if arrived { face } else { dy.atan2(dx) };
            let error = wrap(aim - self.angle);
            let turn = error.clamp(-14.0 * h, 14.0 * h);
            self.angle = wrap(self.angle + turn);
            let desired = if arrived {
                0.0
            } else {
                (distance * 6.2).min(6.4 * len + 0.65 * distance) * error.cos().max(0.0)
            };
            self.speed += (desired - self.speed) * (1.0 - (-24.0 * h).exp());
            let travel = if arrived {
                0.0
            } else {
                (h * self.speed).min(distance)
            };
            let (s, c) = self.angle.sin_cos();
            self.x += c * travel;
            self.y += s * travel;
            self.advance_gait(travel, turn, len, h);
        }
        self.aim = self.angle;
        self.mode = Mode::Roam;
        self.time_left = 0.0;
    }

    // On silk a spider can sidestep while turning. Steer the body toward
    // the next junction and tie the gait to actual distance travelled.
    pub fn spin(&mut self, dt: f32, target: V, length: f32, pace: f32) -> bool {
        let delta = target - V(self.x, self.y);
        let distance = delta.dot(delta).sqrt();
        if distance < 0.002 * length {
            return true;
        }
        let turn = wrap(delta.1.atan2(delta.0) - self.angle).clamp(-17. * dt, 17. * dt);
        self.angle = wrap(self.angle + turn);
        self.aim = self.angle;
        let forward = delta.unit().dot(V::angle(self.angle));
        let desired = pace * (0.23 + 0.77 * forward.max(0.));
        self.speed += (desired - self.speed) * (1. - (-31. * dt).exp());
        let travel = distance.min(self.speed * dt);
        let step = delta * (travel / distance);
        self.x += step.0;
        self.y += step.1;
        self.advance_gait(travel, turn, length, dt);
        travel >= distance
    }

    // Used for the parents parting and the staggered emergence of nymphs.
    pub fn depart(&mut self, heading: f32, len: f32, newborn: bool) {
        self.aim = wrap(heading);
        self.angle = self.aim;
        self.mode = Mode::Roam;
        self.veer = 0.0;
        self.veer_time = 0.19;
        self.alert = 0.0;
        self.pace = self.rng.uniform(4.8, 7.7);
        self.speed = len * if newborn { 3.3 } else { 1.0 };
        self.time_left = if newborn { 0.42 } else { 0.55 };
        self.last_mouse = None;
    }

    fn advance_gait(&mut self, travel: f32, turn: f32, len: f32, h: f32) {
        // Keep the cadence below the point where the legs strobe at 60 Hz.
        let stride = match self.kind {
            Species::Spider | Species::Ant => 0.68,
            _ => 0.46 * (0.54 + 0.46 * (self.speed / (len * 3.0)).min(1.0)),
        };
        let cycles = ((travel / len + 0.15 * turn.abs()) / stride).min(18.0 * h);
        self.phase = (self.phase + TAU * cycles).rem_euclid(TAU);
    }

    // Deflect a head-on encounter once. The other animal makes its own
    // decision, so a resting animal stays in place when another runs past.
    pub fn sidestep(&mut self, bearing: f32) {
        if matches!(self.mode, Mode::Rest | Mode::Hide(_)) || self.alert > 0.45 {
            return;
        }
        let delta = wrap(bearing - self.aim);
        if delta.abs() > 0.67 || wrap(bearing - self.angle).abs() > 0.9 {
            return;
        }
        self.mode = Mode::Roam;
        let side = if delta > 0.0 { -1.0 } else { 1.0 };
        self.aim = wrap(bearing + side * self.rng.uniform(0.98, 1.46));
        self.time_left = self.time_left.max(0.25);
    }

    fn flee(&mut self, away: f32) {
        // Score escape routes before turning, so a cornered insect can bolt
        // past the pointer instead of repeatedly running into the same wall.
        let gaps = self.gaps();
        let mut best = f32::NEG_INFINITY;
        let base = away + self.rng.uniform(-0.19, 0.19);
        for i in 0..16 {
            let a = base + i as f32 * TAU / 16.0;
            let (dy, dx) = a.sin_cos();
            let clearance = (gaps[0] - 3.2 * dx)
                .min(gaps[1] - 3.2 * dy)
                .min(gaps[2] + 3.2 * dx)
                .min(gaps[3] + 3.2 * dy);
            let score =
                (a - base).cos() + 0.18 * (a - self.angle).cos() + 1.4 * (clearance - 0.4).min(0.0);
            if score > best {
                best = score;
                self.aim = wrap(a);
            }
        }
        self.mode = Mode::Roam;
        self.alert = 1.0;
        self.pace = self.rng.uniform(10.7, 14.0);
        self.time_left = self.rng.uniform(0.41, 0.69);
        self.veer_time = 0.0;
    }

    pub fn rest(&mut self, duration: f32) {
        self.mode = Mode::Rest;
        self.pace = 0.0;
        self.time_left = duration;
    }

    fn next_bout(&mut self) {
        let gaps = self.gaps();
        let edge = (0..4).min_by(|&i, &j| gaps[i].total_cmp(&gaps[j])).unwrap();
        let d = gaps[edge];
        if matches!(self.mode, Mode::Hide(_)) {
            let duration = self.rng.uniform(0.25, 1.35);
            self.rest(duration);
            return;
        }
        if d < 0.20 {
            // Leave enough time to turn and emerge before another pause.
            let turn = if gaps[(edge + 1) % 4] < 1.25 {
                0.75
            } else if gaps[(edge + 3) % 4] < 1.25 {
                -0.75
            } else {
                self.rng.uniform(-0.68, 0.68)
            };
            self.mode = Mode::Roam;
            self.aim = edge as f32 * FRAC_PI_2 + PI + turn;
            self.pace = self.rng.uniform(3.5, 6.2);
            self.time_left = self.rng.uniform(0.60, 0.95);
            self.veer_time = 0.0;
            return;
        }
        if self.kind != Species::Roach {
            let rest_chance = match self.kind {
                Species::Spider => 0.86,
                Species::Ant => 0.18,
                _ => 0.72,
            };
            if self.mode != Mode::Rest && self.rng.uniform(0.0, 1.0) < rest_chance {
                let (lo, hi) = match self.kind {
                    Species::Spider => (0.45, 2.7),
                    Species::Ant => (0.04, 0.25),
                    _ => (0.48, 2.1),
                };
                let duration = self.rng.uniform(lo, hi);
                self.rest(duration);
                return;
            }
            self.mode = Mode::Roam;
            let (speed, span, spread) = match self.kind {
                Species::Spider => (
                    self.rng.uniform(5.2, 10.6),
                    self.rng.uniform(0.14, 0.46),
                    1.38,
                ),
                Species::Ant => (
                    self.rng.uniform(3.3, 6.7),
                    self.rng.uniform(0.42, 1.5),
                    0.71,
                ),
                _ if self.rng.uniform(0.0, 1.0) < 0.28 => (
                    self.rng.uniform(0.5, 1.4),
                    self.rng.uniform(0.18, 0.75),
                    0.55,
                ),
                _ => (
                    self.rng.uniform(11.0, 19.0),
                    self.rng.uniform(0.24, 0.88),
                    2.1,
                ),
            };
            self.aim = if d < 1.0 {
                edge as f32 * FRAC_PI_2 + PI + self.rng.uniform(-0.9, 0.9)
            } else {
                self.angle + self.rng.uniform(-spread, spread)
            };
            self.pace = speed;
            self.time_left = span;
            self.veer_time = 0.0;
            return;
        }
        if self.mode != Mode::Rest && self.rng.uniform(0.0, 1.0) < 0.61 {
            let duration = if self.rng.uniform(0.0, 1.0) < 0.67 {
                self.rng.uniform(0.07, 0.37)
            } else {
                self.rng.uniform(0.48, 1.97)
            };
            self.rest(duration);
            return;
        }
        self.mode = Mode::Roam;
        self.aim = if d < 1.1 {
            edge as f32 * FRAC_PI_2 + PI + self.rng.uniform(-1.09, 1.09)
        } else if self.rng.uniform(0.0, 1.0) < 0.28 {
            self.rng.uniform(-PI, PI)
        } else {
            self.angle + self.rng.uniform(-0.87, 0.87)
        };
        if self.rng.uniform(0.0, 1.0) < 0.52 {
            self.pace = self.rng.uniform(0.64, 2.4);
            self.time_left = self.rng.uniform(0.43, 1.84);
        } else {
            self.pace = self.rng.uniform(4.7, 9.3);
            self.time_left = self.rng.uniform(0.18, 0.89);
        }
        self.veer_time = 0.0;
    }

    fn steer(&mut self, dt: f32) -> f32 {
        let gaps = self.gaps();
        if let Mode::Hide(edge) = self.mode {
            if gaps[edge] < -0.23 {
                self.time_left = 0.0;
            }
            return self.aim;
        }

        // Start the turn before the body reaches the wall. If another wall
        // comes up mid-follow, continue around the corner.
        let (dy, dx) = self.aim.sin_cos();
        for (edge, toward) in [dx, dy, -dx, -dy].into_iter().enumerate() {
            if matches!(self.mode, Mode::Follow(i, _) if i == edge)
                || toward < 0.11
                || gaps[edge] > 0.39 + 0.09 * self.pace * toward
            {
                continue;
            }
            let normal = edge as f32 * FRAC_PI_2;
            if self.alert <= 0.0 && self.kind == Species::Roach && self.rng.uniform(0.0, 1.0) < 0.14
            {
                self.mode = Mode::Hide(edge);
                self.aim = normal + self.rng.uniform(-0.31, 0.31);
                self.pace = 3.8;
                self.time_left = 0.63;
                return self.aim;
            }
            let left = gaps[(edge + 3) % 4];
            let right = gaps[(edge + 1) % 4];
            let side = if left < 1.65 || right < 1.65 {
                if right > left {
                    1.0
                } else {
                    -1.0
                }
            } else if (self.aim - normal).sin() > self.rng.uniform(-0.15, 0.15) {
                1.0
            } else {
                -1.0
            };
            self.mode = Mode::Follow(edge, side);
            if self.alert < 0.25 {
                self.time_left = self.rng.uniform(0.56, 1.91);
                self.pace = self.rng.uniform(2.0, 6.3);
            }
            break;
        }
        self.veer_time -= dt;
        if self.veer_time <= 0.0 {
            self.veer_time = self.rng.uniform(0.09, 0.31);
            let spread = if self.pace < 2.5 { 0.32 } else { 0.10 };
            self.veer = self.rng.uniform(-spread, spread);
        }
        if let Mode::Follow(edge, side) = self.mode {
            let correction = ((gaps[edge] - 0.46) * 0.94).clamp(-0.89, 0.67);
            self.aim = edge as f32 * FRAC_PI_2 + side * (FRAC_PI_2 - correction);
        }
        if self.kind == Species::Ant
            && self.alert == 0.0
            && self.mode == Mode::Roam
            && gaps.iter().all(|&gap| gap > 0.95)
        {
            if let Some(scent) = self.trail_heading {
                self.aim += wrap(scent - self.aim).clamp(-5.6 * dt, 5.6 * dt);
            }
        }
        let drift = if self.kind == Species::Fly && self.pace > 7.0 {
            0.29 * (self.time_left * 16.0).sin()
        } else {
            0.0
        };
        self.aim + self.veer + drift
    }

    pub fn step(&mut self, dt: f32, width: f32, height: f32, len: f32, mouse: Option<(f32, f32)>) {
        if dt <= 0.0 || width <= 0.0 || height <= 0.0 || len <= 0.0 {
            return;
        }
        self.size = (width, height, len);
        self.x = self.x.clamp(-0.42 * len, width + 0.42 * len);
        self.y = self.y.clamp(-0.42 * len, height + 0.42 * len);
        if let Some((mx, my)) = mouse {
            let (dx, dy) = (self.x - mx, self.y - my);
            let distance = dx.hypot(dy);
            let closing = self.last_mouse.map_or(0.0, |(px, py)| {
                ((self.x - px).hypot(self.y - py) - distance) / dt
            });
            let radius = len * 1.55 + 12.0 + (closing * 0.082).clamp(0.0, len * 1.45);
            if distance < radius && self.alert < 0.54 {
                self.flee(dy.atan2(dx));
            }
        }
        self.last_mouse = mouse;

        // Bound integration after a pause or display change. Short substeps
        // keep the path tangent to the body even during rapid escape turns.
        let dt = dt.min(0.20);
        let steps = (dt * 119.99).ceil() as u32;
        let h = dt / steps as f32;
        for _ in 0..steps {
            self.time_left -= h;
            self.alert = (self.alert - h * 1.62).max(0.0);
            if self.time_left <= 0.0 {
                self.next_bout();
            }
            let error = if self.mode == Mode::Rest {
                0.0
            } else {
                wrap(self.steer(h) - self.angle)
            };
            let max_turn = match self.kind {
                Species::Fly => 19.0,
                Species::Spider => 15.3,
                _ => 11.4,
            } + 14.5 * self.alert;
            let turn = (error * (19.0 + 12.0 * self.alert)).clamp(-max_turn, max_turn) * h;
            self.angle = wrap(self.angle + turn);
            let target = self.pace * len * error.cos().max(0.0);
            let response = if target < self.speed { 39.0 } else { 22.0 };
            self.speed += (target - self.speed) * (1.0 - (-h * response).exp());
            if self.speed < 0.5 {
                self.speed = 0.0;
            }

            let travel = h * self.speed;
            let (dy, dx) = self.angle.sin_cos();
            self.x = (self.x + travel * dx).clamp(-0.42 * len, width + 0.42 * len);
            self.y = (self.y + travel * dy).clamp(-0.42 * len, height + 0.42 * len);
            self.advance_gait(travel, turn, len, h);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_near_display_and_moves_forward() {
        for seed in 0..24 {
            let (w, h, len) = (1920.0, 1080.0, 76.0);
            let mut m = Motion::new(seed, w, h, len);
            assert!(m.x > 0.0 && m.y > 0.0 && m.x < w && m.y < h);
            let mut hidden = 0;
            let mut still = 0;
            let mut rest = 0;
            let mut rail = 0;
            let mut run = 0;
            for _ in 0..60 * 180 {
                let (x, y) = (m.x, m.y);
                m.step(1.0 / 60.0, w, h, len, None);
                let dx = m.x - x;
                let dy = m.y - y;
                assert!(dx * m.angle.cos() + dy * m.angle.sin() >= -0.01);
                assert!(dx.hypot(dy) <= 14.1 * len / 60.0);
                assert!((0.0..TAU).contains(&m.phase));
                assert!(m.gaps().iter().all(|&d| d >= -0.421));
                if m.gaps().iter().any(|&d| d <= 0.0) {
                    hidden += 1
                } else {
                    hidden = 0
                }
                if m.speed == 0.0 {
                    still += 1;
                    rest += 1
                } else {
                    still = 0
                }
                if matches!(m.mode, Mode::Follow(_, _)) {
                    rail += 1
                }
                if m.speed > 4.0 * len {
                    run += 1
                }
                assert!(
                    still < 125 && hidden < 160,
                    "seed {seed}, still {still}, hidden {hidden}"
                );
            }
            assert!(run > 100 && rest > 100 && rail > 100);
        }
    }

    #[test]
    fn follows_same_path_at_30_and_60_fps() {
        let mut a = Motion::new(5, 1280.0, 720.0, 80.0);
        let mut b = Motion::new(5, 1280.0, 720.0, 80.0);
        for t in 0..900 {
            if t % 100 == 0 {
                a.scatter();
                b.scatter();
            }
            a.step(1.0 / 30.0, 1280.0, 720.0, 80.0, None);
            for _ in 0..2 {
                b.step(1.0 / 60.0, 1280.0, 720.0, 80.0, None);
            }
            assert!((a.x - b.x).hypot(a.y - b.y) < 0.01);
        }
    }

    #[test]
    fn escapes_from_cursor_and_scatter() {
        for seed in 0..32 {
            let mut m = Motion::new(seed, 1920.0, 1080.0, 75.0);
            m.x = 960.0;
            m.y = 540.0;
            let cursor = (960.0 + 35.0 * m.angle.cos(), 540.0 + 35.0 * m.angle.sin());
            for _ in 0..24 {
                m.step(1.0 / 60.0, 1920.0, 1080.0, 75.0, Some(cursor));
            }
            assert!((m.x - cursor.0).hypot(m.y - cursor.1) > 175.0);
            m.scatter();
            assert_eq!(m.alert, 1.0);
        }
    }
}
