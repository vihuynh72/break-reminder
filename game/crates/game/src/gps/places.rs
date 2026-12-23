//! Places to drive to: streets, intersections, named buildings and grounds,
//! and neighborhoods, found by what a driver types. Matching forgives case,
//! accents and punctuation, word order, unfinished words, a wrong letter or
//! two, "St" for "Street", "N" for "North" and "first" for "1st".

use crate::street_names::abbreviate;
use bevy::math::DVec2;
use pitstop_core::geo::to_local;
use pitstop_map::{
    graph::{Node, NodeId, RoadClass, RoadGraph, SegId},
    tile::{AreaKind, BuildingKind, Neighborhood, Tile},
};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Street,
    Intersection,
    Building,
    Park,
    Plaza,
    Water,
    Parking,
    Neighborhood,
    /// One of the buildings modeled by hand.
    Landmark,
    Town,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Street => "Street",
            Kind::Intersection => "Intersection",
            Kind::Building => "Building",
            Kind::Park => "Park",
            Kind::Plaza => "Plaza",
            Kind::Water => "Water",
            Kind::Parking => "Parking",
            Kind::Neighborhood => "Neighborhood",
            Kind::Landmark => "Landmark",
            Kind::Town => "Town",
        }
    }
}

/// Where a route to a place ends.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    /// Anywhere on these segments.
    Street(Vec<SegId>),
    /// At this node.
    Node(NodeId),
    /// As near this ground point `(x, z)` as the roads go.
    Point(DVec2),
}

#[derive(Clone, Debug)]
pub struct Place {
    pub name: String,
    pub kind: Kind,
    pub target: Target,
    /// Ground points `(x, z)` the place covers, to tell how far away it is.
    pub points: Vec<DVec2>,
    /// How well known it is, 0 to 1.
    pub fame: f32,
    words: Vec<String>,
}

