//! The whole map at `PITSTOP_PACK`: every place asked for must end with the
//! car on the road, clear of everything and able to drive on, and so must a
//! drive begun with a save from there.

use super::*;
use crate::autodrive::Autodrive;
use crate::ground::TileGround;
use crate::world::{landmarks, posts, source, TileIndex};
use pitstop_map::{
    graph::{ConnId, Lane, LaneKind, Turn},
    ground::TilePlanner,
    tile::tile_of,
};
use pitstop_vehicle::{coupe90, Controls};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex,
};

const DT: f64 = 1.0 / 60.0;
/// Places asked for all over the map, and how far a car drives on from each, m.
const DROPS: usize = 2_000;
const ON: f64 = 30.0;
/// The same from the curb where a break begins, which may be near a street's
/// end, m.
const CURB_ON: f64 = 10.0;
/// And with the throttle held for 4 s from a start the game chose, m.
const FIRST: f64 = 25.0;
/// On freeways and ramps: how long each drive is, s, how far apart they begin
/// on the main lanes, m, and the longest a wheel may leave the road, s.
const DRIVE: f64 = 30.0;
const APART: f64 = 300.0;
const HOP: f64 = 0.3;
/// Cars driven into the walls and rails of each freeway: at how many places,
/// how far one may stand from the middle of the lane beside it, m, the ways
/// into it, degrees, and the speeds, mph.
const PLACES: usize = 50;
const BESIDE: f64 = 7.0;
const INTO: [f64; 3] = [5.0, 15.0, 30.0];
const SPEEDS: [f64; 2] = [30.0, 65.0];

struct Map {
    graph: Arc<RoadGraph>,
    lanes: LaneIndex,
    world: WorldGround,
    dead_ends: Vec<bool>,
    /// The corners of the mapped area, `(x, z)`.
    area: (DVec2, DVec2),
}

/// Calls `work` with 0 to `n` on every core, and gathers what it returns in
/// order.
fn each<T: Send>(n: usize, work: impl Fn(usize) -> Option<T> + Sync) -> Vec<T> {
    let (next, found) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    break;
                }
                if let Some(t) = work(i) {
                    found.lock().unwrap().push((i, t));
                }
            });
        }
    });
    let mut found = found.into_inner().unwrap();
    found.sort_by_key(|(i, _)| *i);
    found.into_iter().map(|(_, t)| t).collect()
}

/// Every tile with everything solid on it, as the game loads them.
fn map() -> Map {
    let pack = std::env::var("PITSTOP_PACK").unwrap();
    let source = source(Some(pack.as_ref())).unwrap();
    let graph = source.graph();
    let index = TileIndex::new(&graph);
    let planner = TilePlanner::new(graph.clone());
    // Those with a road, and the land round them.
    let roads = graph.segments.iter().flat_map(|s| &s.centerline);
    let roads: HashSet<_> = roads.map(|p| tile_of(p.x, p.z)).collect();
    let round = |(x, z)| (x - 1..=x + 1).flat_map(move |x| (z - 1..=z + 1).map(move |z| (x, z)));
    let ids: HashSet<_> = roads.into_iter().flat_map(round).collect();
    let ids: Vec<_> = ids.into_iter().collect();
    let tiles = each(ids.len(), |i| {
        let (x, z) = ids[i];
        let mut tile = source.tile(x, z)?;
        let beside = index.roadside(&graph, &mut tile).solids();
        let posts = posts(&tile, &graph, &index);
        let part = TileGround::build(planner.part(&tile), &graph, &tile, posts, beside);
        Some((DVec2::new(f64::from(x), f64::from(z)) * 512.0, part))
    });
    let mut world = WorldGround::new(graph.clone());
    let mut area = (DVec2::INFINITY, DVec2::NEG_INFINITY);
    for (corner, part) in tiles {
        area = (area.0.min(corner), area.1.max(corner + 512.0));
        world.file(part);
    }
    Map {
        lanes: LaneIndex::new(&graph),
        dead_ends: pitstop_traffic::dead_ends(&graph),
        graph,
        world,
        area,
    }
}

