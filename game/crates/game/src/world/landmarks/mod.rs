//! Landmarks: the buildings a city is known by, made by hand in code. The
//! map has one outline and one height per building, so a landmark stands
//! in for the map's buildings under it and draws its own shape.
//!
//! # Adding a landmark
//!
//! 1. Copy `city_hall.rs` to a new file and declare its [`Landmark`]: its
//!    name; `at`, the latitude and longitude its parts are measured from
//!    (put it on the building, so it falls in the same map tile); what it
//!    `replaces`; `bounds`, the box its parts stay in; and `build`.
//! 2. Add `mod <file>;` below and the landmark to [`LANDMARKS`]. A
//!    landmark drawn as a part of another is named "<the other's name>,
//!    <the part>": it is drawn, but only the whole is a place to drive to.
//! 3. Write `build` with the shapes in [`kit`]: meters from `at`, x east, y
//!    up, z south, bearings in degrees clockwise from north. Arches, round
//!    windows and panels stand upright in a wall with `upright`, roofs sit
//!    alone on walls with `roof`, braces and frames are `bar`s, lettering
//!    needs no panel; if a shape is missing, add it to the kit rather than
//!    to the landmark. Put parts under a meter or so thick (fins, ribs,
//!    columns, lettering) on `kit.fine`, which shows only within
//!    [`DETAIL`]; the few the building is known by from afar, such as a
//!    rooftop sign, on `kit.signature`, which shows as far as the body; the
//!    rest on `kit.body`. Name the finishes at the top of the file, as City
//!    Hall does.
//! 4. Declare what stops the car (below).
//! 5. Run `cargo test -p pitstop-game landmarks`: it checks that the body
//!    is closed, the box, a budget of 6,000 triangles and 1,500 for the
//!    signature parts.
//!
//! # Finding what it replaces
//!
//! `Replace::Named` takes the building's name in the pack, which comes from
//! OpenStreetMap; `Replace::Containing` takes a point inside it, for
//! buildings without a name. Every map building matched is skipped, both
//! copies where the county lists an outline twice. A landmark that names
//! buildings draws only when its tile holds one of them, so it never doubles
//! up with the map. One the map has nothing for, newer than its data, names
//! none (`replaces: &[]`) and stands on the empty ground.
//!
//! The pack merges a building's parts into one outline, but OpenStreetMap
//! often has the parts with their heights (`building:part`): fetch
//! `https://api.openstreetmap.org/api/0.6/map?bbox=west,south,east,north`
//! for a small box round the building, take each part's nodes through
//! [`pitstop_core::geo::to_local`] less `at`, simplify to half a meter and
//! cite the ways in the file.
//!
//! # What stops the car
//!
//! Declare the ground floor with `kit.solid(outline)` for each wall that
//! stands on the ground, and `kit.posts(points, radius)` for columns and
//! posts standing clear: they stop the car and the camera in place of the
//! replaced map outlines. Leave out what stands above the ground (canopies,
//! bridges, roofs), walls hidden inside others, and paving or steps lower
//! than a curb. A landmark that declares no outline stops the car at the
//! map's. To check, add a line to `landmark_fronts` in `car/mod.rs` and run
//! it on the pack: `PITSTOP_PACK=<pack> cargo test -p pitstop-game
//! landmark_fronts -- --ignored --nocapture`.
//!
//! # Checking it
//!
//! Build once, then take pictures with the fly camera (from `game/`):
//!
//! ```text
//! PITSTOP_SAVE=<scratch>/save.json target/debug/pitstop-game \
//!   --pack <repo>/data/packs/downtown --fly --at x,y,z,yaw,pitch \
//!   --screenshot <scratch>/shot.png < <(sleep 90)
//! ```
//!
//! `x,y,z` are world meters: `at` through `to_local`, and y the ground,
//! about 25 m downtown. Yaw is degrees left of north (east is -90) and
//! pitch degrees up. Take one at a driver's height (ground + 1.2 m) from
//! the nearest street in both directions, one from across the street or
//! square, one from 150 m up at pitch -40, and one from about 1 km down a
//! straight street that points at it. The log line before the picture
//! gives the frame rate. City Hall's, from the street west of it:
//! `--at 272,25.8,-319.6,-72,3`; from the air: `--at 260,175,-420,-135,-40`.
//! Then put each picture beside photographs and fix what gives it away.
//!
//! # Mistakes made so far
//!
//! - Check which side of the street it stands on in the picture from the
//!   air before detailing a face: City Hall's plaza is south of Santa Clara
//!   Street, not north.
//! - A `Windows` finish's `look` is the hash the facade shader picks walls
//!   by; try a few and look, as for City Hall's white offices (13).
//! - Paint is six bits a channel, so close colors come out the same.
//! - A 1 km picture along a street that bends shows only the buildings in
//!   between.
//! - Frame rates are noisy while the machine is busy; compare the same
//!   camera before and after, back to back, more than once.
//! - Ground under a landmark slopes: solids that start at the ground reach
//!   below the lowest ground under them, so put `at` where it reads best,
//!   not at the lowest corner.
//! - The kit's point is `kit.origin()`; never read it back from the meshes.

