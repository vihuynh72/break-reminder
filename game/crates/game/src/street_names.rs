//! Street names on screen, on the mini-map's frame: the street the car is
//! on with the way it faces, and the next cross street ahead.

use crate::car::{Lanes, Player};
use crate::minimap::{Frame, BOTTOM_STRIP, TOP_STRIP};
use crate::route;
use crate::world::Roads;
use bevy::{math::DVec3, prelude::*};
use pitstop_map::{
    graph::{LaneId, NodeId, RoadClass, RoadGraph, SegId},
    index::LaneIndex,
};

pub struct StreetNamesPlugin;

impl Plugin for StreetNamesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Whereabouts>()
            .add_systems(Startup, strips.after(crate::minimap::spawn))
            .add_systems(Update, (locate, show).chain());
    }
}

/// Where the car is: the street under it, the next cross street ahead and
/// how far, and the way it faces.
#[derive(Resource, Default, Clone, PartialEq, Debug)]
pub struct Whereabouts {
    pub street: String,
    /// The cross street and meters to it.
    pub cross: Option<(String, f64)>,
    pub heading: &'static str,
}

/// The way a yaw faces, to the nearest of eight. Yaw 0 faces north and
/// positive yaw turns left.
pub fn compass(yaw: f64) -> &'static str {
    const POINTS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let bearing = (-yaw).to_degrees().rem_euclid(360.0);
    POINTS[((bearing + 22.5) / 45.0) as usize % 8]
}

/// A street name the way signs write it: "West San Carlos Street" becomes
/// "W San Carlos St".
pub fn abbreviate(name: &str) -> String {
    const SUFFIXES: [(&str, &str); 17] = [
        ("Street", "St"),
        ("Avenue", "Ave"),
        ("Boulevard", "Blvd"),
        ("Road", "Rd"),
        ("Drive", "Dr"),
        ("Lane", "Ln"),
        ("Court", "Ct"),
        ("Place", "Pl"),
        ("Parkway", "Pkwy"),
        ("Expressway", "Expy"),
        ("Freeway", "Fwy"),
        ("Highway", "Hwy"),
        ("Circle", "Cir"),
        ("Terrace", "Ter"),
        ("Square", "Sq"),
        ("Alley", "Aly"),
        ("Plaza", "Plz"),
    ];
    let part = |part: &str| {
        let mut words: Vec<&str> = part.split_whitespace().collect();
        if words.len() >= 3 {
            if let Some(d) = ["North", "South", "East", "West"]
                .iter()
                .position(|&w| w == words[0])
            {
                words[0] = ["N", "S", "E", "W"][d];
            }
        }
        if words.len() >= 2 {
            if words[0] == "Mount" {
                words[0] = "Mt";
            }
            let last = words.len() - 1;
            if let Some(&(_, short)) = SUFFIXES.iter().find(|(long, _)| *long == words[last]) {
                words[last] = short;
            }
        }
        words.join(" ")
    };
    name.split('/')
        .map(part)
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" / ")
}

/// The drive lane under the car and how far along it, when the car is on it
/// and faces its way; `None` in the middle of an intersection or off the road.
fn on_lane(graph: &RoadGraph, lanes: &LaneIndex, pos: DVec3, yaw: f64) -> Option<(LaneId, f64)> {
    let (lane, along) = lanes.nearest(pos, yaw)?;
    let (at, dir) = route::at(&graph.lanes[lane as usize].path, f64::from(along));
    let facing = DVec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let near = at.with_y(0.0).distance(pos.with_y(0.0)) < 12.0;
    (near && dir.dot(facing) > 0.8).then_some((lane, f64::from(along)))
}

/// The direction a segment leaves a node in, on the ground plane.
fn leaving(graph: &RoadGraph, segment: SegId, node: NodeId) -> DVec3 {
    let line = &graph.segments[segment as usize].centerline;
    let (a, b) = if graph.segments[segment as usize].from == node {
        (line[0], line[1])
    } else {
        (line[line.len() - 1], line[line.len() - 2])
    };
    (b - a).with_y(0.0).normalize_or_zero()
}