impl Place {
    /// The point of the place nearest `from`, and meters to it.
    pub fn nearest(&self, from: DVec2) -> (DVec2, f64) {
        self.points
            .iter()
            .map(|&p| (p, p.distance(from)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or((from, f64::INFINITY))
    }

    /// How much its name says it is worth a drive: above nothing for
    /// sights, below for the likes of garages and dining halls.
    pub fn appeal(&self) -> f32 {
        appeal(&self.words)
    }
}

/// An intersection of two streets. Each side lists the street places that
/// share a name but for the direction, as "N 1st St" and "S 1st St" do.
struct Crossing {
    place: usize,
    sides: [Vec<usize>; 2],
}

#[derive(Default)]
pub struct Places {
    pub list: Vec<Place>,
    crossings: Vec<Crossing>,
    /// Every word the names are made of, and the words of each place by where
    /// they are there: a few make up most of a region's names.
    vocabulary: Vec<String>,
    spelled: Vec<Vec<u32>>,
}

/// The towns of the South Bay and round it, and where the main streets of each
/// meet: latitude and longitude.
pub const TOWNS: [(&str, f64, f64); 15] = [
    ("San José", 37.3361, -121.8906),
    ("Santa Clara", 37.3493, -121.9429),
    ("Sunnyvale", 37.3760, -122.0304),
    ("Mountain View", 37.3883, -122.0823),
    ("Palo Alto", 37.4419, -122.1430),
    ("Los Altos", 37.3852, -122.1141),
    ("Cupertino", 37.3229, -122.0323),
    ("Campbell", 37.2871, -121.9436),
    ("Saratoga", 37.2638, -122.0230),
    ("Los Gatos", 37.2225, -121.9839),
    ("Milpitas", 37.4283, -121.9065),
    ("Fremont", 37.5485, -121.9886),
    ("Newark", 37.5297, -122.0402),
    ("Menlo Park", 37.4530, -122.1817),
    ("Morgan Hill", 37.1305, -121.6544),
];
/// A town with no road this near its middle is not on the map, m.
const IN_TOWN: f64 = 250.0;

/// Pieces of a named area or building closer than this are one place, m.
const SAME_PLACE: f64 = 400.0;

impl Places {
    /// The places of a road graph, its neighborhoods, the named things in
    /// its tiles, and `landmarks`, each a name and a ground point.
    pub fn build(
        graph: &RoadGraph,
        neighborhoods: &[Neighborhood],
        tiles: impl IntoIterator<Item = Tile>,
        landmarks: &[(&str, DVec2)],
    ) -> Self {
        let mut list: Vec<Place> = Vec::new();
        let mut streets: HashMap<String, usize> = HashMap::new();
        let mut street_of = vec![None; graph.segments.len()];
        for (id, segment) in graph.segments.iter().enumerate() {
            let name = abbreviate(&segment.name);
            if name.is_empty() {
                continue;
            }
            let k = *streets.entry(name.clone()).or_insert_with(|| {
                list.push(Place {
                    words: words(&name),
                    name,
                    kind: Kind::Street,
                    target: Target::Street(Vec::new()),
                    points: Vec::new(),
                    fame: 0.0,
                });
                list.len() - 1
            });
            let place = &mut list[k];
            if let Target::Street(segments) = &mut place.target {
                segments.push(id as SegId);
            }
            place
                .points
                .extend(segment.centerline.iter().map(|p| DVec2::new(p.x, p.z)));
            place.fame = place.fame.max(street_fame(segment.class));
            street_of[id] = (!freeway(segment.class)).then_some(k);
        }

        let mut crossings = Vec::new();
        let mut pairs: HashMap<(String, String), Vec<DVec2>> = HashMap::new();
        for (node_id, node) in graph.nodes.iter().enumerate() {
            let mut sides: Vec<(String, Vec<usize>)> = Vec::new();
            for &s in &node.segments {
                let Some(k) = street_of[s as usize] else {
                    continue;
                };
                let base = undirected(&list[k].name);
                match sides.iter_mut().find(|(b, _)| *b == base) {
                    Some((_, ks)) if !ks.contains(&k) => ks.push(k),
                    Some(_) => {}
                    None => sides.push((base, vec![k])),
                }
            }
            let at = DVec2::new(node.pos.x, node.pos.z);
            for i in 0..sides.len() {
                for j in i + 1..sides.len() {
                    let fame = |ks: &[usize]| ks.iter().map(|&k| list[k].fame).fold(0.0, f32::max);
                    // The busier street first, then by name.
                    let (mut a, mut b) = (&sides[i], &sides[j]);
                    let (fa, fb) = (fame(&a.1), fame(&b.1));
                    if fb > fa || (fb == fa && b.0 < a.0) {
                        (a, b) = (b, a);
                    }
                    // Divided roads meet in several nodes: one place for all.
                    let seen = pairs.entry((a.0.clone(), b.0.clone())).or_default();
                    if seen.iter().any(|p| p.distance(at) < SAME_PLACE) {
                        continue;
                    }
                    seen.push(at);
                    let side = |(base, ks): &(String, Vec<usize>)| match ks[..] {
                        [k] => list[k].name.clone(),
                        _ => base.clone(),
                    };
                    let name = format!("{} & {}", side(a), side(b));
                    crossings.push(Crossing {
                        place: list.len(),
                        sides: [a.1.clone(), b.1.clone()],
                    });
                    list.push(Place {
                        words: words(&name),
                        name,
                        kind: Kind::Intersection,
                        target: Target::Node(node_id as NodeId),
                        points: vec![at],
                        fame: (fame(&a.1) + fame(&b.1)) / 2.0,
                    });
                }
            }
        }

        // Named buildings and grounds; areas cut by tile edges come in pieces.
        let mut named: Named = Named::default();
        for tile in tiles {
            for b in &tile.buildings {
                if let Some(name) = &b.name {
                    let (middle, area) = middle(&b.footprint);
                    let civic = if b.kind == BuildingKind::Civic {
                        0.1
                    } else {
                        0.0
                    };
                    let fame = 0.25
                        + (f64::from(b.height) / 200.0).min(0.35) as f32
                        + (area / 20_000.0).min(0.2) as f32
                        + civic;
                    named.add(&mut list, name, Kind::Building, middle, area, fame);
                }
            }
            for a in &tile.areas {
                if let Some(name) = &a.name {
                    let kind = match a.kind {
                        AreaKind::Park | AreaKind::Grass | AreaKind::Pitch => Kind::Park,
                        AreaKind::Plaza => Kind::Plaza,
                        AreaKind::Water => Kind::Water,
                        AreaKind::Parking => Kind::Parking,
                    };
                    let (middle, area) = middle(&a.outline);
                    named.add(&mut list, name, kind, middle, area, 0.0);
                }
            }
        }
        named.finish(&mut list);

        for hood in neighborhoods {
            // Names the city gives to several places say nothing.
            if neighborhoods.iter().filter(|n| n.name == hood.name).count() > 1 {
                continue;
            }
            let Some(ring) = hood.rings.iter().max_by_key(|r| r.len()) else {
                continue;
            };
            let (at, _) = middle(ring);
            list.push(Place {
                words: words(&hood.name),
                name: hood.name.clone(),
                kind: Kind::Neighborhood,
                target: Target::Point(at),
                points: vec![at],
                fame: 0.45,
            });
        }
        // A building of the same name becomes the landmark.
        for &(name, at) in landmarks {
            let same = list
                .iter()
                .position(|p| p.kind == Kind::Building && p.name == name);
            let k = same.unwrap_or_else(|| {
                list.push(Place {
                    words: words(name),
                    name: name.to_string(),
                    kind: Kind::Building,
                    target: Target::Point(at),
                    points: vec![at],
                    fame: 0.0,
                });
                list.len() - 1
            });
            list[k].kind = Kind::Landmark;
            list[k].fame = list[k].fame.max(LANDMARK_FAME);
        }
        let mut vocabulary = Vec::new();
        let mut known: HashMap<&str, u32> = HashMap::new();
        let mut spell = |word| {
            *known.entry(word).or_insert_with(|| {
                vocabulary.push(word.to_string());
                vocabulary.len() as u32 - 1
            })
        };
        let spelled = list.iter().map(|p: &Place| {
            // As many as `score` has bits for.
            let words = p.words.iter().take(u64::BITS as usize);
            words.map(|w| spell(w)).collect()
        });
        Places {
            spelled: spelled.collect(),
            vocabulary,
            crossings,
            list,
        }
    }

    /// Adds the towns on the map.
    pub fn add_towns(&mut self, graph: &RoadGraph) {
        for (name, lat, lon) in TOWNS {
            let at = to_local(lat, lon);
            let near = |n: &Node| DVec2::new(n.pos.x, n.pos.z).distance(at) < IN_TOWN;
            if !graph.nodes.iter().any(near) {
                continue;
            }
            let words = words(name);
            let spelled = words.iter().map(|word| {
                let known = self.vocabulary.iter().position(|w| w == word);
                known.unwrap_or_else(|| {
                    self.vocabulary.push(word.clone());
                    self.vocabulary.len() - 1
                }) as u32
            });
            self.spelled.push(spelled.collect());
            self.list.push(Place {
                name: name.to_string(),
                kind: Kind::Town,
                target: Target::Point(at),
                points: vec![at],
                fame: LANDMARK_FAME,
                words,
            });
        }
    }

    /// The places that best match `query`, best first: how well they match,
    /// then how well known and how near `from` they are.
    pub fn search(&self, query: &str, from: DVec2, max: usize) -> Vec<usize> {
        let all = words(query);
        let typing = !query.ends_with(char::is_whitespace);
        let terms: Vec<Term> = all
            .iter()
            .enumerate()
            .map(|(i, w)| Term::new(w, typing && i + 1 == all.len(), &self.vocabulary))
            .collect();
        let weak: Vec<bool> = self.vocabulary.iter().map(|w| weak(w)).collect();
        if terms.is_empty() {
            return Vec::new();
        }
        let near = |p: &Place| {
            let km = p.nearest(from).1 / 1_000.0;
            0.08 * p.fame - 0.025 * km.min(6.0) as f32
        };
        let mut hits: Vec<(f32, usize)> = Vec::new();
        for (k, place) in self.list.iter().enumerate() {
            if place.kind != Kind::Intersection {
                if let Some(s) = score(&terms, &self.spelled[k], &weak) {
                    hits.push((s + near(place), k));
                }
            }
        }
        for (a, b, joined) in splits(&terms) {
            let scores = |part| -> Vec<Option<f32>> {
                (self.list.iter().zip(&self.spelled))
                    .map(|(p, words)| {
                        let s = (p.kind == Kind::Street).then(|| score(part, words, &weak))?;
                        // Without "and", only near-exact names pair up.
                        s.filter(|&s| joined || s >= 0.8)
                    })
                    .collect()
            };
            let (sa, sb) = (scores(a), scores(b));
            let best =
                |s: &[Option<f32>], ks: &[usize]| ks.iter().filter_map(|&k| s[k]).reduce(f32::max);
            for c in &self.crossings {
                let [x, y] = &c.sides;
                let pair = |p: Option<f32>, q: Option<f32>| Some(p?.min(q?));
                let s = [
                    pair(best(&sa, x), best(&sb, y)),
                    pair(best(&sa, y), best(&sb, x)),
                ];
                if let Some(s) = s.into_iter().flatten().reduce(f32::max) {
                    let bonus = if joined { 0.1 } else { -0.15 };
                    hits.push((s + bonus + near(&self.list[c.place]), c.place));
                }
            }
        }
        hits.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.distinct(hits.into_iter().map(|h| h.1), max)
    }

    /// Named places, not streets, between `NEARBY.0` and `NEARBY.1` meters
    /// from `from`, nearest first.
    pub fn nearby(&self, from: DVec2, max: usize) -> Vec<usize> {
        let mut near: Vec<(f64, usize)> = self
            .list
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                matches!(
                    p.kind,
                    Kind::Building | Kind::Park | Kind::Plaza | Kind::Landmark
                )
            })
            .map(|(k, p)| (p.nearest(from).1, k))
            .filter(|(d, _)| (NEARBY.0..NEARBY.1).contains(d))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.distinct(near.into_iter().map(|n| n.1), max)
    }