mod administration;
mod ainsley_house;
mod airport;
mod airport_garage;
mod airport_shelters;
mod airport_terminal_a;
mod airport_terminal_b;
mod airport_tower;
mod almaden_111;
mod almaden_150;
mod almaden_303;
mod almaden_488;
mod almaden_boulevard;
mod amphitheatre;
mod arena;
mod art_building;
mod athletics_center;
mod bank_of_italy;
mod bellew_hotel;
mod berryessa_station;
mod bicycle_bridge;
mod business_tower;
mod california_theatre;
mod campbell_avenue_north;
mod campbell_avenue_south;
mod campbell_cannery;
mod campbell_crossing;
mod campbell_fronts;
mod campbell_school;
mod campbell_theatre;
mod campbell_water_tower;
mod campus_village_2;
mod campus_village_a;
mod campus_village_b;
mod campus_village_c;
mod cannery_tower;
mod casino_tower;
mod castro_100;
mod castro_200_east;
mod castro_200_west;
mod castro_300;
mod castro_444;
mod castro_street;
mod cathedral_basilica;
mod central_classroom;
mod childrens_museum;
mod city_center;
mod city_center_homes;
mod city_hall;
mod city_heights;
mod civic_auditorium;
mod clark_hall;
mod computer_museum;
mod convention_center;
mod convention_hotels;
mod convention_wing;
mod county_center;
mod dining_commons;
mod diridon_station;
mod duncan_hall;
mod dwight_bentel;
mod east_buildings;
mod engineering;
mod enterprise_way;
mod event_center;
mod faculty_offices;
mod family_justice_center;
mod federal_building;
mod first_church;
mod first_street;
mod first_street_675;
mod first_unitarian;
mod five_wounds_church;
mod football_stadium;
mod fretwell_building;
mod garden_theater;
mod gillis_hall;
mod grant_road_hospital;
mod great_mall;
mod hammer_theatre;
mod hangar_one;
mod hangar_two;
mod heritage_plaza;
mod history_park;
mod hotel_de_anza;
mod industrial_studies;
mod japantown_corner;
mod japantown_issei;
mod japantown_museum;
mod japantown_temple;
mod japantown_temple_halls;
mod joe_west_hall;
mod king_library;
#[allow(dead_code)] // Shapes and finishes not every landmark uses yet.
pub(super) mod kit;
mod la_canada;
mod lens_office;
mod lick_1375;
mod lincoln_avenue;
mod little_saigon;
mod little_saigon_corner;
mod little_saigon_shops;
mod loop_offices;
mod los_gatos_high;
mod los_gatos_theatre;
mod lyndon_plaza;
mod macquarrie_hall;
mod main_jail;
mod market_60;
mod market_square;
mod milpitas_station;
mod miro_towers;
mod mission_santa_clara;
mod moorhead_hall;
mod mountain_view_city_hall;
mod mountain_view_depot;
mod mountain_view_parts;
mod mountain_view_theater;
mod murphy_avenue;
mod murphy_ribbon;
mod museum_of_art;
mod music;
mod new_century_block;
mod noyce_building;
mod oakridge;
mod office_walls;
mod old_courthouse;
mod old_science_building;
mod old_town;
mod olsen_glass_office;
mod one_south_market;
mod opera_house;
mod park_200;
mod park_avenue_towers;
mod park_vista;
mod performing_arts;
mod plaza_hotel;
mod pruneyard_towers;
mod raised_rail;
mod rankin_block;
mod rec_center;
mod relay_tower;
mod residences_360;
mod ring_garages;
mod ring_neighbors;
mod ring_office;
mod riverpark_towers;
mod rosicrucian_museum;
mod rosicrucian_park;
mod sainte_claire;
mod sainte_claire_building;
mod san_fernando_50;
mod san_pedro_market;
mod san_pedro_parts;
mod san_pedro_sides;
mod san_pedro_square;
mod san_pedro_towers;
mod santa_clara_160;
mod santa_clara_333;
mod santa_clara_convention;
mod santa_clara_freeway;
mod santa_clara_halls;
mod santa_clara_palm_drive;
mod santa_cruz_avenue;
mod santana_row;
mod santana_row_corner;
mod santana_row_east;
mod santana_row_garage;
mod santana_row_hotel;
mod santana_row_parts;
mod science_building;
mod scottish_rite;
mod second_street;
mod second_street_towers;
mod security_building;
mod silver_canopies;
mod soccer_stadium;
mod south_campus;
mod south_campus_garage;
mod south_garage;
mod south_hall;
mod south_market_125;
mod south_market_55;
mod south_sheds;
mod spartan_complex;
mod spartan_memorial;
mod st_james_monuments;
mod st_james_square;
mod stadium;
mod stadium_ends;
mod stadium_field;
mod storefront;
mod student_union;
mod sunnyvale_city_hall;
mod sunnyvale_station;
mod sweeney_hall;
mod swig_hall;
mod tank_farm;
mod tech_museum;
mod technology_services;
mod ten_almaden;
mod the_88;
mod the_axis;
mod the_fay;
mod the_grad;
mod theme_park;
mod tower;
mod tower_hall;
mod triangle_building;
mod trim;
mod trinity_cathedral;
mod uchida_hall;
mod washburn_hall;
mod washington_square_hall;
mod wellness_center;
mod west_garage;
mod winchester_dome;
mod winchester_house;
mod winchester_house_towers;
mod winchester_house_wings;
mod winchester_parts;
mod winchester_white_towers;
mod wind_tunnels;