impl Map {
    /// Runs the move `ask` of `player` to its end.
    fn carry(&self, player: &mut Player, ask: impl Fn(&mut Rescue)) -> Rescue {
        let mut rescue = Rescue {
            dead_ends: self.dead_ends.clone(),
            ..default()
        };
        ask(&mut rescue);
        for _ in 0..2_000 {
            if !rescue.busy() {
                break;
            }
            let mut around = Around {
                player,
                world: &self.world,
                lanes: &self.lanes,
                graph: &self.graph,
                cars: &[],
                loaded: &|_| true,
            };
            rescue.tick(DT, &mut around);
        }
        rescue
    }

    /// What is wrong with where the car stands, if anything, looked at
    /// without the finder's own checks.
    fn wrong(&self, player: &Player) -> Option<String> {
        let t = &player.now;
        let paved = |p: DVec3| {
            let c = self.world.ground.contact(p.x, p.z, p.y);
            c.is_some_and(|c| c.surface == Surface::Asphalt)
        };
        if (t.rot * DVec3::Y).y < 0.95 {
            return Some("tipped".into());
        }
        if !t.wheels.iter().all(|w| w.contact && w.load > 0.0) {
            return Some("a wheel in the air".into());
        }
        if !t.wheels.iter().all(|w| paved(w.center)) {
            return Some("a wheel off the road".into());
        }
        if t.speed > 0.1 || t.gear != 0 {
            return Some(format!("rolling at {:.2} m/s in gear {}", t.speed, t.gear));
        }
        // Every wall in 5 cm steps, and every post, against the car's outline.
        let spec = &player.spec;
        let inside = |p: DVec2, slack: f64| {
            let q = t.rot.inverse() * DVec3::new(p.x - t.pos.x, 0.0, p.y - t.pos.z);
            q.x.abs() < spec.half_extents.x + slack
                && (q.z - spec.box_offset).abs() < spec.half_extents.y + slack
        };
        let walls = self.world.walls_near(t.pos.x, t.pos.z, 6.0);
        let through = walls.iter().filter(|w| w.meets(t.pos.y)).any(|w| {
            let n = (w.a.distance(w.b) / 0.05).ceil();
            (0..=n as usize).any(|k| inside(w.a.lerp(w.b, k as f64 / n.max(1.0)), 0.0))
        });
        let posts = self.world.posts_near(t.pos.x, t.pos.z, 6.0);
        let on_post = posts
            .iter()
            .any(|p| p.meets(t.pos.y) && inside(p.at, p.radius));
        (through || on_post).then(|| "through something".into())
    }

    /// How far a car at rest at `pos` gets in 4 s of the throttle held, with
    /// no steering, m.
    fn held(&self, pos: DVec3, yaw: f64) -> f64 {
        let mut car = Player::new(pos, yaw);
        (car.arrived, car.assists.auto_shift) = (true, true);
        let go = Controls {
            throttle: 1.0,
            ..default()
        };
        for _ in 0..240 {
            car.step(DT, go, &self.world, &self.lanes, &self.graph);
        }
        car.now.pos.distance(pos)
    }

    fn fault(&self, player: &mut Player) -> Option<String> {
        self.wrong(player)
            .or_else(|| self.creeps(player))
            .or_else(|| self.stuck(player, ON))
    }

    /// How far the car creeps in 3 s with no key pressed, if at all.
    fn creeps(&self, player: &mut Player) -> Option<String> {
        let from = player.now.pos;
        for _ in 0..180 {
            let held = crate::input::hold(Controls::default(), player.now.speed, false);
            player.step(DT, held, &self.world, &self.lanes, &self.graph);
        }
        let crept = from.distance(player.now.pos);
        let stands = crept < 0.1 && player.now.speed < 0.05;
        (!stands).then(|| format!("crept {crept:.2} m, at {:.2} m/s", player.now.speed))
    }