/// The street crossing at a node for traffic arriving on `from` heading
/// `ahead`: the named street meeting it most squarely, never a freeway or
/// the street itself, nor one that runs on nearly straight.
fn cross_at(graph: &RoadGraph, node: NodeId, from: SegId, ahead: DVec3) -> Option<String> {
    let street = abbreviate(&graph.segments[from as usize].name);
    graph.nodes[node as usize]
        .segments
        .iter()
        .filter(|&&s| s != from)
        .filter_map(|&s| {
            let segment = &graph.segments[s as usize];
            let name = abbreviate(&segment.name);
            let freeway = matches!(segment.class, RoadClass::Motorway | RoadClass::Ramp);
            let along = leaving(graph, s, node).dot(ahead).abs();
            (!name.is_empty() && name != street && !freeway && along < 0.8).then_some((along, name))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, name)| name)
}

/// The next cross street going straight on from `along` meters into `lane`,
/// and meters to the middle of its intersection, within `range` meters.
fn next_cross(
    graph: &RoadGraph,
    mut lane: LaneId,
    along: f64,
    range: f64,
) -> Option<(String, f64)> {
    let mut gone = -along;
    loop {
        let l = &graph.lanes[lane as usize];
        gone += f64::from(l.length);
        let segment = &graph.segments[l.segment as usize];
        let node = if l.forward { segment.to } else { segment.from };
        let (end, before) = (l.path[l.path.len() - 1], l.path[l.path.len() - 2]);
        let middle = gone
            + end
                .with_y(0.0)
                .distance(graph.nodes[node as usize].pos.with_y(0.0));
        if middle > range {
            return None;
        }
        let ahead = (end - before).with_y(0.0).normalize_or_zero();
        if let Some(name) = cross_at(graph, node, l.segment, ahead) {
            return Some((name, middle));
        }
        let way = route::next(graph, lane, 0)?;
        gone += f64::from(way.length);
        lane = way.to;
    }
}

/// Updates the whereabouts from the car. Between lanes, in the middle of an
/// intersection, the street and cross street stay as they were.
fn locate(
    player: Res<Player>,
    roads: Res<Roads>,
    lanes: Res<Lanes>,
    mut whereabouts: ResMut<Whereabouts>,
) {
    let (pos, yaw) = (player.now.pos, player.yaw());
    let mut now = whereabouts.clone();
    now.heading = compass(yaw);
    let graph = &roads.0;
    if let Some((lane, along)) = on_lane(graph, &lanes.0, pos, yaw) {
        let segment = &graph.segments[graph.lanes[lane as usize].segment as usize];
        now.street = match abbreviate(&segment.name) {
            name if !name.is_empty() => name,
            _ if segment.class == RoadClass::Ramp => "Ramp".into(),
            _ => String::new(),
        };
        now.cross = next_cross(graph, lane, along, 1_600.0);
    }
    whereabouts.set_if_neq(now);
}

#[derive(Component)]
enum Label {
    Heading,
    Street,
    Cross,
    Distance,
}

#[derive(Component)]
struct CrossStrip;

/// The two strips on the mini-map: the cross street ahead along the top,
/// and the heading and street along the bottom.
fn strips(mut commands: Commands, frame: Single<Entity, With<Frame>>) {
    let px = Val::Px;
    let shade = BackgroundColor(Color::srgba(0.02, 0.02, 0.03, 0.72));
    let strip = |top: bool, height: f32| Node {
        position_type: PositionType::Absolute,
        top: if top { px(0.0) } else { Val::Auto },
        bottom: if top { Val::Auto } else { px(0.0) },
        width: Val::Percent(100.0),
        height: px(height),
        padding: UiRect::horizontal(px(10.0)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        column_gap: px(8.0),
        ..default()
    };
    let text = |label: Label, size: f32, color: Color| {
        (
            label,
            Text::new(""),
            TextFont::from_font_size(size),
            TextColor(color),
            TextLayout::no_wrap(),
        )
    };
    let grey = Color::srgb(0.7, 0.72, 0.75);
    commands.entity(*frame).with_children(|frame| {
        frame
            .spawn((CrossStrip, strip(true, TOP_STRIP), shade))
            .with_children(|strip| {
                strip
                    .spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: px(8.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            Text::new("NEXT"),
                            TextFont::from_font_size(12.0),
                            TextColor(grey),
                        ));
                        row.spawn(text(Label::Cross, 17.0, Color::WHITE));
                    });
                strip.spawn(text(Label::Distance, 15.0, grey));
            });
        frame
            .spawn((
                Node {
                    justify_content: JustifyContent::FlexStart,
                    ..strip(false, BOTTOM_STRIP)
                },
                shade,
            ))
            .with_children(|strip| {
                strip
                    .spawn((
                        Node {
                            min_width: px(34.0),
                            padding: UiRect::axes(px(5.0), px(2.0)),
                            justify_content: JustifyContent::Center,
                            border_radius: BorderRadius::all(px(4.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(1.0, 0.82, 0.3)),
                    ))
                    .with_child(text(Label::Heading, 16.0, Color::srgb(0.08, 0.08, 0.09)));
                strip.spawn(text(Label::Street, 19.0, Color::WHITE));
            });
    });
}

