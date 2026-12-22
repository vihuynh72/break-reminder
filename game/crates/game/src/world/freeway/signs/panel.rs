//! One green guide sign: what it says and how it is drawn, after
//! California's: the routes in their shields, the names in lower case, then
//! the distance or the arrows, and the exit's number on a tab on top.

use super::face::Face;
use super::letters::{On, LETTERS, OVER, UNDER};
use super::number;
use super::shield::{Route, SHIELD};
use crate::street_names::abbreviate;
use crate::world::Geometry;
use bevy::{math::DVec3, prelude::*};
use pitstop_map::graph::Segment;

/// Height of a capital, m: twice the real ones', to read from 200 m on a
/// screen that shows a fraction of what an eye sees.
const CAPITAL: f32 = 0.75;
/// Widths and heights below are in heights of a capital.
const ROW: f32 = OVER + UNDER;
/// The distance, the way along a route and the exit's number are this tall.
const SMALL: f32 = 0.8;
const SHIELDS: f32 = SHIELD + 0.3;
const BETWEEN: f32 = 0.3;
const PAD: Vec2 = Vec2::new(0.8, 0.35);
const ARROW: f32 = 2.2;
/// Longer lines squeeze to this width.
const WIDEST: f32 = 9.5;
/// A name of more letters takes two rows.
const LONGEST: usize = 20;
/// From the middle of one lane to the next, m.
const LANE: f32 = 3.6;
/// A quarter mile, m.
const QUARTER: f64 = 402.336;

/// What ends a sign.
pub enum End {
    /// The way to the exit, from here.
    Miles(String),
    /// Leave here, to the right or left, from this many lanes.
    Arrows { right: bool, lanes: usize },
}

/// A distance as signs round it, to a quarter mile, unless it is nearer.
pub fn miles(meters: f64) -> Option<String> {
    let quarters = (meters / QUARTER).round() as usize;
    let whole = match quarters / 4 {
        0 => String::new(),
        n => n.to_string(),
    };
    let unit = if quarters > 4 { "MILES" } else { "MILE" };
    let part = ["", "¼", "½", "¾"][quarters % 4];
    (quarters > 0).then(|| format!("{whole}{part} {unit}"))
}

/// Names as signs shorten them, long ones in two rows.
fn names(places: &[String]) -> Vec<String> {
    let mut rows = Vec::new();
    for place in places.iter().take(2) {
        // "Bascom Avenue South" ends in the way, not in the kind of street.
        let (street, way) = place
            .rsplit_once(' ')
            .filter(|(_, last)| ["North", "South", "East", "West"].contains(last))
            .map_or((place.as_str(), String::new()), |(street, way)| {
                (street, format!(" {way}"))
            });
        let name = format!("{}{way}", abbreviate(street))
            .replace("International", "Int’l")
            .replace("Saint ", "St ");
        let middle = name.len() / 2;
        let spaces = name.match_indices(' ').map(|(k, _)| k);
        let split = spaces
            .min_by_key(|k| k.abs_diff(middle))
            .filter(|_| name.chars().count() > LONGEST);
        match split {
            Some(k) => rows.extend([name[..k].to_string(), name[k + 1..].to_string()]),
            None => rows.push(name),
        }
    }
    rows
}

enum Row {
    Routes(Vec<Route>, String),
    /// A line, and how tall its capitals are.
    Text(String, f32),
}

fn width(text: &str, tall: f32) -> f32 {
    (LETTERS.width(On::Green, text) * tall).min(WIDEST)
}

impl Row {
    fn height(&self) -> f32 {
        match self {
            Row::Routes(..) => SHIELDS,
            Row::Text(_, tall) => ROW * tall,
        }
    }

    fn width(&self) -> f32 {
        match self {
            Row::Routes(routes, way) => {
                let shields = routes.iter().map(|r| r.width() + BETWEEN);
                shields.sum::<f32>() + width(way, SMALL)
            }
            Row::Text(text, tall) => width(text, *tall),
        }
    }
}

pub struct Panel {
    rows: Vec<Row>,
    exit: String,
    /// The way its arrows point, `1` for right and `-1` for left, and how
    /// many there are.
    arrows: Option<(f32, usize)>,
}

impl Panel {
    /// The sign for the exit onto `ramp`, if it is known where that leads.
    pub fn new(ramp: &Segment, end: End) -> Option<Self> {
        let routes: Vec<Route> = ramp.toward.iter().filter_map(|t| Route::parse(t)).collect();
        let mut rows = Vec::new();
        if let Some(first) = routes.first() {
            if routes.iter().all(|r| r.number == first.number) {
                let way = if routes.len() == 1 {
                    first.way.as_str()
                } else {
                    ""
                };
                rows.push(Row::Routes(vec![first.clone()], way.to_string()));
            } else if routes.iter().all(|r| r.way == first.way) {
                rows.push(Row::Routes(routes.clone(), first.way.clone()));
            } else {
                let row = |r: &Route| Row::Routes(vec![r.clone()], r.way.clone());
                rows.extend(routes.iter().take(2).map(row));
            }
        }
        let names = names(&ramp.places).into_iter();
        rows.extend(names.map(|name| Row::Text(name, 1.0)));
        if rows.is_empty() {
            return None;
        }
        let arrows = match end {
            End::Miles(text) => {
                rows.push(Row::Text(text, SMALL));
                None
            }
            End::Arrows { right, lanes } => Some((if right { 1.0 } else { -1.0 }, lanes)),
        };
        Some(Self {
            rows,
            exit: number(ramp),
            arrows,
        })
    }