    /// The best-known named places within a short drive of `from`, but not
    /// round the corner.
    pub fn famous(&self, from: DVec2, max: usize) -> Vec<usize> {
        let mut known: Vec<(f32, usize)> = self
            .list
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                matches!(
                    p.kind,
                    Kind::Building | Kind::Park | Kind::Plaza | Kind::Neighborhood | Kind::Landmark
                ) && (FAMOUS.0..FAMOUS.1).contains(&p.nearest(from).1)
            })
            .map(|(k, p)| (p.fame, k))
            .collect();
        known.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.distinct(known.into_iter().map(|n| n.1), max)
    }

    /// The landmarks, nearest first, but for any the car is already at and
    /// any whose name says it is not worth a drive.
    pub fn landmarks(&self, from: DVec2) -> Vec<usize> {
        let mut near: Vec<(f64, usize)> = self
            .list
            .iter()
            .enumerate()
            .filter(|(_, p)| p.kind == Kind::Landmark && p.appeal() >= 0.0)
            .map(|(k, p)| (p.nearest(from).1, k))
            .filter(|(d, _)| *d > NEARBY.0 / 2.0)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.into_iter().map(|n| n.1).collect()
    }

    /// The towns, nearest first, but for the one the car is in.
    pub fn towns(&self, from: DVec2) -> Vec<usize> {
        let mut far: Vec<(f64, usize)> = self
            .list
            .iter()
            .enumerate()
            .filter(|(_, p)| p.kind == Kind::Town)
            .map(|(k, p)| (p.nearest(from).1, k))
            .filter(|(d, _)| *d > NEARBY.1)
            .collect();
        far.sort_by(|a, b| a.0.total_cmp(&b.0));
        far.into_iter().map(|n| n.1).collect()
    }

    /// The first `max` places, each name and kind once: a long park cut
    /// into pieces shows once, at its best.
    fn distinct(&self, ks: impl Iterator<Item = usize>, max: usize) -> Vec<usize> {
        let mut out: Vec<usize> = Vec::new();
        for k in ks {
            let (name, kind) = (&self.list[k].name, self.list[k].kind);
            if !out
                .iter()
                .any(|&o| self.list[o].name == *name && self.list[o].kind == kind)
            {
                out.push(k);
            }
            if out.len() == max {
                break;
            }
        }
        out
    }
}

