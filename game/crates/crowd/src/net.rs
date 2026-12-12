//! The network people walk: the paths of a plan, joined where they meet or
//! cross, with the dead ends where people come and go.

use glam::DVec2;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// Points nearer than this are one, m, so a path drawn ending this near
/// another joins it.
const SNAP: f64 = 0.4;

/// A path to walk, as the plan draws it.
#[derive(Debug, Clone)]
pub struct Way {
    pub points: Vec<DVec2>,
    /// Meters across.
    pub width: f64,
    /// How busy it is: 1 for a main mall, less for a side path.
    pub busy: f64,
    /// A crosswalk over a street, by its number: people step onto it only
    /// while it is open.
    pub crossing: Option<u32>,
}

/// A straight piece of a way between two nodes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Link {
    pub a: u32,
    pub b: u32,
    pub len: f64,
    pub width: f64,
    pub busy: f64,
    pub crossing: Option<u32>,
}

pub struct Walkways {
    pub(crate) nodes: Vec<DVec2>,
    pub(crate) links: Vec<Link>,
    /// Each node's links, as the link and the node at its other end.
    pub(crate) next: Vec<Vec<(u32, u32)>>,
    /// The dead ends: doors, gates, and where the paths meet the streets.
    pub(crate) ends: Vec<u32>,
    /// For each end where a path meets a street, the way along the street's
    /// walk there.
    pub(crate) streets: Vec<Option<DVec2>>,
}

impl Walkways {
    pub fn new(ways: &[Way]) -> Self {
        let pieces: Vec<(DVec2, DVec2, f64, f64, Option<u32>)> = ways
            .iter()
            .flat_map(|w| {
                let piece = |p: &[DVec2]| (p[0], p[1], w.width, w.busy, w.crossing);
                w.points.windows(2).map(piece)
            })
            .filter(|p| p.0.distance(p.1) > 1e-6)
            .collect();
        // Where each piece is cut, as shares of its length: where another
        // crosses it or ends on it.
        let mut cuts = vec![vec![0.0, 1.0]; pieces.len()];
        for (i, &(a, b, ..)) in pieces.iter().enumerate() {
            let (alo, ahi) = (a.min(b) - SNAP, a.max(b) + SNAP);
            for (j, &(c, d, ..)) in pieces.iter().enumerate().skip(i + 1) {
                if c.max(d).cmplt(alo).any() || c.min(d).cmpgt(ahi).any() {
                    continue;
                }
                if let Some((t, u)) = crossing(a, b, c, d) {
                    cuts[i].push(t);
                    cuts[j].push(u);
                }
                cuts[i].extend([c, d].into_iter().filter_map(|p| touch(p, a, b)));
                cuts[j].extend([a, b].into_iter().filter_map(|p| touch(p, c, d)));
            }
        }
        let mut net = Walkways {
            nodes: Vec::new(),
            links: Vec::new(),
            next: Vec::new(),
            ends: Vec::new(),
            streets: Vec::new(),
        };
        let mut grid = HashMap::new();
        let mut seen = HashMap::new();
        for (cut, &(a, b, width, busy, crossing)) in cuts.iter_mut().zip(&pieces) {
            cut.sort_by(f64::total_cmp);
            let nodes: Vec<u32> = cut
                .iter()
                .map(|&t| net.node(&mut grid, a.lerp(b, t)))
                .collect();
            for w in nodes.windows(2) {
                let key = (w[0].min(w[1]), w[0].max(w[1]));
                if key.0 == key.1 {
                    continue;
                }
                if let Some(&l) = seen.get(&key) {
                    let link: &mut Link = &mut net.links[l];
                    link.width = link.width.max(width);
                    link.busy = link.busy.max(busy);
                    link.crossing = link.crossing.or(crossing);
                } else {
                    seen.insert(key, net.links.len());
                    let len = net.nodes[key.0 as usize].distance(net.nodes[key.1 as usize]);
                    net.links.push(Link {
                        a: key.0,
                        b: key.1,
                        len,
                        width,
                        busy,
                        crossing,
                    });
                }
            }
        }
        net.next = vec![Vec::new(); net.nodes.len()];
        for (l, link) in net.links.iter().enumerate() {
            net.next[link.a as usize].push((l as u32, link.b));
            net.next[link.b as usize].push((l as u32, link.a));
        }
        net.ends = (0..net.nodes.len() as u32)
            .filter(|&n| net.next[n as usize].len() == 1)
            .collect();
        net.streets = vec![None; net.nodes.len()];
        net
    }