    /// The street a car at `pos` facing `yaw` is on.
    fn street(&self, pos: DVec3, yaw: f64) -> &str {
        let lane = self.lanes.nearest(pos, yaw).map(|(lane, _)| lane);
        lane.map_or("", |l| {
            let segment = self.graph.lanes[l as usize].segment;
            &self.graph.segments[segment as usize].name
        })
    }

    /// What goes wrong first in a drive of `DRIVE` s down the lanes from
    /// `pos`, and where, if anything does.
    fn rough(&self, pos: DVec3, yaw: f64) -> Option<(DVec3, &'static str)> {
        let mut player = Player::new(pos, yaw);
        player.arrived = true;
        let mut auto = Autodrive::new(true);
        let (mut air, mut still) = ([0.0; 4], 0.0);
        for _ in 0..(DRIVE / DT) as usize {
            let controls = auto.drive(&player, &self.graph, &self.lanes);
            // The same step with nothing solid beside the road.
            let mut free = player.car.clone();
            free.step(DT, &controls, &player.assists, &self.world.ground);
            player.step(DT, controls, &self.world, &self.lanes, &self.graph);
            let t = &player.now;
            for (air, wheel) in air.iter_mut().zip(&t.wheels) {
                *air = if wheel.contact { 0.0 } else { *air + DT };
            }
            still = if t.speed < 0.5 { still + DT } else { 0.0 };
            if player.stray || (t.rot * DVec3::Y).y < 0.8 {
                return Some((t.pos, "thrown"));
            }
            if free.telemetry().pos.distance(t.pos) > 1e-6 {
                return Some((t.pos, "touches a wall or a post"));
            }
            if air.iter().any(|&s| s > HOP) {
                return Some((t.pos, "a wheel in the air"));
            }
            if still > 3.0 {
                // At the end of a road that leads nowhere there is no more.
                let lane = self.lanes.nearest(t.pos, player.yaw());
                // Nor where the road ends and the only way is back.
                let back = |&c: &ConnId| {
                    let way = &self.graph.connections[c as usize];
                    let node = &self.graph.nodes[way.node as usize];
                    way.turn == Turn::UTurn && node.segments.len() == 1
                };
                let over = lane.is_none_or(|(l, _)| {
                    let onward = &self.graph.lanes[l as usize].outgoing;
                    self.dead_ends[l as usize] || onward.iter().all(back)
                });
                return (!over).then_some((t.pos, "stands still"));
            }
        }
        None
    }

    /// What stops the car driving `on` meters down the lane from where it
    /// stands, if anything.
    fn stuck(&self, player: &mut Player, on: f64) -> Option<String> {
        let mut auto = Autodrive::new(true);
        let mut gone = 0.0;
        for _ in 0..1_200 {
            let controls = auto.drive(player, &self.graph, &self.lanes);
            let from = player.now.pos;
            player.step(DT, controls, &self.world, &self.lanes, &self.graph);
            gone += from.distance(player.now.pos);
            if player.stray || (player.now.rot * DVec3::Y).y < 0.8 {
                return Some(format!("thrown after {gone:.1} m"));
            }
            if gone > on {
                return None;
            }
        }
        Some(format!("drove {gone:.1} m on in 20 s"))
    }
}