/// How well known a landmark is, 0 to 1: as well as the best-known places.
const LANDMARK_FAME: f32 = 0.9;
/// Suggested nearby places lie this far away, m: far enough to be worth a
/// drive, near enough for a short one.
const NEARBY: (f64, f64) = (250.0, 2_000.0);
/// Well-known places suggested lie this far away, m.
const FAMOUS: (f64, f64) = (600.0, 3_000.0);

/// Words in the names of places people drive to see, and in the names of
/// places they do not.
const SIGHTS: &str = "museum center park garden gardens plz station arena theater theatre \
    library cathedral basilica market mission stadium zoo airport tech pavilion";
const DULL: &str = "jail sheriff police justice campus dining parking garage apartments \
    lofts office offices student building complex commons dog post health emergency village \
    storage terminal school nursing medical dental data business professional";

/// How much a name says the place is worth a drive.
fn appeal(words: &[String]) -> f32 {
    let has = |list: &str| {
        words
            .iter()
            .any(|w| list.split_whitespace().any(|l| l == w))
    };
    let up = if has(SIGHTS) || has("city") && has("hall") {
        0.3
    } else {
        0.0
    };
    let down = if has(DULL) { 0.4 } else { 0.0 };
    up - down
}

/// Where a car neither stops nor turns off to a place beside it.
pub fn freeway(class: RoadClass) -> bool {
    matches!(class, RoadClass::Motorway | RoadClass::Ramp)
}

fn street_fame(class: RoadClass) -> f32 {
    match class {
        RoadClass::Arterial => 0.6,
        RoadClass::Motorway => 0.5,
        RoadClass::Collector => 0.45,
        RoadClass::Residential => 0.3,
        RoadClass::Ramp | RoadClass::Service => 0.05,
    }
}

/// A street's name without the direction in front: "N 1st St" is "1st St".
pub fn undirected(name: &str) -> String {
    match name.split_once(' ') {
        Some((d, rest)) if ["N", "S", "E", "W"].contains(&d) && rest.contains(' ') => rest.into(),
        _ => name.into(),
    }
}

/// The middle of an outline and its area, m².
fn middle(outline: &[DVec2]) -> (DVec2, f64) {
    let n = outline.len();
    let (mut sum, mut twice) = (DVec2::ZERO, 0.0);
    for i in 0..n {
        let (a, b) = (outline[i], outline[(i + 1) % n]);
        let cross = a.perp_dot(b);
        sum += (a + b) * cross;
        twice += cross;
    }
    if twice.abs() < 1e-6 {
        let mean = outline.iter().copied().sum::<DVec2>() / n.max(1) as f64;
        return (mean, 0.0);
    }
    (sum / (3.0 * twice), twice.abs() / 2.0)
}