    /// Takes the ends on `edge`, the outline of the grounds, as where the
    /// ways meet the streets, whose walks run along it.
    pub fn with_streets(mut self, edge: &[DVec2]) -> Self {
        for &n in &self.ends {
            let p = self.nodes[n as usize];
            let sides = (0..edge.len()).map(|k| (edge[k], edge[(k + 1) % edge.len()]));
            let mut near = sides.filter(|&(a, b)| touch(p, a, b).is_some());
            self.streets[n as usize] = match near.next() {
                Some((a, b)) => Some((b - a).normalize()),
                // A walk outside the grounds that ends goes on along its
                // street, beyond what is drawn of it.
                None if !inside(edge, p) => {
                    let (_, m) = self.next[n as usize][0];
                    Some((p - self.nodes[m as usize]).normalize_or_zero())
                }
                None => None,
            };
        }
        self
    }

    /// The node at `p`, made if there is none within `SNAP`.
    fn node(&mut self, grid: &mut HashMap<(i64, i64), Vec<u32>>, p: DVec2) -> u32 {
        let key = |v: f64| (v / SNAP).floor() as i64;
        let (kx, kz) = (key(p.x), key(p.y));
        for x in kx - 1..=kx + 1 {
            for z in kz - 1..=kz + 1 {
                let near = grid.get(&(x, z)).into_iter().flatten();
                if let Some(&n) = near
                    .into_iter()
                    .find(|&&n| self.nodes[n as usize].distance(p) < SNAP)
                {
                    return n;
                }
            }
        }
        let n = self.nodes.len() as u32;
        self.nodes.push(p);
        grid.entry((kx, kz)).or_default().push(n);
        n
    }

    /// The link between two nodes next to each other.
    pub(crate) fn link(&self, a: u32, b: u32) -> Option<&Link> {
        let found = self.next[a as usize].iter().find(|&&(_, m)| m == b);
        found.map(|&(l, _)| &self.links[l as usize])
    }

    /// The nodes from `from` to `to` along the shortest walk, favoring busy
    /// ways a little; `None` if no path joins them.
    pub(crate) fn route(&self, from: u32, to: u32) -> Option<Vec<u32>> {
        let mut cost = vec![f64::INFINITY; self.nodes.len()];
        let mut back = vec![u32::MAX; self.nodes.len()];
        let mut heap = BinaryHeap::new();
        cost[from as usize] = 0.0;
        // Costs are never negative, so their bits sort as they do.
        heap.push(Reverse((0f64.to_bits(), from)));
        while let Some(Reverse((c, k))) = heap.pop() {
            let c = f64::from_bits(c);
            if k == to {
                break;
            }
            if c > cost[k as usize] {
                continue;
            }
            for &(l, m) in &self.next[k as usize] {
                let link = &self.links[l as usize];
                let step = c + link.len * (1.3 - 0.3 * link.busy.min(1.0));
                if step < cost[m as usize] {
                    cost[m as usize] = step;
                    back[m as usize] = k;
                    heap.push(Reverse((step.to_bits(), m)));
                }
            }
        }
        if cost[to as usize].is_infinite() {
            return None;
        }
        let mut path = vec![to];
        while let Some(&k) = path.last().filter(|&&k| k != from) {
            path.push(back[k as usize]);
        }
        path.reverse();
        Some(path)
    }

    /// The node nearest `p`.
    pub(crate) fn nearest(&self, p: DVec2) -> Option<u32> {
        (0..self.nodes.len() as u32).min_by(|&a, &b| {
            let d = |n: u32| self.nodes[n as usize].distance_squared(p);
            d(a).total_cmp(&d(b))
        })
    }
}

/// Where the pieces from `a` to `b` and from `c` to `d` cross, as shares
/// of each, if they do between their ends.
fn crossing(a: DVec2, b: DVec2, c: DVec2, d: DVec2) -> Option<(f64, f64)> {
    let (r, s) = (b - a, d - c);
    let across = r.perp_dot(s);
    if across.abs() < 1e-12 {
        return None;
    }
    let t = (c - a).perp_dot(s) / across;
    let u = (c - a).perp_dot(r) / across;
    (t > 0.0 && t < 1.0 && u > 0.0 && u < 1.0).then_some((t, u))
}