/// Meters as a driver in the US reads them: feet up to 1,000, then miles.
pub fn distance(meters: f64) -> String {
    let feet = meters / 0.3048;
    if feet < 1_000.0 {
        format!("{} ft", ((feet / 50.0).round() * 50.0).max(50.0))
    } else {
        format!("{:.1} mi", meters / 1_609.344)
    }
}

fn show(
    whereabouts: Res<Whereabouts>,
    mut labels: Query<(&Label, &mut Text)>,
    mut strip: Single<&mut Visibility, With<CrossStrip>>,
) {
    if !whereabouts.is_changed() {
        return;
    }
    let w = &*whereabouts;
    for (label, mut text) in &mut labels {
        let wanted = match (label, &w.cross) {
            (Label::Heading, _) => w.heading.to_string(),
            (Label::Street, _) => w.street.clone(),
            (Label::Cross, Some((name, _))) => name.clone(),
            (Label::Distance, Some((_, meters))) => distance(*meters),
            _ => String::new(),
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
    strip.set_if_neq(if w.cross.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::fixtures::grid_city;
    use std::f64::consts::{FRAC_PI_2, PI};

    #[test]
    fn abbreviates_like_street_signs() {
        assert_eq!(abbreviate("West San Carlos Street"), "W San Carlos St");
        assert_eq!(abbreviate("North 1st Street"), "N 1st St");
        assert_eq!(abbreviate("The Alameda"), "The Alameda");
        assert_eq!(abbreviate("West Street"), "West St");
        assert_eq!(abbreviate("Street 3"), "Street 3");
        assert_eq!(
            abbreviate("Mount Hamilton View Drive"),
            "Mt Hamilton View Dr"
        );
        assert_eq!(
            abbreviate("McKee Road  / East Julian Street"),
            "McKee Rd / E Julian St"
        );
        assert_eq!(abbreviate(""), "");
    }

    #[test]
    fn compass_points() {
        assert_eq!(compass(0.0), "N");
        assert_eq!(compass(-FRAC_PI_2), "E");
        assert_eq!(compass(FRAC_PI_2), "W");
        assert_eq!(compass(PI), "S");
        assert_eq!(compass(-PI / 4.0), "NE");
        assert_eq!(compass(3.0 * PI / 4.0), "SW");
        assert_eq!(compass(-0.3), "N");
    }

    #[test]
    fn distances_read_in_feet_then_miles() {
        assert_eq!(distance(5.0), "50 ft");
        assert_eq!(distance(100.0), "350 ft");
        assert_eq!(distance(800.0), "0.5 mi");
    }

    #[test]
    fn finds_the_street_and_the_next_cross_street() {
        let graph = grid_city(3);
        let lanes = LaneIndex::new(&graph);
        // Halfway along the first street, heading east.
        let street = &graph.segments[0];
        let mid = street.centerline[0].lerp(street.centerline[1], 0.5) + DVec3::Z * 1.6;
        let (lane, along) = on_lane(&graph, &lanes, mid, -FRAC_PI_2).unwrap();
        assert_eq!(graph.lanes[lane as usize].segment, 0);
        let (name, meters) = next_cross(&graph, lane, along, 1_000.0).unwrap();
        // The street heading south from the next node; that node's other
        // street runs straight on.
        assert_eq!(name, graph.segments[3].name);
        assert!((meters - 60.0).abs() < 2.0, "{meters}");
        // Facing across the street, the car is on no lane.
        assert_eq!(on_lane(&graph, &lanes, mid, 0.0), None);
        // Nothing within 30 m.
        assert_eq!(next_cross(&graph, lane, along, 30.0), None);
    }
}