/// Named places gathered from tiles: pieces of the same place merge, and
/// grounds become better known the larger they are.
#[derive(Default)]
struct Named {
    /// By name and kind: each place, its area-weighted middle and its area.
    found: HashMap<(String, Kind), Vec<(usize, DVec2, f64)>>,
}

impl Named {
    fn add(
        &mut self,
        list: &mut Vec<Place>,
        name: &str,
        kind: Kind,
        at: DVec2,
        area: f64,
        fame: f32,
    ) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        let pieces = self.found.entry((name.to_string(), kind)).or_default();
        let near = pieces
            .iter_mut()
            .find(|(k, _, _)| list[*k].points.iter().any(|p| p.distance(at) < SAME_PLACE));
        if let Some((k, sum, total)) = near {
            *sum += at * area.max(1.0);
            *total += area.max(1.0);
            list[*k].points.push(at);
            list[*k].fame = list[*k].fame.max(fame);
            return;
        }
        pieces.push((list.len(), at * area.max(1.0), area.max(1.0)));
        list.push(Place {
            name: name.to_string(),
            kind,
            target: Target::Point(at),
            points: vec![at],
            fame,
            words: words(name),
        });
    }

    /// Sets each place's middle and, for grounds, how well known it is.
    fn finish(self, list: &mut [Place]) {
        for ((_, kind), pieces) in self.found {
            for (k, sum, area) in pieces {
                list[k].target = Target::Point(sum / area);
                list[k].fame = match kind {
                    Kind::Building => list[k].fame,
                    Kind::Parking => 0.05,
                    _ => 0.2 + ((area.log10() - 2.5) / 3.5).clamp(0.0, 1.0) as f32 * 0.6,
                } + appeal(&list[k].words);
            }
        }
    }
}

/// Words as places are compared: lower case, without accents or
/// punctuation, with street words, directions and ordinals spelled one way.
pub fn words(text: &str) -> Vec<String> {
    let mut clean = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        match fold(c) {
            '\'' | '’' | '.' => {}
            '&' | '@' | '/' => clean.push_str(" and "),
            c if c.is_alphanumeric() => clean.push(c),
            _ => clean.push(' '),
        }
    }
    let mut out: Vec<String> = Vec::new();
    for word in clean.split_whitespace() {
        let word = canonical(word);
        // "twenty first" is 21.
        let tens = out.last().and_then(|w| match w.as_str() {
            "twenty" => Some(20),
            "thirty" => Some(30),
            "forty" => Some(40),
            _ => None,
        });
        match (tens, word.parse::<u32>()) {
            (Some(t), Ok(n)) if n < 10 => *out.last_mut().unwrap() = (t + n).to_string(),
            _ => out.push(word),
        }
    }
    out
}

fn fold(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ý' | 'ÿ' => 'y',
        c => c,
    }
}

const ORDINALS: &str = "first second third fourth fifth sixth seventh eighth ninth tenth \
    eleventh twelfth thirteenth fourteenth fifteenth sixteenth seventeenth eighteenth nineteenth";

fn canonical(word: &str) -> String {
    // "1st", "22nd", "3rd", "4th" are numbers.
    let digits = word.trim_end_matches(char::is_alphabetic);
    if !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && ["", "st", "nd", "rd", "th"].contains(&&word[digits.len()..])
    {
        return digits.trim_start_matches('0').to_string();
    }
    if let Some(n) = ORDINALS.split_whitespace().position(|o| o == word) {
        return (n + 1).to_string();
    }
    match word {
        "street" | "saint" => "st",
        "avenue" | "av" => "ave",
        "boulevard" => "blvd",
        "road" => "rd",
        "drive" => "dr",
        "lane" => "ln",
        "court" => "ct",
        "place" => "pl",
        "parkway" => "pkwy",
        "expressway" => "expy",
        "freeway" => "fwy",
        "highway" => "hwy",
        "circle" => "cir",
        "terrace" => "ter",
        "square" => "sq",
        "alley" => "aly",
        "plaza" => "plz",
        "north" => "n",
        "south" => "s",
        "east" => "e",
        "west" => "w",
        "mount" => "mt",
        "centre" => "center",
        "twentieth" => "20",
        "thirtieth" => "30",
        "fortieth" => "40",
        other => other,
    }
    .to_string()
}

/// Words a name can do without: directions, street types and small words.
const WEAK: &str = "the of and at de la el del n s e w st ave blvd rd dr ln ct pl way pkwy \
    expy fwy hwy cir ter aly";

fn weak(word: &str) -> bool {
    WEAK.split_whitespace().any(|w| w == word)
}