    /// What its arrows take beside the rows, or under them where there is one
    /// for each of several lanes.
    fn arrows(&self) -> Vec2 {
        match self.arrows {
            None => Vec2::ZERO,
            Some((_, 1)) => Vec2::new(ARROW + 0.4, 0.0),
            Some(_) => Vec2::new(0.0, ARROW),
        }
    }

    /// Its width and height, without the tab, in heights of a capital.
    fn inner(&self) -> Vec2 {
        let wide = self.rows.iter().map(Row::width).fold(0.0, f32::max);
        let lanes = self.arrows.map_or(1, |(_, lanes)| lanes) - 1;
        let wide = wide.max(lanes as f32 * LANE / CAPITAL + ARROW);
        let high: f32 = self.rows.iter().map(Row::height).sum();
        Vec2::new(wide, high.max(ARROW)) + self.arrows() + PAD * 2.0
    }

    /// Its width and height without the tab, m.
    pub fn size(&self) -> Vec2 {
        self.inner() * CAPITAL
    }

    /// Draws it over `foot`, the middle of its lower edge, facing drivers
    /// whose right is `right`.
    pub fn draw(&self, geometry: &mut Geometry, foot: DVec3, right: DVec3) {
        let mut face = Face {
            geometry,
            foot,
            right,
            scale: CAPITAL,
        };
        let (size, beside) = (self.inner(), self.arrows());
        face.board(Vec2::new(0.0, size.y / 2.0), size);
        if !self.exit.is_empty() {
            let text = format!("EXIT {}", self.exit);
            let wide = width(&text, SMALL);
            let tab = Vec2::new(wide + PAD.x, ROW * SMALL + 0.3);
            let at = Vec2::new((size.x - tab.x) / 2.0, size.y + tab.y / 2.0);
            face.board(at, tab);
            let line = [at.x, at.y - SMALL / 2.0];
            face.text(&text, line, wide, SMALL, On::Green);
        }
        // The rows are centered in what the arrows leave.
        let mut middle = 0.0;
        if let Some((side, lanes)) = self.arrows {
            middle = side * -beside.x / 2.0;
            let level = if lanes > 1 {
                PAD.y + ARROW / 2.0
            } else {
                size.y / 2.0
            };
            let from = if lanes > 1 {
                (lanes - 1) as f32 * LANE / CAPITAL / -2.0
            } else {
                side * ((size.x - ARROW) / 2.0 - PAD.x)
            };
            for k in 0..lanes {
                let at = Vec2::new(from + k as f32 * LANE / CAPITAL, level);
                face.arrow(at, ARROW, side);
            }
        }
        let high: f32 = self.rows.iter().map(Row::height).sum();
        let mut y = (size.y + beside.y + high) / 2.0;
        for row in &self.rows {
            y -= row.height();
            match row {
                Row::Routes(routes, way) => {
                    let level = y + SHIELDS / 2.0;
                    let mut x = middle - row.width() / 2.0;
                    for route in routes {
                        let wide = route.width();
                        route.draw(&mut face, Vec2::new(x + wide / 2.0, level));
                        x += wide + BETWEEN;
                    }
                    let wide = width(way, SMALL);
                    let line = [x + wide / 2.0, level - SMALL / 2.0];
                    face.text(way, line, wide, SMALL, On::Green);
                }
                Row::Text(text, tall) => {
                    let line = [middle, y + UNDER * tall];
                    face.text(text, line, row.width(), *tall, On::Green);
                }
            }
        }
    }
}

#[cfg(test)]
impl Panel {
    /// What it says, a row to a line.
    pub fn words(&self) -> String {
        let rows = self.rows.iter().map(|row| match row {
            Row::Routes(routes, way) => {
                let numbers: Vec<&str> = routes.iter().map(|r| r.number.as_str()).collect();
                format!("[{}] {way}", numbers.join("] ["))
            }
            Row::Text(text, _) => text.clone(),
        });
        let arrow = |(side, lanes)| if side > 0.0 { "->" } else { "<-" }.repeat(lanes);
        let exit = (!self.exit.is_empty()).then(|| format!("EXIT {}", self.exit));
        let all = exit.into_iter().chain(rows).chain(self.arrows.map(arrow));
        all.collect::<Vec<_>>().join(" / ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distances_go_by_quarter_miles() {
        let said = [90.0, 380.0, 805.0, 1_250.0, 1_600.0, 2_010.0].map(miles);
        let said = said.each_ref().map(Option::as_deref);
        let rows = ["¼ MILE", "½ MILE", "¾ MILE", "1 MILE", "1¼ MILES"].map(Some);
        assert_eq!(said[0], None);
        assert_eq!(said[1..], rows);
    }

    #[test]
    fn names_are_short_and_all_their_letters_are_drawn() {
        let places = ["Bascom Avenue South", "San José International Airport"];
        let rows = names(&places.map(String::from));
        assert_eq!(rows, ["Bascom Ave South", "San José", "Int’l Airport"]);
        assert_eq!(names(&["Saint James Street".to_string()]), ["St James St"]);
        let drawn = |c| c == ' ' || LETTERS.cell(On::Green, c) != LETTERS.cell(On::Green, ' ');
        assert!(rows.iter().all(|r| r.chars().all(drawn)));
    }
}