use super::{corner, Geometry, Part};
use bevy::{
    camera::visibility::VisibilityRange,
    log::debug,
    math::{DVec2, DVec3},
};
use kit::{Ground, Kit, Solid};
use pitstop_core::geo::to_local;
use pitstop_map::tile::{inside, tile_of, Building, Tile};
use std::sync::OnceLock;

/// Small parts show within this many meters of the camera, measured to
/// their middle. They go at once rather than fade: the shader measures a
/// fade from the mesh's origin, the middle of its tile, not from the parts.
pub const DETAIL: VisibilityRange = VisibilityRange {
    start_margin: 0.0..0.0,
    end_margin: 350.0..350.0,
    use_aabb: true,
};

/// Every landmark.
const LANDMARKS: &[Landmark] = &[
    airport_garage::GARAGE,
    airport_shelters::SHELTERS,
    airport_terminal_a::TERMINAL_A,
    airport_terminal_b::TERMINAL_B,
    airport_tower::TOWER,
    city_hall::CITY_HALL,
    civic_auditorium::CIVIC_AUDITORIUM,
    tower_hall::TOWER_HALL,
    triangle_building::TRIANGLE_BUILDING,
    arena::ARENA,
    park_avenue_towers::TOWERS,
    park_avenue_towers::NORTH_TOWER,
    almaden_111::ALMADEN_111,
    almaden_150::ALMADEN_150,
    almaden_boulevard::ALMADEN_1,
    almaden_boulevard::ALMADEN_55,
    almaden_boulevard::ALMADEN_99,
    amphitheatre::AMPHITHEATRE,
    park_200::PARK_200,
    riverpark_towers::RIVERPARK_TOWERS,
    riverpark_towers::NORTH_TOWER,
    santa_clara_333::SANTA_CLARA_333,
    bank_of_italy::BANK_OF_ITALY,
    bellew_hotel::BELLEW_HOTEL,
    bicycle_bridge::BICYCLE_BRIDGE,
    berryessa_station::STATION,
    berryessa_station::GARAGE,
    berryessa_station::NORTH,
    berryessa_station::SOUTH,
    performing_arts::PERFORMING_ARTS,
    museum_of_art::MUSEUM_OF_ART,
    diridon_station::DIRIDON_STATION,
    plaza_hotel::PLAZA_HOTEL,
    pruneyard_towers::PRUNEYARD_TOWERS,
    king_library::KING_LIBRARY,
    lens_office::LENS_OFFICE,
    loop_offices::FIRST,
    loop_offices::SECOND,
    loop_offices::THIRD,
    loop_offices::FOURTH,
    loop_offices::FIFTH,
    loop_offices::SIXTH,
    la_canada::LA_CANADA,
    los_gatos_high::SCHOOL,
    los_gatos_high::EAST_WING,
    los_gatos_theatre::THEATRE,
    los_gatos_theatre::SHOPS_NORTH,
    los_gatos_theatre::SHOPS_SOUTH,
    lyndon_plaza::LYNDON_PLAZA,
    opera_house::OPERA_HOUSE,
    opera_house::CORNER_SHOPS,
    park_vista::PARK_VISTA,
    castro_100::EAST_SIDE,
    castro_100::WEST_SIDE,
    castro_200_east::EAST_SIDE,
    castro_200_west::WEST_SIDE,
    castro_300::EAST_SIDE,
    castro_300::WEST_SIDE,
    rankin_block::RANKIN,
    rankin_block::STORES_WEST,
    rankin_block::STORES_EAST,
    rankin_block::OFFICES,
    rankin_block::OLD_FRONTS,
    fretwell_building::FRETWELL,
    fretwell_building::CREAM_STORE,
    fretwell_building::MONTEZUMA,
    old_town::HALL,
    old_town::WING,
    old_town::PAD,
    old_town::PEACH,
    old_town::PINK,
    santa_cruz_avenue::EAST_SIDE,
    santa_cruz_avenue::ARCADE,
    santa_cruz_avenue::NORTH_OF_ELM,
    santa_cruz_avenue::BEAN_CORNER,
    castro_444::CASTRO_444,
    cathedral_basilica::CATHEDRAL,
    tech_museum::TECH_MUSEUM,
    hotel_de_anza::HOTEL_DE_ANZA,
    old_courthouse::OLD_COURTHOUSE,
    ten_almaden::TEN_ALMADEN,
    macquarrie_hall::MACQUARRIE_HALL,
    science_building::SCIENCE_BUILDING,
    campus_village_b::CAMPUS_VILLAGE_B,
    rec_center::REC_CENTER,
    relay_tower::RELAY_TOWER,
    spartan_complex::SPARTAN_COMPLEX,
    clark_hall::CLARK_HALL,
    computer_museum::COMPUTER_MUSEUM,
    convention_center::CONVENTION_CENTER,
    convention_hotels::EAST_HOTEL,
    convention_hotels::WEST_HOTEL,
    convention_wing::CONVENTION_WING,
    duncan_hall::DUNCAN_HALL,
    sweeney_hall::SWEENEY_HALL,
    tank_farm::TANK_FARM,
    west_garage::WEST_GARAGE,
    rosicrucian_museum::MUSEUM,
    rosicrucian_park::HALLS,
    rosicrucian_park::PLANETARIUM,
    santana_row::ROW_SIDE,
    santana_row::SANTANA_ROW,
    santana_row_corner::CORNER,
    santana_row_east::EAST_SIDE,
    santana_row_east::TERRACES,
    santana_row_garage::GARAGE,
    santana_row_hotel::HOTEL,
    santana_row_hotel::ROUND_TOWERS,
    winchester_dome::DOME,
    winchester_house::FRONT,
    winchester_house_wings::WINGS,
    south_garage::SOUTH_GARAGE,
    south_hall::SOUTH_HALL,
    business_tower::BUSINESS_TOWER,
    student_union::STUDENT_UNION,
    campus_village_2::CAMPUS_VILLAGE_2,
    campus_village_c::CAMPUS_VILLAGE_C,
    cannery_tower::TOWER,
    campus_village_a::CAMPUS_VILLAGE_A,
    joe_west_hall::JOE_WEST_HALL,
    dining_commons::DINING_COMMONS,
    washburn_hall::WASHBURN_HALL,
    central_classroom::CENTRAL_CLASSROOM,
    childrens_museum::CHILDRENS_MUSEUM,
    city_center::HOTEL,
    city_center::TOWERS,
    city_center_homes::HOMES,
    wellness_center::WELLNESS_CENTER,
    dwight_bentel::DWIGHT_BENTEL,
    administration::ADMINISTRATION,
    uchida_hall::UCHIDA_HALL,
    moorhead_hall::MOORHEAD_HALL,
    murphy_avenue::WEST_SIDE,
    murphy_avenue::EAST_SIDE,
    murphy_ribbon::RIBBON,
    mountain_view_city_hall::CITY_HALL,
    mountain_view_depot::STATION,
    mountain_view_depot::ADOBE,
    mountain_view_theater::PERFORMING_ARTS,
    stadium::WEST_STAND,
    stadium_field::STADIUM_FIELD,
    stadium_ends::SOUTH_STAND,
    stadium_ends::NORTH_END,
    athletics_center::ATHLETICS_CENTER,
    washington_square_hall::WASHINGTON_SQUARE_HALL,
    old_science_building::OLD_SCIENCE_BUILDING,
    event_center::EVENT_CENTER,
    engineering::ENGINEERING,
    enterprise_way::ENTERPRISE_WAY,
    industrial_studies::INDUSTRIAL_STUDIES,
    music::MUSIC,
    art_building::ART_BUILDING,
    east_buildings::HEALTH_CENTER,
    east_buildings::COGENERATION,
    east_buildings::CORPORATION_YARD,
    east_buildings::STUDENTS_HOUSE,
    east_buildings::SERVICE_BUILDING,
    east_buildings::PLANT_SHED,
    student_union::STUDENT_UNION_WEST,
    sunnyvale_city_hall::CITY_HALL,
    sunnyvale_station::STATION,
    south_campus_garage::SOUTH_CAMPUS_GARAGE,
    gillis_hall::GILLIS_HALL,
    technology_services::TECHNOLOGY_SERVICES,
    spartan_memorial::SPARTAN_MEMORIAL,
    engineering::ENGINEERING_NORTH,
    faculty_offices::FACULTY_OFFICES,
    silver_canopies::SILVER_CANOPIES,
    south_campus::TRAINING_CENTER,
    south_campus::STADIUM_CENTER,
    south_campus::ATHLETIC_BUILDING,
    south_campus::EAST_FIELDHOUSE,
    south_campus::PITCHING_FACILITY,
    south_sheds::PLAZA_SHED,
    south_sheds::ENCLOSURE,
    south_sheds::WASHBURN_SHED,
    trinity_cathedral::TRINITY,
    wind_tunnels::WIND_TUNNELS,
    first_unitarian::UNITARIAN,
    scottish_rite::SCOTTISH_RITE,
    family_justice_center::FAMILY_JUSTICE_CENTER,
    first_church::FIRST_CHURCH,
    st_james_square::POST_OFFICE,
    st_james_square::EAGLES_HALL,
    first_street::HOTEL_MONTGOMERY,
    football_stadium::FOOTBALL_STADIUM,
    football_stadium::WEST_TOWER,
    grant_road_hospital::MAIN,
    grant_road_hospital::TOWER,
    grant_road_hospital::WOMENS_WING,
    hammer_theatre::HAMMER_THEATRE,
    hangar_one::HANGAR_ONE,
    hangar_two::HANGAR_TWO,
    new_century_block::NEW_CENTURY_BLOCK,
    second_street::JOSE_THEATRE,
    security_building::SECURITY_BUILDING,
    soccer_stadium::SOCCER_STADIUM,
    soccer_stadium::SOCCER_FIELD,
    japantown_corner::CORNER,
    japantown_issei::ISSEI,
    japantown_museum::MUSEUM,
    japantown_temple::BETSUIN,
    japantown_temple_halls::HALLS,
    san_pedro_square::SAN_PEDRO_SQUARE,
    san_pedro_towers::NORTH_ALMADEN,
    san_pedro_towers::WEST_SAINT_JAMES,
    san_pedro_market::MARKET,
    san_pedro_market::PERALTA_ADOBE,
    san_pedro_market::FALLON_HOUSE,
    san_pedro_sides::WEST_SIDE,
    san_pedro_sides::EAST_SIDE,
    milpitas_station::STATION,
    milpitas_station::GARAGE,
    great_mall::GREAT_MALL,
    great_mall::CINEMA,
    great_mall::DRIVE_PALMS,
    great_mall::CORNER_PALMS,
    great_mall::WEST_PALMS,
    raised_rail::MILPITAS,
    raised_rail::EAST,
    raised_rail::MIDDLE,
    raised_rail::MAIN,
    raised_rail::MALL,
    raised_rail::WEST,
    miro_towers::MIRO_TOWERS,
    mission_santa_clara::MISSION,
    noyce_building::NOYCE_BUILDING,
    santa_clara_convention::CENTER,
    santa_clara_convention::HOTEL,
    santa_clara_convention::GARAGE,
    santa_clara_freeway::MISSION_TOWERS,
    santa_clara_freeway::SANTA_CLARA_TOWERS,
    santa_clara_freeway::SQUARE,
    santa_clara_freeway::SQUARE_WEST,
    santa_clara_halls::NOBILI,
    santa_clara_halls::OCONNOR,
    santa_clara_halls::ST_JOSEPHS,
    santa_clara_halls::OBSERVATORY,
    santa_clara_palm_drive::GATE,
    santa_clara_palm_drive::VARI,
    santa_clara_palm_drive::CHARNEY,
    santa_clara_palm_drive::LUCAS,
    santa_clara_palm_drive::ADMISSION,
    santa_clara_palm_drive::SCIENCE,
    swig_hall::SWIG_HALL,
    california_theatre::CALIFORNIA_THEATRE,
    ainsley_house::AINSLEY_HOUSE,
    campbell_avenue_north::NORTH_SIDE,
    campbell_avenue_north::GATEWAY,
    campbell_avenue_south::SOUTH_SIDE,
    campbell_cannery::CANNERY,
    campbell_crossing::BANK_CORNER,
    campbell_crossing::NORTH_WEST_CORNER,
    campbell_school::COMMUNITY_CENTER,
    campbell_theatre::HERITAGE_THEATRE,
    campbell_water_tower::CAMPBELL_WATER_TOWER,
    casino_tower::CASINO_TOWER,
    sainte_claire::SAINTE_CLAIRE,
    sainte_claire_building::SAINTE_CLAIRE_BUILDING,
    federal_building::FEDERAL_BUILDING,
    residences_360::RESIDENCES_360,
    ring_garages::SOUTH,
    ring_garages::NORTH,
    ring_neighbors::THEATER,
    ring_neighbors::VISITORS,
    ring_office::EAST,
    ring_office::NORTH,
    ring_office::SOUTH,
    ring_office::WEST,
    the_axis::THE_AXIS,
    the_fay::THE_FAY,
    the_88::THE_88,
    olsen_glass_office::GLASS_OFFICE,
    one_south_market::ONE_SOUTH_MARKET,
    the_grad::THE_GRAD,
    theme_park::TOWERS,
    theme_park::TAN_COASTER,
    theme_park::RED_COASTER,
    theme_park::ORANGE_COASTER,
    theme_park::BROWN_COASTER,
    theme_park::DARK_COASTER,
    theme_park::DROP_TOWER,
    market_60::MARKET_60,
    county_center::COUNTY_CENTER,
    almaden_488::ALMADEN_488,
    south_market_55::SOUTH_MARKET_55,
    santa_clara_160::SANTA_CLARA_160,
    second_street_towers::SOUTH_TOWER,
    second_street_towers::NORTH_TOWER,
    south_market_125::SOUTH_MARKET_125,
    first_street_675::FIRST_STREET_675,
    city_heights::CITY_HEIGHTS,
    market_square::MARKET_SQUARE,
    san_fernando_50::SAN_FERNANDO_50,
    almaden_303::ALMADEN_303,
    main_jail::MAIN_JAIL,
    lick_1375::LICK_1375,
    st_james_monuments::MCKINLEY,
    st_james_monuments::NAGLEE,
    winchester_white_towers::WHITE_TOWERS,
    winchester_white_towers::BLUE_BANDS,
    five_wounds_church::FIVE_WOUNDS_CHURCH,
    heritage_plaza::HERITAGE_PLAZA,
    little_saigon::LITTLE_SAIGON,
    little_saigon::ARCADED_BUILDING,
    little_saigon_shops::SHOPS,
    garden_theater::GARDEN_THEATER,
    lincoln_avenue::EAST_SIDE,
    lincoln_avenue::WEST_SIDE,
    history_park::HISTORY_PARK,
    history_park::LIGHT_TOWER,
    little_saigon_corner::CORNER,
    oakridge::OAKRIDGE,
];

