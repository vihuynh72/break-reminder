//! Which OpenStreetMap ways are roads for cars, and what their tags say.

use glam::DVec2;
use pitstop_map::graph::RoadClass;
use std::collections::HashMap;

use super::bridges::intersect;
use super::connections::BACK;
use crate::sources::{Osm, OsmWay, Tags};

const MPH: f64 = 0.44704;

pub struct Way<'a> {
    pub osm: &'a OsmWay,
    pub class: RoadClass,
    pub oneway: bool,
    /// Drawn against the direction of travel (`oneway=-1`), so `nodes` runs
    /// backwards from the tags' point of view.
    pub reversed: bool,
    /// In the direction of travel for one-way roads.
    pub nodes: Vec<i64>,
    /// 0 for a road on the ground, and for bridges one more for each bridge
    /// below. A road over a tunnel is a bridge.
    pub level: i32,
}

impl Way<'_> {
    pub fn tags(&self) -> &Tags {
        &self.osm.tags
    }

    pub fn tag(&self, key: &str) -> Option<&str> {
        self.osm.tags.get(key).map(String::as_str)
    }

    /// The parts of a tag that lists more than one.
    pub fn list(&self, key: &str) -> Vec<String> {
        let parts = self.tag(key).into_iter().flat_map(|v| v.split(';'));
        let named = parts.map(str::trim).filter(|p| !p.is_empty());
        named.map(String::from).collect()
    }

    /// Where its signs lead: cities, or the streets where it names no city.
    pub fn places(&self) -> Vec<String> {
        let places = self.list("destination");
        if places.is_empty() {
            return self.list("destination:street");
        }
        places
    }

    /// The number of the exit it starts at, from its own tag or from the
    /// place it leaves the freeway.
    pub fn exit(&self, osm: &Osm) -> String {
        let start = || {
            let node = osm.nodes.get(self.nodes.first()?)?;
            let gore = node.tags.get("highway")? == "motorway_junction";
            node.tags.get("ref").filter(|_| gore).map(String::as_str)
        };
        let ramp = self.class == RoadClass::Ramp;
        let number = self.tag("junction:ref").or_else(start).filter(|_| ramp);
        number.unwrap_or_default().into()
    }
}

pub fn class(highway: &str) -> Option<RoadClass> {
    Some(match highway {
        "motorway" => RoadClass::Motorway,
        "motorway_link" | "trunk_link" | "primary_link" | "secondary_link" | "tertiary_link" => {
            RoadClass::Ramp
        }
        "trunk" | "primary" | "secondary" => RoadClass::Arterial,
        "tertiary" => RoadClass::Collector,
        "unclassified" | "residential" | "living_street" => RoadClass::Residential,
        _ => return None,
    })
}

/// Whether each of `ways` is a slip road off a street that only leads back the
/// way it came, as one into a driveway does without the driveway. The loop of a
/// freeway's ramp does too, but goes somewhere.
fn back(ways: &[Way], osm: &Osm) -> Vec<bool> {
    // The ways on from each point.
    let mut on: HashMap<i64, Vec<DVec2>> = HashMap::new();
    let along = |a: &i64, b: &i64| Some(osm.nodes.get(b)?.pos - osm.nodes.get(a)?.pos);
    for w in ways {
        for n in w.nodes.windows(2) {
            let Some(d) = along(&n[0], &n[1]) else {
                continue;
            };
            on.entry(n[0]).or_default().push(d);
            if !w.oneway {
                on.entry(n[1]).or_default().push(-d);
            }
        }
    }
    let back = |w: &Way| {
        let slip = w.class == RoadClass::Ramp && w.tag("highway") != Some("motorway_link");
        let [a, .., b] = &w.nodes[..] else {
            return false;
        };
        let (Some(d), Some(on)) = (along(a, b), on.get(b)) else {
            return false;
        };
        slip && w.oneway && on.iter().all(|o| d.angle_to(*o).abs() > BACK)
    };
    ways.iter().map(back).collect()
}