#[test]
#[ignore]
fn a_car_put_down_anywhere_stands_on_the_road_and_drives_on() {
    let map = map();
    let started = std::time::Instant::now();
    // A fixed scatter over the map, and every landmark.
    let (low, high) = map.area;
    let scatter = (1..=DROPS).map(|i| {
        let f = |by: f64| (i as f64 * by).fract();
        let at = low + (high - low) * DVec2::new(f(0.754_877_666), f(0.569_840_291));
        (format!("{at:.0}"), at)
    });
    let sights = landmarks::sights().map(|(name, at)| (name.to_string(), at));
    // An exit whose bend has the end of a barrier straight ahead.
    let exit = [("an exit".to_string(), DVec2::new(-916.7, -663.6))];
    let asked: Vec<(String, DVec2)> = scatter.chain(sights).chain(exit).collect();
    // Those where the map names a road, and where the car ends on another.
    let (named, others) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let mut bad = each(asked.len(), |i| {
        let (name, at) = &asked[i];
        let mut player = Player::new(DVec3::ZERO, 0.0);
        let rescue = map.carry(&mut player, |r| r.move_to(*at));
        let (end, yaw) = (player.now.pos, player.yaw());
        if let Some((road, _)) = rescue.road_near(&map.graph, *at) {
            named.fetch_add(1, Ordering::Relaxed);
            let other = map.street(end, yaw) != road;
            others.fetch_add(usize::from(other), Ordering::Relaxed);
        }
        let here = Spot { pos: end, yaw };
        let ahead = if name == "an exit" {
            spot::FAR
        } else {
            spot::AHEAD
        };
        let clear = spot::straight_ahead(&map.world, &player.spec, here, ahead)
            && map.held(end, yaw) > FIRST;
        let bends = (!clear).then(|| "not clear straight ahead".into());
        let fault = bends.or_else(|| map.fault(&mut player));
        fault.map(|f| format!("{name}: at {end:.1}: {f}"))
    });
    // A break begun with a save from there, on the road or not, facing any
    // way: one kept where it was left may face the curb, and backs out.
    let blocked = AtomicUsize::new(0);
    bad.extend(each(asked.len(), |i| {
        let (name, at) = &asked[i];
        let y = map.world.ground.contact(at.x, at.y, 1e3)?.height;
        let mut player = Player::new(DVec3::new(at.x, y, at.y), i as f64);
        player.step(DT, Controls::default(), &map.world, &map.lanes, &map.graph);
        let end = player.now.pos;
        let kept = flat(end).distance(*at) < 6.0;
        if flat(end).distance(*at) > 0.5 {
            // A place the game chose.
            let gone = map.held(end, player.yaw());
            if gone < FIRST {
                blocked.fetch_add(1, Ordering::Relaxed);
                return Some(format!(
                    "{name}: a break begins at {end:.1}: {gone:.1} m on, throttle held"
                ));
            }
        }
        let backs = |player: &mut Player| {
            let back = Controls {
                throttle: 0.5,
                gear: Some(-1),
                ..default()
            };
            for _ in 0..240 {
                player.step(DT, back, &map.world, &map.lanes, &map.graph);
            }
            player.now.pos.distance(end) > 2.0
        };
        let fault = (!kept || !backs(&mut player))
            .then(|| map.stuck(&mut player, CURB_ON))
            .flatten();
        fault.map(|f| format!("{name}: a break begins at {end:.1}: {f}"))
    }));

    // Square across every ramp whose barriers stand closer together than the
    // car is long: refused as it stands, and put back on the road from there.
    let lanes = &map.graph.lanes;
    let ramp = |l: &Lane| {
        let class = map.graph.segments[l.segment as usize].class;
        l.kind == LaneKind::Drive && class == RoadClass::Ramp
    };
    let across = each(lanes.len(), |i| {
        let lane = Some(&lanes[i]).filter(|l| ramp(l))?;
        let half = coupe90().half_extents.y;
        let along = (0..(lane.length / 5.0) as usize).map(|k| k as f64 * 5.0);
        let places = along.map(|s| crate::route::at(&lane.path, s));
        let (pos, dir) = places.into_iter().find(|(pos, dir)| {
            let side = flat(DVec3::new(-dir.z, 0.0, dir.x)).normalize();
            let near = map.world.walls_near(pos.x, pos.z, half - 0.1);
            [1.0, -1.0].into_iter().all(|sign| {
                near.iter().filter(|w| w.meets(pos.y)).any(|w| {
                    let nearest = w.a + (w.b - w.a) * to_piece(flat(*pos), w.a, w.b);
                    (nearest - flat(*pos)).dot(side) * sign > 0.5
                })
            })
        })?;
        let yaw = crate::route::yaw_of(dir) + std::f64::consts::FRAC_PI_2;
        let mut player = Player::new(pos, yaw);
        if spot::fits(&map.world, &player.spec, Spot { pos, yaw }, false) {
            return Some(Some(format!("across a ramp at {pos:.1}: fits")));
        }
        map.carry(&mut player, Rescue::back_on_road);
        let end = player.now.pos;
        let fault = map.fault(&mut player);
        Some(fault.map(|f| format!("across a ramp at {pos:.1}: ends at {end:.1}: {f}")))
    });
    let (named, others) = (named.into_inner(), others.into_inner());
    println!("{others} of {named} on another road than the map names");
    if others * 20 > named {
        bad.push("the map often names another road".into());
    }
    println!(
        "{} places, {} starts blocked ahead and {} ramps in {:.0?}",
        asked.len(),
        blocked.load(Ordering::Relaxed),
        across.len(),
        started.elapsed()
    );
    bad.extend(across.into_iter().flatten());
    assert!(bad.is_empty(), "{} bad\n{}", bad.len(), bad.join("\n"));
}