/// Whether `p` lies inside the polygon `ring`.
fn inside(ring: &[DVec2], p: DVec2) -> bool {
    let mut odd = false;
    for (k, &a) in ring.iter().enumerate() {
        let b = ring[(k + 1) % ring.len()];
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            odd = !odd;
        }
    }
    odd
}

/// The share of the way from `a` to `b` nearest `p`, if `p` lies on it.
fn touch(p: DVec2, a: DVec2, b: DVec2) -> Option<f64> {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
    (p.distance(a + d * t) < SNAP).then_some(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn way(points: &[(f64, f64)], busy: f64) -> Way {
        Way {
            points: points.iter().map(|&(x, z)| DVec2::new(x, z)).collect(),
            width: 3.0,
            busy,
            crossing: None,
        }
    }

    #[test]
    fn ways_that_cross_or_end_on_another_are_joined() {
        // A cross, and a path ending 0.2 m short of the east arm.
        let net = Walkways::new(&[
            way(&[(-10.0, 0.0), (10.0, 0.0)], 1.0),
            way(&[(0.0, -10.0), (0.0, 10.0)], 1.0),
            way(&[(6.0, 0.2), (6.0, 8.0)], 0.3),
        ])
        .with_streets(
            &[(-10.0, -12.0), (10.0, -12.0), (10.0, 12.0), (-10.0, 12.0)]
                .map(|(x, z)| DVec2::new(x, z)),
        );
        assert_eq!(net.nodes.len(), 7, "{:?}", net.nodes);
        assert_eq!(net.links.len(), 6);
        let middle = net.nearest(DVec2::ZERO).unwrap();
        assert_eq!(net.next[middle as usize].len(), 4);
        assert_eq!(net.ends.len(), 5);
        // The ends of the cross on the outline meet the streets; the other
        // two are doors.
        let street = |x, z| net.streets[net.nearest(DVec2::new(x, z)).unwrap() as usize];
        assert_eq!(street(10.0, 0.0), Some(DVec2::new(0.0, 1.0)));
        assert_eq!(street(-10.0, 0.0), Some(DVec2::new(0.0, -1.0)));
        assert!(street(0.0, 10.0).is_none() && street(6.0, 8.0).is_none());
        // From the end of the short path to the far west end, through both joins.
        let from = net.nearest(DVec2::new(6.0, 8.0)).unwrap();
        let to = net.nearest(DVec2::new(-10.0, 0.0)).unwrap();
        let route = net.route(from, to).unwrap();
        let points: Vec<DVec2> = route.iter().map(|&n| net.nodes[n as usize]).collect();
        assert_eq!(points.len(), 4, "{points:?}");
        assert!(points[1].distance(DVec2::new(6.0, 0.0)) < 0.3);
        assert!(points[2].distance(DVec2::ZERO) < 1e-9);
    }

    #[test]
    fn a_walk_ending_outside_the_grounds_goes_on_along_its_street() {
        let square = [(-5.0, -5.0), (5.0, -5.0), (5.0, 5.0), (-5.0, 5.0)];
        let net = Walkways::new(&[way(&[(0.0, 0.0), (20.0, 0.0)], 1.0)])
            .with_streets(&square.map(|(x, z)| DVec2::new(x, z)));
        let street = |x| net.streets[net.nearest(DVec2::new(x, 0.0)).unwrap() as usize];
        // Inside, a door; outside, on east along the street.
        assert_eq!(street(0.0), None);
        assert_eq!(street(20.0), Some(DVec2::X));
    }

    #[test]
    fn routes_favor_busy_ways_a_little_and_need_a_join() {
        // Two ways round a block, the north one a busy mall 10% longer.
        let net = Walkways::new(&[
            way(&[(0.0, 0.0), (0.0, -11.0), (50.0, -11.0), (50.0, 0.0)], 1.0),
            way(&[(0.0, 0.0), (0.0, 10.0), (50.0, 10.0), (50.0, 0.0)], 0.2),
            way(&[(100.0, 100.0), (110.0, 100.0)], 1.0),
        ]);
        let at = |x, z| net.nearest(DVec2::new(x, z)).unwrap();
        let route = net.route(at(0.0, 0.0), at(50.0, 0.0)).unwrap();
        assert!(route.contains(&at(0.0, -11.0)), "{route:?}");
        assert!(net.route(at(0.0, 0.0), at(100.0, 100.0)).is_none());
    }
}