/// The ways cars may drive on; service roads, paths, closed roads and slip
/// roads that lead nowhere are left out.
pub fn select(osm: &Osm) -> Vec<Way<'_>> {
    let mut ways: Vec<Way> = (osm.ways)
        .iter()
        .filter_map(|w| {
            let highway = w.tags.get("highway")?;
            let class = class(highway)?;
            let no = |key: &str| w.tags.get(key).is_some_and(|v| v == "no");
            if no("access") && !w.tags.contains_key("motor_vehicle") || no("motor_vehicle") {
                return None;
            }
            let oneway = w.tags.get("oneway").map(String::as_str);
            let implied = highway == "motorway"
                || highway == "motorway_link"
                || w.tags
                    .get("junction")
                    .is_some_and(|j| j == "roundabout" || j == "circular");
            let reversed = oneway == Some("-1");
            let oneway = match oneway {
                Some("yes" | "true" | "1" | "-1") => true,
                Some("no" | "false" | "0") => false,
                _ => implied,
            };
            let mut nodes = w.nodes.clone();
            if reversed {
                nodes.reverse();
            }
            Some(Way {
                osm: w,
                class,
                oneway,
                reversed,
                nodes,
                level: level(&w.tags),
            })
        })
        .collect();
    let mut back = back(&ways, osm).into_iter();
    ways.retain(|_| back.next() == Some(false));
    let line = |w: &Way| -> Vec<DVec2> {
        let at = w.nodes.iter().filter_map(|n| osm.nodes.get(n));
        at.map(|n| n.pos).collect()
    };
    let tunnel = |w: &Way| w.tag("tunnel").is_some_and(|t| t != "no");
    let below: Vec<Vec<DVec2>> = ways.iter().filter(|w| tunnel(w)).map(line).collect();
    for w in ways.iter_mut().filter(|w| w.level == 0 && !tunnel(w)) {
        let own = line(w);
        let over = |t: &Vec<DVec2>| {
            (own.windows(2))
                .any(|p| (t.windows(2)).any(|q| intersect(p[0], p[1], q[0], q[1]).is_some()))
        };
        w.level = i32::from(below.iter().any(over));
    }
    ways
}

/// `maxspeed` in m/s: "25 mph", or a bare number in km/h.
pub fn maxspeed(tags: &Tags) -> Option<f32> {
    let v = tags.get("maxspeed")?;
    let (n, unit) = match v.strip_suffix("mph") {
        Some(n) => (n.trim(), MPH),
        None => (v.trim(), 1.0 / 3.6),
    };
    n.parse::<f64>().ok().map(|n| (n * unit) as f32)
}

/// Speed limit when neither the tags nor the city say.
pub fn default_speed(class: RoadClass) -> f32 {
    let mph = match class {
        RoadClass::Motorway => 65.0,
        RoadClass::Ramp => 35.0,
        RoadClass::Arterial => 35.0,
        RoadClass::Collector => 30.0,
        RoadClass::Residential | RoadClass::Service => 25.0,
    };
    (mph * MPH) as f32
}

pub fn name(tags: &Tags) -> String {
    tags.get("name")
        .or_else(|| tags.get("ref"))
        .cloned()
        .unwrap_or_default()
}

fn level(tags: &Tags) -> i32 {
    let layer = tags.get("layer").and_then(|l| l.parse().ok()).unwrap_or(1);
    if tags.get("bridge").is_some_and(|b| b != "no") {
        i32::max(layer, 1)
    } else {
        0
    }
}

/// Higher for bigger roads.
pub fn rank(class: RoadClass) -> u8 {
    match class {
        RoadClass::Motorway => 5,
        RoadClass::Arterial => 4,
        RoadClass::Ramp => 3,
        RoadClass::Collector => 2,
        RoadClass::Residential => 1,
        RoadClass::Service => 0,
    }
}

/// The tags that must agree for two ways to join into one segment: those
/// that set its lanes, speed and grading. Turn marks count only at the ends,
/// which keep their own ways, and a new name alone makes no junction.
pub fn same_road(a: &Tags, b: &Tags) -> bool {
    const KEYS: [&str; 9] = [
        "highway",
        "oneway",
        "lanes",
        "lanes:forward",
        "lanes:backward",
        "lanes:both_ways",
        "maxspeed",
        "bridge",
        "layer",
    ];
    KEYS.iter().all(|k| a.get(*k) == b.get(*k))
}