#[test]
#[ignore]
fn freeways_and_ramps_drive_through_without_a_touch_or_a_hop() {
    let map = map();
    let started = std::time::Instant::now();
    // Every ramp from its start, and the main lanes every so often.
    let mut starts = Vec::new();
    let mut since = 0.0;
    for (id, lane) in map.graph.lanes.iter().enumerate() {
        let class = map.graph.segments[lane.segment as usize].class;
        let length = f64::from(lane.length);
        if lane.kind != LaneKind::Drive || map.dead_ends[id] {
            continue;
        }
        if class == RoadClass::Ramp {
            starts.push((id, 0.0));
        } else if class == RoadClass::Motorway {
            starts.extend(
                std::iter::successors(Some(APART - since), |s| Some(s + APART))
                    .take_while(|s| *s < length)
                    .map(|s| (id, s)),
            );
            since = (since + length) % APART;
        }
    }
    let mut faults = each(starts.len(), |i| {
        let (id, along) = starts[i];
        let (pos, dir) = crate::route::at(&map.graph.lanes[id].path, along);
        map.rough(pos, crate::route::yaw_of(dir))
    });
    let bad = faults.len();
    // One line for each spot, those most drives fail at first.
    let mut spots: Vec<(DVec3, &str, usize)> = Vec::new();
    for (at, what) in faults.drain(..) {
        let same = |s: &&mut (DVec3, &str, usize)| s.1 == what && s.0.distance(at) < 25.0;
        match spots.iter_mut().find(same) {
            Some(spot) => spot.2 += 1,
            None => spots.push((at, what, 1)),
        }
    }
    spots.sort_by_key(|s| std::cmp::Reverse(s.2));
    let lines = spots.iter().map(|(at, what, n)| {
        let near = map.lanes.nearest(*at, 0.0).map(|(l, _)| l);
        let near = near.or_else(|| map.lanes.nearest(*at, std::f64::consts::PI).map(|n| n.0));
        let on = near.map_or("no road", |l| {
            &map.graph.segments[map.graph.lanes[l as usize].segment as usize].name
        });
        format!("{n:>3} {what} at {at:.1}, by {on:?}")
    });
    let lines: Vec<String> = lines.collect();
    println!("{} drives in {:.0?}", starts.len(), started.elapsed());
    assert!(
        bad == 0,
        "{bad} go wrong, at {} spots\n{}",
        spots.len(),
        lines.join("\n")
    );
}

/// A place on a wall or rail beside a lane of a freeway: a point of it, the
/// lane's way there, and the way to it from the lane.
struct Beside {
    at: DVec3,
    ahead: DVec3,
    side: DVec3,
}

