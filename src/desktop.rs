//! Coordinates are relative to the upper-left corner of the virtual desktop.
//! Empty space in an L-shaped arrangement is not a walkable surface.
use crate::art::V;

pub(crate) type Rect = (f32, f32, f32, f32);

#[derive(Default)]
pub(crate) struct Desktop {
    screens: Vec<Rect>,
    // Next display on a shortest route for each ordered pair of displays.
    next: Vec<Vec<Option<usize>>>,
}

fn inside(r: Rect, p: V, margin: f32) -> V {
    let (l, t, right, b) = r;
    let d = margin.min((right - l).min(b - t) * 0.4);
    V(p.0.clamp(l + d, right - d), p.1.clamp(t + d, b - d))
}

fn doorway(a: Rect, b: Rect, from: V, len: f32) -> Option<V> {
    let (x0, y0, x1, y1) = (a.0.max(b.0), a.1.max(b.1), a.2.min(b.2), a.3.min(b.3));
    let offset = (0.23 * len).max(2.0);
    if x0 == x1 && y1 > y0 {
        let m = (len * 0.64).min((y1 - y0) * 0.45);
        let x = if b.0 == x1 { x1 + offset } else { x1 - offset };
        return Some(V(x, from.1.clamp(y0 + m, y1 - m)));
    }
    if y0 == y1 && x1 > x0 {
        let m = (len * 0.64).min((x1 - x0) * 0.45);
        let y = if b.1 == y1 { y1 + offset } else { y1 - offset };
        return Some(V(from.0.clamp(x0 + m, x1 - m), y));
    }
    None
}

impl Desktop {
    pub fn new(screens: &[Rect]) -> Self {
        let screens: Vec<_> = screens
            .iter()
            .copied()
            .filter(|&(l, t, r, b)| l < r && t < b)
            .collect();
        let n = screens.len();
        let mut next = vec![vec![None; n]; n];
        for (start, row) in next.iter_mut().enumerate() {
            row[start] = Some(start);
            let mut queue = std::collections::VecDeque::from([start]);
            while let Some(i) = queue.pop_front() {
                for (j, &b) in screens.iter().enumerate() {
                    if row[j].is_none() && doorway(screens[i], b, V(0.0, 0.0), 1.0).is_some() {
                        row[j] = if i == start { Some(j) } else { row[i] };
                        queue.push_back(j);
                    }
                }
            }
        }
        Self { screens, next }
    }
    pub fn multiple(&self) -> bool {
        self.screens.len() > 1
    }
    pub fn spawn_rect(&self, id: usize, bounds: V) -> Rect {
        if self.screens.is_empty() {
            (0.0, 0.0, bounds.0, bounds.1)
        } else {
            self.screens[id % self.screens.len()]
        }
    }
    fn nearest(&self, p: V) -> usize {
        let mut best = 0;
        let mut score = f32::INFINITY;
        for (i, &r) in self.screens.iter().enumerate() {
            let delta = inside(r, p, 0.0) - p;
            let d = delta.dot(delta);
            if d < score {
                best = i;
                score = d;
            }
            if d == 0.0 && p.0 < r.2 && p.1 < r.3 {
                return i;
            }
        }
        best
    }
    pub fn safe_point(&self, p: V, margin: f32, bounds: V) -> V {
        inside(self.spawn_rect(self.nearest(p), bounds), p, margin)
    }

    // Slow animals may travel less than half a pixel per frame. Apply the
    // visibility margin only at outer walls, never at a shared display seam.
    pub fn walkable(&self, p: V) -> V {
        if !self.multiple() {
            return p;
        }
        let screen = self.screens[self.nearest(p)];
        let inset = inside(screen, p, 0.5);
        if inset.0 == p.0 && inset.1 == p.1 {
            return p;
        }
        let clipped = inside(screen, p, 0.0);
        inside(self.walls(clipped).unwrap_or(screen), clipped, 0.5)
    }