pub struct Landmark {
    pub name: &'static str,
    /// The latitude and longitude its parts are measured from.
    pub at: (f64, f64),
    /// The map buildings it stands in for; none where the map has nothing.
    pub replaces: &'static [Replace],
    /// The box its parts stay in, as its lowest and highest corners in
    /// meters from `at`: [x, y, z], x east, y up, z south.
    pub bounds: [[f64; 3]; 2],
    pub build: fn(&mut Kit),
}

/// A way to pick the map buildings a landmark stands in for.
pub enum Replace {
    /// Those whose outline holds this latitude and longitude.
    Containing(f64, f64),
    /// Those of this name with a corner within the landmark's bounds.
    Named(&'static str),
}

impl Landmark {
    /// Where `at` is, in world meters (x, z).
    fn point(&self) -> bevy::math::DVec2 {
        to_local(self.at.0, self.at.1)
    }

    fn replaces(&self, building: &Building) -> bool {
        let [lo, hi] = self.bounds;
        let near = |p: &bevy::math::DVec2| {
            let d = *p - self.point();
            (lo[0]..=hi[0]).contains(&d.x) && (lo[2]..=hi[2]).contains(&d.y)
        };
        self.replaces.iter().any(|way| match *way {
            Replace::Containing(lat, lon) => inside(
                std::slice::from_ref(&building.footprint),
                to_local(lat, lon),
            ),
            Replace::Named(name) => {
                building.name.as_deref() == Some(name) && building.footprint.iter().any(near)
            }
        })
    }
}

/// Each place's name and where it stands, world meters (x, z): every
/// landmark but the parts of another.
pub fn sights() -> impl Iterator<Item = (&'static str, DVec2)> {
    LANDMARKS
        .iter()
        .filter(|l| !LANDMARKS.iter().any(|whole| part_of(l.name, whole.name)))
        .map(|l| (l.name, l.point()))
}

/// Whether `name` names a part of the landmark called `whole`, as
/// "<whole>, <part>".
fn part_of(name: &str, whole: &str) -> bool {
    name.strip_prefix(whole)
        .is_some_and(|rest| rest.starts_with(", "))
}

/// For each building, whether a landmark stands in for it.
pub fn replaced(buildings: &[Building]) -> Vec<bool> {
    buildings
        .iter()
        .map(|b| LANDMARKS.iter().any(|l| l.replaces(b)))
        .collect()
}

/// Adds the meshes of the landmarks whose point lies in `tile`, relative to
/// the tile's `middle`.
pub fn build(tile: &Tile, middle: DVec3, add: &mut impl FnMut(Part, Geometry)) {
    for landmark in LANDMARKS {
        if !stands_in(landmark, tile) {
            continue;
        }
        let p = landmark.point();
        let corner = corner((tile.tx, tile.tz));
        let height = tile.terrain.sample(p.x - corner.x, p.y - corner.z);
        let ground = Ground {
            grid: tile.terrain.clone(),
            corner,
        };
        let mut kit = Kit::new(DVec3::new(p.x, height, p.y), middle, Some(ground));
        (landmark.build)(&mut kit);
        debug!("{} stands in tile {:?}", landmark.name, (tile.tx, tile.tz));
        let mut body = kit.body.geometry;
        merge(&mut body, kit.signature.geometry);
        add(Part::Building, body);
        add(Part::Detail, kit.fine.geometry);
    }
}

/// Whether a landmark draws in `tile`: its point is there, and so is a map
/// building it stands in for, if it names any.
fn stands_in(landmark: &Landmark, tile: &Tile) -> bool {
    let p = landmark.point();
    tile_of(p.x, p.y) == (tile.tx, tile.tz)
        && (landmark.replaces.is_empty() || tile.buildings.iter().any(|b| landmark.replaces(b)))
}

/// What each landmark declares it stands on, worked out once.
fn declared() -> &'static [Solid] {
    static SOLIDS: OnceLock<Vec<Solid>> = OnceLock::new();
    SOLIDS.get_or_init(|| {
        LANDMARKS
            .iter()
            .map(|landmark| {
                let mut kit = Kit::new(DVec3::ZERO, DVec3::ZERO, None);
                (landmark.build)(&mut kit);
                kit.solids
            })
            .collect()
    })
}