impl Beside {
    /// Where a car stands that is about to meet it `degrees` off its way, and
    /// the way it goes.
    fn before(&self, half: DVec2, degrees: f64) -> (DVec3, DVec3) {
        const SHORT: f64 = 1.0;
        let (sin, cos) = degrees.to_radians().sin_cos();
        let off = half.x * cos + half.y * sin + SHORT;
        let pos = self.at - self.side * off - self.ahead * (SHORT * cos / sin);
        (pos, self.ahead * cos + self.side * sin)
    }
}

impl Map {
    /// The walls and rails within `BESIDE` of the lane at `pos`, one a side.
    fn beside(&self, pos: DVec3, dir: DVec3) -> Vec<Beside> {
        let ahead = dir.with_y(0.0).normalize();
        let right = DVec3::new(-ahead.z, 0.0, ahead.x);
        let walls = self.world.walls_near(pos.x, pos.z, BESIDE);
        let to = |side: DVec3| {
            let off = walls.iter().filter(|w| w.meets(pos.y)).filter_map(|w| {
                let along = w.b - w.a;
                let across = flat(side).perp_dot(along);
                let off = (w.a - flat(pos)).perp_dot(along) / across;
                let t = (w.a - flat(pos)).perp_dot(flat(side)) / across;
                let level = flat(ahead).dot(along.normalize_or_zero()).abs() > 0.9;
                (level && (0.0..1.0).contains(&t) && (0.0..BESIDE).contains(&off)).then_some(off)
            });
            let off = off.min_by(f64::total_cmp)?;
            let at = pos + side * off;
            Some(Beside { at, ahead, side })
        };
        [right, -right].into_iter().filter_map(to).collect()
    }

    /// Whether a car that meets `wall` at `speed` and `degrees` with no key
    /// pressed keeps half its speed, and whether it can then drive on, backed
    /// off the wall by its driver twice at most.
    fn graze(&self, wall: &Beside, degrees: f64, speed: f64) -> (bool, bool) {
        let spec = coupe90();
        let (pos, way) = wall.before(spec.half_extents, degrees);
        let mut player = Player::new(self.world.settle(pos), crate::route::yaw_of(way));
        (player.arrived, player.assists.auto_shift) = (true, true);
        let step = |player: &mut Player, controls| {
            player.step(DT, controls, &self.world, &self.lanes, &self.graph);
        };
        step(&mut player, Controls::default());
        let cg = player.now.pos + DVec3::Y * spec.cg_height;
        player.car.apply_impulse(way * speed * spec.mass, cg);
        let mut least = speed;
        for _ in 0..120 {
            step(&mut player, Controls::default());
            least = least.min(player.now.speed);
        }
        let brake = Controls {
            brake: 1.0,
            ..default()
        };
        let back = Controls {
            throttle: 0.5,
            gear: Some(-1),
            ..default()
        };
        let mut drives = false;
        for _ in 0..3 {
            for _ in 0..360 {
                step(&mut player, brake);
            }
            drives = self.stuck(&mut player, 10.0).is_none();
            if drives || player.stray {
                break;
            }
            for _ in 0..180 {
                step(&mut player, back);
            }
        }
        (least > speed / 2.0, drives)
    }
}