/// How well a typed word matches a word of a name, 0 to 1. `typing` marks
/// the last word while it may be unfinished.
fn likeness(typed: &str, word: &str, typing: bool) -> f32 {
    if typed == word {
        return 1.0;
    }
    let number = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if number(typed) || number(word) {
        return 0.0;
    }
    let (n, m) = (typed.chars().count(), word.chars().count());
    if word.starts_with(typed) && (typing || n >= 3) {
        return 0.6 + 0.3 * n as f32 / m as f32;
    }
    // Short words allow one slip but must start right.
    let allowed = match n {
        0..=2 => 0,
        3..=4 if typed.chars().next() != word.chars().next() => 0,
        3..=6 => 1,
        _ => 2,
    };
    if allowed > 0 {
        if n.abs_diff(m) <= allowed && typos(typed, word) <= allowed {
            return 0.7;
        }
        if typing && m > n && typos(typed, &word.chars().take(n).collect::<String>()) <= allowed {
            return 0.55;
        }
    }
    0.0
}

/// Letters to add, drop, change or swap with a neighbor to turn `a` into `b`.
fn typos(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut rows = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in rows.iter_mut().enumerate() {
        row[0] = i;
    }
    for j in 0..=b.len() {
        rows[0][j] = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let change = usize::from(a[i - 1] != b[j - 1]);
            let mut d = (rows[i - 1][j] + 1)
                .min(rows[i][j - 1] + 1)
                .min(rows[i - 1][j - 1] + change);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d = d.min(rows[i - 2][j - 2] + 1);
            }
            rows[i][j] = d;
        }
    }
    rows[a.len()][b.len()]
}

/// A typed word, and how well it matches each word names are made of.
struct Term<'a> {
    typed: &'a str,
    weak: bool,
    like: Vec<f32>,
}

impl<'a> Term<'a> {
    fn new(typed: &'a str, typing: bool, vocabulary: &[String]) -> Self {
        let like = vocabulary.iter().map(|w| likeness(typed, w, typing));
        Self {
            typed,
            weak: weak(typed),
            like: like.collect(),
        }
    }
}

/// How well typed words match a name's words, given by where they are in the
/// vocabulary, or `None` when a word that matters is missing. Each word of
/// the name matches one typed word.
fn score(terms: &[Term], words: &[u32], weak: &[bool]) -> Option<f32> {
    let mut used = 0u64;
    let (mut sum, mut strong, mut extra) = (0.0, 0, 0.0);
    for term in terms {
        let best = words
            .iter()
            .enumerate()
            .filter(|(i, _)| used & (1 << i) == 0)
            .map(|(i, &w)| (i, term.like[w as usize]))
            .filter(|(_, s)| *s > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1));
        match (best, term.weak) {
            (Some((i, s)), true) => {
                used |= 1 << i;
                extra += 0.05 * s;
            }
            (Some((i, s)), false) => {
                used |= 1 << i;
                sum += s;
                strong += 1;
            }
            (None, true) => extra -= 0.15,
            (None, false) => return None,
        }
    }
    if strong == 0 {
        return None;
    }
    let missed = words
        .iter()
        .enumerate()
        .filter(|(i, &w)| used & (1 << i) == 0 && !weak[w as usize])
        .count();
    Some(sum / strong as f32 + extra - 0.06 * missed as f32)
}