/// What stops the car and the camera in `tile`, in world meters: the
/// outlines of its map buildings but for those a landmark that declares
/// its own ground floor stands in for, and the outlines and posts (with
/// their radius) of the landmarks it draws.
pub fn solids(tile: &Tile) -> (Vec<Vec<DVec2>>, Vec<(DVec2, f64)>) {
    let declared = declared();
    let own = |b: &Building| {
        LANDMARKS
            .iter()
            .zip(declared)
            .any(|(l, s)| !s.outlines.is_empty() && l.replaces(b))
    };
    let mut outlines: Vec<Vec<DVec2>> = tile
        .buildings
        .iter()
        .filter(|b| !own(b))
        .map(|b| b.footprint.clone())
        .collect();
    let mut posts = Vec::new();
    for (landmark, solid) in LANDMARKS.iter().zip(declared) {
        if !stands_in(landmark, tile) {
            continue;
        }
        let p = landmark.point();
        let world = |[x, z]: [f64; 2]| p + DVec2::new(x, z);
        outlines.extend(
            solid
                .outlines
                .iter()
                .map(|o| o.iter().map(|&q| world(q)).collect()),
        );
        posts.extend(solid.posts.iter().map(|&(q, radius)| (world(q), radius)));
    }
    (outlines, posts)
}