#[test]
#[ignore]
fn a_car_that_meets_a_freeways_wall_slides_along_it_and_drives_on() {
    let map = map();
    let spec = coupe90();
    // Every wall 10 m apart along the lanes that a car has room to meet.
    let beside = each(map.graph.lanes.len(), |id| {
        let lane = &map.graph.lanes[id];
        let segment = &map.graph.segments[lane.segment as usize];
        let name = match &segment.name[..] {
            n if n.contains("Guadalupe") || n.contains("87") => "87",
            n if n.contains("Junipero Serra") || n.contains("280") => "280",
            // Further north it is another freeway.
            "Sinclair Freeway" if segment.centerline[0].z > -560.0 => "280",
            n if n.contains("Bayshore") || n.contains("101") => "101",
            n if n.contains("Nimitz") || n.contains("880") => "880",
            _ => return None,
        };
        // Where the lane ends with the map there is nowhere to drive on to.
        let onward = lane.kind == LaneKind::Drive && !map.dead_ends[id];
        if !onward || segment.class != RoadClass::Motorway {
            return None;
        }
        let along = (0..(lane.length / 10.0) as usize).map(|k| k as f64 * 10.0);
        let places = along.flat_map(|s| {
            let (pos, dir) = crate::route::at(&lane.path, s);
            map.beside(pos, dir)
        });
        let room = |wall: &Beside| {
            INTO.iter().all(|&degrees| {
                let (pos, way) = wall.before(spec.half_extents, degrees);
                let (pos, yaw) = (map.world.settle(pos), crate::route::yaw_of(way));
                spot::fits(&map.world, &spec, Spot { pos, yaw }, true)
            })
        };
        Some((name, places.filter(room).collect::<Vec<_>>()))
    });
    let mut runs = Vec::new();
    for name in ["87", "280", "101", "880"] {
        let here = beside.iter().filter(|b| b.0 == name).flat_map(|b| &b.1);
        let here: Vec<&Beside> = here.collect();
        println!("{} places along {name}", here.len());
        let some = here.iter().step_by((here.len() / PLACES).max(1));
        for wall in some.take(PLACES) {
            let ways = INTO.iter().flat_map(|&d| SPEEDS.map(|mph| (d, mph)));
            runs.extend(ways.map(|(degrees, mph)| (name, *wall, degrees, mph)));
        }
    }
    let ends = each(runs.len(), |i| {
        let (_, wall, degrees, mph) = runs[i];
        Some(map.graze(wall, degrees, mph * 0.44704))
    });
    let mut bad = Vec::new();
    println!("road, degrees, mph: cars, lost half their speed, cannot drive on");
    for name in ["87", "280", "101", "880"] {
        for (degrees, mph) in INTO.iter().flat_map(|&d| SPEEDS.map(|mph| (d, mph))) {
            let same = |r: &(&str, &Beside, f64, f64)| (r.0, r.2, r.3) == (name, degrees, mph);
            let (mut cars, mut slow, mut stuck) = (0, 0, 0);
            for (run, end) in runs.iter().zip(&ends).filter(|(r, _)| same(r)) {
                cars += 1;
                slow += usize::from(!end.0);
                stuck += usize::from(!end.1);
                if *end != (true, true) {
                    let at = run.1.at;
                    bad.push(format!(
                        "{name} at {at:.1}, {degrees} degrees, {mph} mph: {end:?}"
                    ));
                }
            }
            println!("{name}, {degrees}, {mph}: {cars}, {slow}, {stuck}");
        }
    }
    // A hard hit at 30 degrees may cost that much; more would be a wall that
    // catches cars.
    let few = bad.len() * 50 < runs.len();
    assert!(few, "{} bad\n{}", bad.len(), bad.join("\n"));
    println!("{} bad\n{}", bad.len(), bad.join("\n"));
}

/// How far along the piece from `a` to `b` is nearest `p`, 0 to 1.
fn to_piece(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    let d = b - a;
    ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0)
}