type Terms<'a> = &'a [Term<'a>];

/// Ways to read the typed words as two streets: around "and" or "at" if
/// there is one, joined, or else at every gap between words.
fn splits<'a>(terms: Terms<'a>) -> Vec<(Terms<'a>, Terms<'a>, bool)> {
    if terms.len() < 2 {
        return Vec::new();
    }
    let at = terms[1..terms.len() - 1]
        .iter()
        .position(|t| matches!(t.typed, "and" | "at"))
        .map(|k| k + 1);
    match at {
        Some(k) => vec![(&terms[..k], &terms[k + 1..], true)],
        None => (1..terms.len())
            .map(|k| (&terms[..k], &terms[k..], false))
            .collect(),
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use pitstop_map::fixtures::grid_city;
    use pitstop_map::tile::{Area, Building, HeightGrid};

    /// The fixture grid with downtown names: streets along x by row, and
    /// along z by column; a park and a named building in its middle block.
    pub fn named_city() -> (RoadGraph, Vec<Tile>) {
        let mut graph = grid_city(3);
        let rows = [
            "East Saint James Street",
            "East Santa Clara Street",
            "East San Fernando Street",
            "East San Carlos Street",
        ];
        let columns = [
            "North 1st Street",
            "North 2nd Street",
            "South 3rd Street",
            "South 4th Street",
        ];
        for s in &mut graph.segments {
            let (a, b) = (s.centerline[0], s.centerline[1]);
            s.name = if (a.z - b.z).abs() < 1.0 {
                rows[((a.z + 180.0) / 120.0).round() as usize]
            } else {
                columns[((a.x + 180.0) / 120.0).round() as usize]
            }
            .to_string();
        }
        let square = |x: f64, z: f64, h: f64| -> Vec<DVec2> {
            [(-h, -h), (h, -h), (h, h), (-h, h)]
                .map(|(dx, dz)| DVec2::new(x + dx, z + dz))
                .to_vec()
        };
        let tile = Tile {
            tx: 0,
            tz: 0,
            terrain: HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![0.0; 4],
            },
            buildings: vec![Building {
                footprint: square(-120.0, -120.0, 20.0),
                base_y: 0.0,
                height: 30.0,
                kind: BuildingKind::Civic,
                name: Some("Children's Discovery Museum".into()),
            }],
            trees: Vec::new(),
            lights: Vec::new(),
            areas: vec![
                Area {
                    kind: AreaKind::Park,
                    outline: square(0.0, -60.0, 40.0),
                    name: Some("St. James Park".into()),
                },
                Area {
                    kind: AreaKind::Plaza,
                    outline: square(0.0, 60.0, 30.0),
                    name: Some("Plaza de César Chávez".into()),
                },
            ],
            rails: Vec::new(),
        };
        (graph, vec![tile])
    }

    fn named(places: &Places, query: &str) -> Vec<String> {
        places
            .search(query, DVec2::ZERO, 5)
            .into_iter()
            .map(|k| places.list[k].name.clone())
            .collect()
    }

    #[test]
    fn words_are_spelled_one_way() {
        assert_eq!(words("North First Street"), ["n", "1", "st"]);
        assert_eq!(words("N 1st St."), ["n", "1", "st"]);
        assert_eq!(words("Twenty-First Ave"), ["21", "ave"]);
        assert_eq!(
            words("Plaza de César Chávez"),
            ["plz", "de", "cesar", "chavez"]
        );
        assert_eq!(words("Children's  Museum"), ["childrens", "museum"]);
        assert_eq!(words("1st & Santa Clara"), ["1", "and", "santa", "clara"]);
        assert_eq!(typos("japantwon", "japantown"), 1);
        assert_eq!(typos("pedor", "pedro"), 1);
        assert_eq!(typos("clara", "clark"), 1);
    }

    #[test]
    fn finds_streets_however_they_are_typed() {
        let (graph, tiles) = named_city();
        let places = Places::build(&graph, &[], tiles, &[]);
        for query in [
            "n 1st st",
            "North First Street",
            "1st street",
            "first",
            "N 1ST",
            "st 1 north",
        ] {
            assert_eq!(named(&places, query)[0], "N 1st St", "{query}");
        }
        assert_eq!(named(&places, "santa cl")[0], "E Santa Clara St");
        assert_eq!(named(&places, "sant clara")[0], "E Santa Clara St");
        assert_eq!(named(&places, "san fernandoo")[0], "E San Fernando St");
        // "San" alone fits several streets; the one called just that is none.
        assert!(named(&places, "san").len() >= 2);
        assert!(named(&places, "market").is_empty());
    }

    #[test]
    fn finds_intersections_parks_and_buildings() {
        let (graph, tiles) = named_city();
        let places = Places::build(&graph, &[], tiles, &[]);
        let first = |q: &str| named(&places, q).into_iter().next().unwrap_or_default();
        assert_eq!(first("1st and santa clara"), "N 1st St & E Santa Clara St");
        assert_eq!(first("Santa Clara & First"), "N 1st St & E Santa Clara St");
        assert_eq!(first("2nd at san carlos"), "N 2nd St & E San Carlos St");
        assert_eq!(first("4th san fernando"), "S 4th St & E San Fernando St");
        assert_eq!(first("st james park"), "St. James Park");
        assert_eq!(first("james prk"), "St. James Park");
        assert_eq!(first("cesar chavez"), "Plaza de César Chávez");
        assert_eq!(first("childrens museum"), "Children's Discovery Museum");
        assert_eq!(first("discovery"), "Children's Discovery Museum");
        let park = &places.list[places.search("st james park", DVec2::ZERO, 1)[0]];
        assert_eq!(park.kind, Kind::Park);
        assert_eq!(park.target, Target::Point(DVec2::new(0.0, -60.0)));
        let corner = places.search("1st and santa clara", DVec2::ZERO, 1)[0];
        assert!(matches!(places.list[corner].target, Target::Node(_)));
    }

    #[test]
    fn suggests_nearby_and_well_known_places() {
        let (graph, tiles) = named_city();
        let places = Places::build(&graph, &[], tiles, &[]);
        let names = |ks: Vec<usize>| -> Vec<&str> {
            ks.into_iter()
                .map(|k| places.list[k].name.as_str())
                .collect()
        };
        // South-east of the grid, the plaza is nearest.
        let from = DVec2::new(180.0, 300.0);
        assert_eq!(names(places.nearby(from, 1)), ["Plaza de César Chávez"]);
        // Nothing within 250 m is suggested as nearby.
        assert!(names(places.nearby(DVec2::new(0.0, 60.0), 3))
            .iter()
            .all(|&n| n != "Plaza de César Chávez"));
        // Well-known places are a short drive off: none from 5 km away.
        assert_eq!(places.famous(DVec2::new(1_500.0, 0.0), 5).len(), 3);
        assert!(places.famous(DVec2::new(5_000.0, 0.0), 5).is_empty());
    }

    #[test]
    fn landmarks_take_over_buildings_of_their_name() {
        let (graph, tiles) = named_city();
        let museum = ("Children's Discovery Museum", DVec2::new(0.0, 0.0));
        let tower = ("Tower Hall", DVec2::new(400.0, 0.0));
        let garage = ("West Garage", DVec2::ZERO);
        let places = Places::build(&graph, &[], tiles, &[museum, tower, garage]);
        let named = |name: &str| places.list.iter().filter(|p| p.name == name).count();
        assert_eq!((named(museum.0), named(tower.0)), (1, 1));
        // Nearest first, and not the one the car stands at nor the garage.
        let names = |from: DVec2| -> Vec<&str> {
            let ks = places.landmarks(from);
            ks.iter().map(|&k| places.list[k].name.as_str()).collect()
        };
        assert_eq!(names(DVec2::new(-400.0, 0.0)), [museum.0, tower.0]);
        assert_eq!(names(DVec2::new(390.0, 0.0)), [museum.0]);
        assert_eq!(
            places.list[places.landmarks(DVec2::ZERO)[0]].kind,
            Kind::Landmark
        );
    }

    #[test]
    fn towns_with_a_road_are_places_too() {
        let (mut graph, tiles) = named_city();
        let mut places = Places::build(&graph, &[], tiles, &[]);
        let (_, lat, lon) = TOWNS.into_iter().find(|t| t.0 == "Los Gatos").unwrap();
        let at = to_local(lat, lon);
        let mut far = graph.nodes[0].clone();
        (far.pos.x, far.pos.z) = (at.x + 100.0, at.y);
        graph.nodes.push(far);
        places.add_towns(&graph);
        let has = |town: &str| places.list.iter().any(|p| p.name == town);
        assert!(has("Los Gatos") && !has("Milpitas"));
        assert_eq!(named(&places, "los gat")[0], "Los Gatos");
        // Not the one the car is in.
        let names = |from: DVec2| -> Vec<&str> {
            let ks = places.towns(from);
            ks.iter().map(|&k| places.list[k].name.as_str()).collect()
        };
        assert!(names(DVec2::splat(5_000.0)).contains(&"Los Gatos"));
        assert!(!names(at).contains(&"Los Gatos"));
    }

    /// Prints what the real downtown pack holds and how real queries match.
    #[test]
    #[ignore = "needs the downtown pack"]
    fn downtown_queries() {
        let dir = std::env::var("PITSTOP_PACK").map_or_else(
            |_| {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../../data/packs/downtown")
            },
            std::path::PathBuf::from,
        );
        let pack = pitstop_map::pack::Pack::open(dir).unwrap();
        let places = super::super::load(&pack);
        let count = |k: Kind| places.list.iter().filter(|p| p.kind == k).count();
        for kind in [
            Kind::Street,
            Kind::Intersection,
            Kind::Building,
            Kind::Park,
            Kind::Plaza,
            Kind::Water,
            Kind::Parking,
            Kind::Neighborhood,
            Kind::Landmark,
        ] {
            eprintln!("{:>5} {}", count(kind), kind.label());
        }
        let from = DVec2::ZERO;
        let show = |ks: Vec<usize>| -> Vec<String> {
            ks.into_iter()
                .map(|k| {
                    let p = &places.list[k];
                    format!(
                        "{} ({}, {:.0} m)",
                        p.name,
                        p.kind.label(),
                        p.nearest(from).1
                    )
                })
                .collect()
        };
        eprintln!("famous: {:#?}", show(places.famous(from, 12)));
        eprintln!("nearby: {:?}", show(places.nearby(from, 5)));
        eprintln!("landmarks: {:#?}", show(places.landmarks(from)));
        let expect = [
            ("santa clara", "Santa Clara St"),
            ("1st and santa clara", "Santa Clara St"),
            ("first & san fernando", "San Fernando St"),
            ("st james park", "Saint James Park"),
            ("city hall", "City Hall"),
            ("japantown", "Japantown"),
            ("japantwon", "Japantown"),
            ("cesar chavez", "Chavez"),
            ("the alameda", "The Alameda"),
            ("north first street", "N 1st St"),
            ("sna pedro", "San Pedro"),
            ("guadalupe", "Guadalupe"),
        ];
        let mut misses = Vec::new();
        for (query, want) in expect {
            let found = show(places.search(query, from, 5));
            eprintln!("{query:>22}: {found:?}");
            if !found.first().is_some_and(|f| f.contains(want)) {
                misses.push(query);
            }
        }
        assert!(misses.is_empty(), "{misses:?}");
    }
}