/// The doors the landmarks standing in `tile` draw at ground level: each
/// pair's sill middle in world meters, the bearing it faces out toward, its
/// width, m, and what kind of door it is.
#[cfg(test)]
pub fn doors(tile: &Tile) -> Vec<(DVec2, f64, f64, kit::Door)> {
    LANDMARKS
        .iter()
        .filter(|landmark| stands_in(landmark, tile))
        .flat_map(|landmark| {
            let mut kit = Kit::new(DVec3::ZERO, DVec3::ZERO, None);
            (landmark.build)(&mut kit);
            let p = landmark.point();
            [kit.body.doors, kit.fine.doors, kit.signature.doors]
                .into_iter()
                .flatten()
                // Not those up steps, a balcony or a raised terrace: a
                // raised door's steps record their foot.
                .filter(|&([_, y, _], _, _, _)| y < 0.3)
                .map(move |([x, _, z], facing, width, kind)| {
                    (p + DVec2::new(x, z), facing, width, kind)
                })
        })
        .collect()
}

/// Adds `more`'s triangles to `into`, which measure from the same point.
pub(super) fn merge(into: &mut Geometry, more: Geometry) {
    let first = into.vertex_count();
    into.positions.extend(more.positions);
    into.normals.extend(more.normals);
    into.uvs.extend(more.uvs);
    into.colors.extend(more.colors);
    into.indices.extend(more.indices.iter().map(|i| i + first));
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::DVec2;
    use pitstop_map::tile::HeightGrid;

    const HALL: &Landmark = &city_hall::CITY_HALL;
    /// The most triangles a landmark may take, its small parts included.
    const BUDGET: usize = 6_000;

    fn building(name: Option<&str>, middle: DVec2, side: f64) -> Building {
        let h = side / 2.0;
        Building {
            footprint: [(-h, -h), (h, -h), (h, h), (-h, h)]
                .map(|(x, z)| middle + DVec2::new(x, z))
                .to_vec(),
            base_y: 25.0,
            height: 87.0,
            kind: Default::default(),
            name: name.map(String::from),
        }
    }

    /// City Hall's map outline (twice, as the county lists it), a
    /// neighbour, a building of the same name across town and one under a
    /// point another landmark replaces.
    fn street() -> Vec<Building> {
        let hall = HALL.point();
        vec![
            building(Some(HALL.name), hall, 120.0),
            building(Some(HALL.name), hall, 120.0),
            building(None, hall + DVec2::new(100.0, 0.0), 30.0),
            building(Some(HALL.name), hall + DVec2::new(3_000.0, 0.0), 30.0),
            building(None, hall + DVec2::new(0.0, 200.0), 20.0),
        ]
    }

    fn flat(buildings: Vec<Building>) -> Tile {
        let p = HALL.point();
        let (tx, tz) = tile_of(p.x, p.y);
        Tile {
            tx,
            tz,
            terrain: HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![25.0; 4],
            },
            buildings,
            trees: Vec::new(),
            lights: Vec::new(),
            areas: Vec::new(),
            rails: Vec::new(),
        }
    }

    #[test]
    fn replaces_its_buildings_and_no_others() {
        assert_eq!(replaced(&street()), [true, true, false, false, false]);
        let (lat, lon) = pitstop_core::geo::to_latlon(HALL.point() + DVec2::new(1.0, 199.0));
        let other = Landmark {
            replaces: Box::leak(Box::new([Replace::Containing(lat, lon)])),
            ..city_hall::CITY_HALL
        };
        let hits: Vec<bool> = street().iter().map(|b| other.replaces(b)).collect();
        assert_eq!(hits, [false, false, false, false, true]);
    }

    #[test]
    fn each_place_is_listed_once_and_no_part_is() {
        let names: Vec<&str> = sights().map(|(n, _)| n).collect();
        for (k, name) in names.iter().enumerate() {
            assert!(!names[..k].contains(name), "{name} is listed twice");
            assert!(
                names.iter().all(|whole| !part_of(name, whole)),
                "{name} is a part"
            );
        }
        assert!(names.contains(&stadium::WEST_STAND.name));
        for part in [
            &stadium_field::STADIUM_FIELD,
            &stadium_ends::SOUTH_STAND,
            &stadium_ends::NORTH_END,
        ] {
            assert!(!names.contains(&part.name), "{} is a part", part.name);
        }
    }

    #[test]
    fn the_building_code_skips_replaced_buildings_only() {
        let tile = flat(street());
        let draw = |buildings: &[Building]| {
            let mut g = Geometry::new(DVec3::ZERO);
            crate::world::buildings::build(&mut g, buildings, &tile.terrain, DVec3::ZERO);
            g.positions
        };
        let kept: Vec<Building> = street()
            .into_iter()
            .zip(replaced(&tile.buildings))
            .filter(|(_, r)| !r)
            .map(|(b, _)| b)
            .collect();
        assert_eq!(kept.len(), 3);
        assert_eq!(draw(&tile.buildings), draw(&kept));
    }

    #[test]
    fn a_landmark_draws_only_where_the_map_has_its_building() {
        let parts = |tile: &Tile| {
            let mut parts = Vec::new();
            build(
                tile,
                corner((tile.tx, tile.tz)),
                &mut |part, g: Geometry| parts.push((part, g.indices.len())),
            );
            parts
        };
        let drawn = parts(&flat(street()));
        assert_eq!(drawn.len(), 2);
        assert_eq!((drawn[0].0, drawn[1].0), (Part::Building, Part::Detail));
        assert!(drawn.iter().all(|&(_, indices)| indices > 0));
        assert!(parts(&flat(street()[2..].to_vec())).is_empty());
    }

    #[test]
    fn only_a_landmark_that_replaces_nothing_stands_on_empty_ground() {
        let mut tile = flat(Vec::new());
        assert!(!stands_in(HALL, &tile));
        let new = Landmark {
            replaces: &[],
            ..city_hall::CITY_HALL
        };
        assert!(stands_in(&new, &tile));
        tile.tx += 1;
        assert!(!stands_in(&new, &tile));
    }

    #[test]
    fn the_car_stops_at_a_landmarks_own_ground_floor() {
        let tile = flat(street());
        let (outlines, posts) = solids(&tile);
        let hall = HALL.point();
        let mut kit = Kit::new(DVec3::ZERO, DVec3::ZERO, None);
        (HALL.build)(&mut kit);
        let own = kit.solids;
        // The map's two copies of City Hall give way to its own outlines;
        // the other three buildings stay.
        assert_eq!(outlines.len(), 3 + own.outlines.len());
        assert!(!outlines.contains(&tile.buildings[0].footprint));
        assert!(outlines.contains(&tile.buildings[2].footprint));
        let first: Vec<DVec2> = own.outlines[0]
            .iter()
            .map(|&[x, z]| hall + DVec2::new(x, z))
            .collect();
        assert!(outlines.contains(&first));
        assert_eq!(posts.len(), own.posts.len());
        // Where it does not draw, it adds nothing.
        let elsewhere = flat(street()[2..].to_vec());
        assert_eq!(
            solids(&elsewhere),
            (
                elsewhere
                    .buildings
                    .iter()
                    .map(|b| b.footprint.clone())
                    .collect(),
                Vec::new()
            )
        );
    }

    /// Landmarks that have parts too thin to draw, and how many: a list
    /// that may only shrink.
    const DROPPED: &[(&str, usize)] = &[];

    #[test]
    fn no_landmark_has_a_part_too_thin_to_draw() {
        let mut more = Vec::new();
        for landmark in LANDMARKS {
            let mut kit = Kit::new(DVec3::ZERO, DVec3::ZERO, None);
            (landmark.build)(&mut kit);
            let dropped: Vec<&str> = [&kit.body, &kit.fine, &kit.signature]
                .iter()
                .flat_map(|s| s.dropped.iter().map(String::as_str))
                .collect();
            let known = DROPPED
                .iter()
                .find(|(name, _)| *name == landmark.name)
                .map_or(0, |&(_, n)| n);
            if dropped.len() > known {
                more.push(format!(
                    "{}: {} dropped, {known} known:\n  {}",
                    landmark.name,
                    dropped.len(),
                    dropped.join("\n  ")
                ));
            }
        }
        assert!(
            more.is_empty(),
            "parts 5 cm thin or less are not drawn:\n{}",
            more.join("\n")
        );
    }

    #[test]
    fn every_landmark_is_closed_and_keeps_to_its_box_and_budget() {
        for landmark in LANDMARKS {
            let mut kit = Kit::new(DVec3::ZERO, DVec3::ZERO, None);
            (landmark.build)(&mut kit);
            // Small parts may be open, as lettering is.
            kit::tests::closed_and_outward(landmark.name, &kit.body);
            let signature = kit.signature.geometry.indices.len() / 3;
            assert!(
                signature <= kit::SIGNATURE,
                "{}: {signature}",
                landmark.name
            );
            let [lo, hi] = landmark.bounds;
            let mut triangles = 0;
            for shapes in [&kit.body, &kit.fine, &kit.signature] {
                let g = &shapes.geometry;
                triangles += g.indices.len() / 3;
                for p in &g.positions {
                    let fits =
                        (0..3).all(|i| (lo[i] - 1e-3..=hi[i] + 1e-3).contains(&f64::from(p[i])));
                    assert!(fits, "{}: {p:?} is outside {lo:?} to {hi:?}", landmark.name);
                }
            }
            println!("{}: {triangles} triangles", landmark.name);
            assert!(triangles <= BUDGET, "{}: {triangles}", landmark.name);
        }
    }

    /// On the map pack at `PITSTOP_PACK`, every landmark stands in its
    /// tile: one whose point lies across a tile edge from the building it
    /// replaces takes it away and draws nothing in its place, and one whose
    /// `replaces` matches no building by mistake is never drawn.
    /// `PITSTOP_PACK=<pack> cargo test -p pitstop-game
    /// every_landmark_stands -- --ignored`.
    #[test]
    #[ignore = "needs the downtown pack"]
    fn every_landmark_stands_in_its_tile() {
        use crate::world::WorldSource;
        use std::collections::BTreeMap;
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let grounds = crate::world::campus::Grounds::new(pack);
        let mut tiles = BTreeMap::new();
        let mut stranded = Vec::new();
        for landmark in LANDMARKS {
            let p = landmark.point();
            let (tx, tz) = tile_of(p.x, p.y);
            // A landmark's buildings lie within its bounds, well inside the
            // tiles round its point's.
            let near: Vec<(i32, i32)> = (-1..=1)
                .flat_map(|dx| (-1..=1).map(move |dz| (tx + dx, tz + dz)))
                .collect();
            for &(x, z) in &near {
                tiles.entry((x, z)).or_insert_with(|| grounds.tile(x, z));
            }
            let near: Vec<&Tile> = near.iter().filter_map(|k| tiles[k].as_ref()).collect();
            // Outside the pack there is nothing to stand on.
            if !near.is_empty() && !near.iter().any(|t| stands_in(landmark, t)) {
                stranded.push(landmark.name);
            }
        }
        assert!(
            stranded.is_empty(),
            "replace no building in their own tile, so draw nowhere: {stranded:?}"
        );
    }
}
