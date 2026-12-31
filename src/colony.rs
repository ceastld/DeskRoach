//! Community behavior. Live animals, eggs and remains are distinct layers.
//! Each meal is claimed by one adult and progresses only while in contact.
use super::{Cycle, Remains, Scene, Species, PI, V};

impl Scene {
    pub fn selection(&self) -> Option<Species> {
        self.species
    }
    pub fn species_name(&self) -> &'static str {
        self.species.map_or("混养", Species::label)
    }
    pub fn can_add(&self) -> bool {
        // Filling the very last slot would discard a meeting or a live nest.
        let reserved = usize::from(self.manual || !matches!(self.cycle, Cycle::Waiting(_)));
        self.animals.len() == self.count
            && self.bounds.0 > 0.0
            && self.count + reserved < self.limit.min(24)
    }
    pub fn add_one(&mut self, kind: Species) {
        if !self.can_add() {
            return;
        }
        if self.count == 0 {
            self.species = Some(kind);
        } else if self.species != Some(kind) {
            self.species = None;
        }
        self.add(self.current_scale, kind);
        self.count = self.animals.len();
    }
    pub fn select(&mut self, species: Option<Species>) {
        let saved = self.start_count;
        let new_count = if species.is_none() {
            8.min(self.limit)
        } else {
            self.start_count
        };
        self.species = species;
        self.set_count(new_count);
        self.start_count = saved;
    }
    pub(super) fn kind_at(&self, i: usize) -> Species {
        self.species.unwrap_or_else(|| {
            use Species::*;
            [Roach, Roach, Spider, Ant, Fly, Ant, Spider, Fly][i % 8]
        })
    }
    pub fn population_of(&self, kind: Species) -> usize {
        if self.animals.is_empty() {
            return (0..self.count).filter(|&i| self.kind_at(i) == kind).count();
        }
        self.animals
            .iter()
            .filter(|a| a.pose.species == kind)
            .count()
    }
    pub(super) fn has_partners(&self) -> bool {
        if self.animals.is_empty() {
            return self.count >= 2;
        }
        let mut seen = [false; 4];
        for a in &self.animals {
            if a.pose.maturity < 1.0 || self.silk.reserved_fly(a.id) {
                continue;
            }
            let k = a.pose.species as usize;
            if seen[k] {
                return true;
            }
            seen[k] = true;
        }
        false
    }
    pub fn remains_count(&self) -> usize {
        self.remains.len()
    }
    pub fn clear_remains(&mut self) {
        self.remains.clear();
        for a in &mut self.animals {
            a.feeding = None;
        }
    }
    pub fn can_expire(&self) -> bool {
        self.animals
            .iter()
            .any(|a| a.pose.species == Species::Roach && a.pose.maturity >= 1.0)
    }
    pub fn expire_one(&mut self) {
        self.kill_pending = self.can_expire();
    }
    pub(super) fn age_colony(&mut self, dt: f32, scale: f32) {
        for body in &mut self.remains {
            body.age += dt;
            body.length = body.base_len * scale;
            body.center = self
                .desktop
                .safe_point(body.center, body.length * 0.65, self.bounds);
        }
        self.remains
            .retain(|body| body.age < 16.0 && body.consumed < 1.0);
        let manual = std::mem::take(&mut self.kill_pending);
        let mut next = None;
        let mut shortest = f32::INFINITY;
        for (index, a) in self.animals.iter_mut().enumerate() {
            if a.pose.species != Species::Roach || a.pose.maturity < 1.0 {
                continue;
            }
            if self.aging {
                a.life_left -= dt;
            }
            if (manual || (self.aging && a.life_left <= 0.0)) && a.life_left < shortest {
                next = Some(index);
                shortest = a.life_left;
            }
        }
        if let Some(index) = next {
            // Meeting IDs index the live list. Defer natural deaths for the
            // short ritual and cancel it if the user asks to see a death now.
            if matches!(self.cycle, Cycle::Meeting(_)) {
                if !manual {
                    return;
                }
                self.cycle = Cycle::Waiting(3.0);
            }
            let a = self.animals.remove(index);
            self.count = self.animals.len();
            let center = self
                .desktop
                .safe_point(a.pose.center, a.pose.length * 0.65, self.bounds);
            self.remains.push(Remains {
                center,
                heading: a.pose.heading,
                base_len: a.base_len,
                length: a.pose.length,
                age: 0.0,
                consumed: 0.0,
                eater: None,
            });
            if let Cycle::Waiting(delay) = &mut self.cycle {
                *delay = delay.max(6.5);
            }
        }
    }
    pub(super) fn assign_food(&mut self, dt: f32, mouse: Option<(f32, f32)>) {
        for a in &mut self.animals {
            a.feeding = None;
        }
        for body in &mut self.remains {
            if !self.scavenging || self.scatter_pending || body.age < 1.25 || body.age > 14.5 {
                body.eater = None;
                continue;
            }
            let mut choice = None;
            let mut score = f32::INFINITY;
            for (i, a) in self.animals.iter().enumerate() {
                if a.pose.species != Species::Roach
                    || a.pose.maturity < 1.0
                    || a.feeding.is_some()
                    || self.cycle.is_partner(i)
                    || a.motion.alert > 0.01
                {
                    continue;
                }
                let pos = a.pose.center;
                if let Some((x, y)) = mouse {
                    if (pos.0 - x).hypot(pos.1 - y) < a.pose.length * 1.7 + 12.0 {
                        continue;
                    }
                }
                let delta = pos - body.center;
                let dist = delta.dot(delta).sqrt();
                let claimed = body.eater == Some(a.id);
                if !claimed && dist > body.length * 14.0 {
                    continue;
                }
                let rank = if claimed { -1.0 } else { dist };
                if rank >= score {
                    continue;
                }
                let direction = if dist > 0.001 {
                    delta * (1.0 / dist)
                } else {
                    V(1.0, 0.0)
                };
                let along = direction.dot(V::angle(body.heading));
                let radius = (0.031 + 0.205 * along * along).sqrt()
                    * body.length
                    * (1.0 - 0.62 * body.consumed);
                let approach = radius + a.pose.length * 0.455;
                let contact = body.center + direction * approach;
                let target = self.desktop.safe_point(contact, 0.1, self.bounds);
                let Some(via) = self.desktop.route(pos, target, a.pose.length) else {
                    continue;
                };
                let heading = direction.1.atan2(direction.0) + PI;
                let facing = (a.pose.heading - heading).cos() > 0.75;
                choice = Some((
                    i,
                    via,
                    heading,
                    facing && dist <= approach + body.length * 0.095,
                ));
                score = rank;
            }
            if let Some((i, via, angle, eating)) = choice {
                let a = &mut self.animals[i];
                body.eater = Some(a.id);
                a.feeding = Some((via, angle));
                if eating {
                    body.consumed = (body.consumed + dt / 4.2).min(1.0);
                    a.life_left = (a.life_left + 2.0 * dt).min(210.0);
                }
            } else {
                body.eater = None;
            }
        }
    }

    // Short-lived scent marks, only in memory. A follower chooses a fresh
    // point in front of it, with no file access or pointer manipulation.
    pub(super) fn ant_paths(&mut self, dt: f32) {
        for (_, age, _) in &mut self.trail {
            *age += dt;
        }
        self.trail.retain(|&(_, age, _)| age < 2.8);
        for a in &mut self.animals {
            if a.pose.species != Species::Ant {
                continue;
            }
            let forward = V::angle(a.pose.heading);
            let mut best = 0.0;
            a.motion.trail_heading = None;
            for &(point, age, owner) in &self.trail {
                if owner == a.id || age < 0.10 {
                    continue;
                }
                let v = point - a.pose.center;
                let d2 = v.dot(v) / a.pose.length.powi(2);
                if !(0.5..12.0).contains(&d2) {
                    continue;
                }
                let score = forward.dot(v.unit()) - 0.15 * age - 0.07 * (d2 - 3.0).abs();
                if score > best {
                    best = score;
                    a.motion.trail_heading = Some(v.1.atan2(v.0));
                }
            }
            a.trail_wait -= dt;
            if a.trail_wait <= 0.0 && a.motion.speed > 0.5 * a.pose.length {
                self.trail.push((a.pose.center, 0.0, a.id));
                a.trail_wait = 0.145;
            }
        }
    }
}