impl Map {
    /// Has a driver try for a minute to get the car away from where it
    /// stands, on or back until it hardly moves for two seconds, then the
    /// other way with the wheel turned otherwise. Returns whether the car
    /// does, is given up or the driver only told of the key, and when; a car
    /// given up is then put back on the road and drives on, or that is wrong.
    fn escape(&self, player: &mut Player) -> (&'static str, f64, Option<String>) {
        let from = player.now.pos;
        let (mut hold, mut braking) = (super::prompt::Hold::default(), None);
        player.assists.auto_shift = true;
        let (mut turns, mut still, mut told) = (0, 0.0, false);
        for t in (0..3_600).map(|k| f64::from(k) * DT) {
            let ahead = player.now.vel.dot(player.now.rot * DVec3::NEG_Z);
            still = if player.now.speed < 0.5 {
                still + DT
            } else {
                0.0
            };
            if still > 2.0 {
                (turns, still) = (turns + 1, 0.0);
            }
            let on = turns % 2 == 0;
            let keys = Controls {
                throttle: f64::from(u8::from(on)),
                brake: f64::from(u8::from(!on)),
                steer: [0.0, 0.0, 1.0, -1.0, -1.0, 1.0][turns % 6],
                ..default()
            };
            let c = crate::input::automatic(keys, &mut braking, player.now.gear, ahead, DT);
            let c = crate::input::hold(c, player.now.speed, false);
            player.step(DT, c, &self.world, &self.lanes, &self.graph);
            let at = player.now.pos;
            let off = super::prompt::off_road(&self.world, at);
            hold.tick(DT, false, at, off, player.controls.throttle > 0.5);
            told |= hold.stuck();
            let pushed = super::prompt::pushes(player);
            let how = if player.stray {
                "thrown"
            } else if hold.gives_up(DT, at, pushed) {
                "given up"
            } else if at.distance(from) > AWAY {
                return ("away", t, None);
            } else {
                continue;
            };
            self.carry(player, Rescue::back_on_road);
            return (how, t, self.fault(player));
        }
        (if told { "told" } else { "nowhere" }, 60.0, None)
    }
}

#[test]
#[ignore]
fn a_car_that_cannot_get_out_beside_a_freeway_is_put_back() {
    let map = map();
    // Off the right of every freeway and ramp at 65 mph, every so often.
    let mut starts = Vec::new();
    for segment in map.graph.segments.iter().filter(|s| !s.bridge) {
        let fast = matches!(segment.class, RoadClass::Motorway | RoadClass::Ramp);
        let Some(&id) = segment.lanes_fwd.last().filter(|_| fast) else {
            continue;
        };
        let lane = &map.graph.lanes[id as usize];
        if lane.kind == LaneKind::Drive && !map.dead_ends[id as usize] {
            let along = (0..(lane.length / 120.0) as usize).map(|k| 60.0 + k as f64 * 120.0);
            starts
                .extend(along.flat_map(|s| [8.0_f64, 25.0, 60.0].map(|degrees| (id, s, degrees))));
        }
    }
    let ends = each(starts.len(), |i| {
        let (id, s, degrees) = starts[i];
        let (pos, dir) = crate::route::at(&map.graph.lanes[id as usize].path, s);
        let ahead = dir.with_y(0.0).normalize();
        let (sin, cos) = degrees.to_radians().sin_cos();
        let way = ahead * cos + DVec3::new(-ahead.z, 0.0, ahead.x) * sin;
        let mut player = Player::new(map.world.settle(pos), crate::route::yaw_of(way));
        player.arrived = true;
        let none = Controls::default();
        player.step(DT, none, &map.world, &map.lanes, &map.graph);
        let cg = player.now.pos + DVec3::Y * player.spec.cg_height;
        let push = way * 29.0 * player.spec.mass;
        player.car.apply_impulse(push, cg);
        for _ in 0..360 {
            player.step(DT, none, &map.world, &map.lanes, &map.graph);
        }
        let end = player.now.pos;
        let (how, t, fault) = map.escape(&mut player);
        Some((end, how, t, fault))
    });
    for kind in ["away", "thrown", "given up", "told", "nowhere"] {
        let of_it = ends.iter().filter(|e| e.1 == kind);
        let last = of_it.clone().map(|e| e.2).fold(0.0, f64::max);
        println!(
            "{} of {}: {kind}, the last after {last:.0} s",
            of_it.count(),
            ends.len()
        );
    }
    let bad = ends.iter().filter(|e| e.1 == "nowhere" || e.3.is_some());
    let bad: Vec<String> = bad
        .map(|e| format!("at {:.0}: {} {:?}", e.0, e.1, e.3))
        .collect();
    assert!(bad.is_empty(), "{} left\n{}", bad.len(), bad.join("\n"));
}