    // Horizontal and vertical ray extents through contiguous physical screens.
    // Where the two edges overlap there is no wall for the steering code.
    pub fn walls(&self, p: V) -> Option<Rect> {
        if !self.multiple() {
            return None;
        }
        let r = self.screens[self.nearest(p)];
        let (mut l, mut t, mut right, mut b) = r;
        for _ in 1..self.screens.len() {
            let old = (l, t, right, b);
            for &(x, y, x1, y1) in &self.screens {
                if p.1 >= y && p.1 < y1 && x <= right && x1 >= l {
                    l = l.min(x);
                    right = right.max(x1);
                }
                if p.0 >= x && p.0 < x1 && y <= b && y1 >= t {
                    t = t.min(y);
                    b = b.max(y1);
                }
            }
            if old == (l, t, right, b) {
                break;
            }
        }
        Some((l, t, right, b))
    }
    pub fn route(&self, p: V, goal: V, len: f32) -> Option<V> {
        if !self.multiple() {
            return Some(goal);
        }
        let (i, j) = (self.nearest(p), self.nearest(goal));
        if i == j {
            return Some(goal);
        }
        let k = self.next[i][j]?;
        doorway(self.screens[i], self.screens[k], p, len)
    }
    pub fn first_crossing(&self, p: V, len: f32) -> Option<(V, f32)> {
        if !self.multiple() {
            return None;
        }
        let a = self.screens[self.nearest(p)];
        self.screens.iter().find_map(|&b| {
            let door = doorway(a, b, p, len)?;
            let outward = if b.0 == a.2 {
                V(1.0, 0.0)
            } else if b.2 == a.0 {
                V(-1.0, 0.0)
            } else if b.1 == a.3 {
                V(0.0, 1.0)
            } else {
                V(0.0, -1.0)
            };
            let start = inside(a, door - outward * (2.05 * len), 0.8 * len);
            Some((start, outward.1.atan2(outward.0)))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_shared_edges_are_open() {
        let d = Desktop::new(&[(0., 0., 2560., 1440.), (2560., 0., 4480., 1200.)]);
        assert_eq!(d.walls(V(2500., 600.)).unwrap().2, 4480.);
        assert_eq!(d.walls(V(2500., 1280.)).unwrap().2, 2560.);
        assert_eq!(d.walls(V(2620., 600.)).unwrap().3, 1200.);
        let via = d.route(V(2090., 1320.), V(2700., 800.), 70.).unwrap();
        assert!(via.0 > 2560. && via.1 < 1200.);
        let q = d.safe_point(V(3000., 1300.), 65., V(4480., 1440.));
        assert!(q.1 <= 1135.);
        assert_eq!(d.walkable(V(2559.875, 600.)).0, 2559.875);
        assert_eq!(d.walkable(V(2560.125, 600.)).0, 2560.125);
        assert_eq!(d.walkable(V(2560.125, 1280.)).0, 2559.5);
        assert_eq!(d.walkable(V(2880., 1300.)).1, 1199.5);
    }
    #[test]
    fn route_through_vertical_and_horizontal_seams() {
        let d = Desktop::new(&[
            (0., 0., 900., 700.),
            (0., 700., 900., 1400.),
            (900., 900., 1900., 1600.),
        ]);
        let target = V(1250., 1500.);
        assert_eq!(d.walkable(V(100., 699.875)).1, 699.875);
        assert_eq!(d.walkable(V(100., 700.125)).1, 700.125);
        let step = d.route(V(100., 450.), target, 50.).unwrap();
        assert!(step.1 > 700.);
        let step = d.route(step, target, 50.).unwrap();
        assert!(step.0 > 900. && step.1 > 900.);
        let arrived = d.route(step, target, 50.).unwrap();
        assert_eq!(arrived.0, 1250.);
        let disconnected = Desktop::new(&[(0., 0., 100., 100.), (100., 100., 200., 200.)]);
        assert!(disconnected
            .route(V(22., 45.), V(155., 172.), 10.)
            .is_none());
    }
}
