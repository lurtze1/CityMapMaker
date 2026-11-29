//! Golden test of stage S1: the wards of a crowded specification, with its picture. Windows
//! only, the reference platform (ARCHITECTURE.md §8, ADR-020).

#![cfg(windows)]

use std::fs;

use citymap_command_line::yaml;
use citymap_core::{layout, model, site};
use citymap_render::{Style, render_png};
use citymap_specification::specification::Specification;

const PICTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../output/golden");

/// A bay, a river into it and a river across the site, a cliff, a pin near a cell corner, two
/// pins in one cell, a pin in the sea and a pin on a river; five districts behind nested walls
/// with a hard rule, rules pointing at a district, a pinned and an unpinned landmark, high
/// ground and compass slices; a river through the walls, a harbour wall open to the water with
/// a separate ring, a listed gate with an end and a postern (ADR-081).
const WARDHOLM: &str = "\
schema: 1
identity:
  name: Wardholm
  seed: 3
settlement:
  population: 4000
site:
  extent_metres: 1200
  terrain:
    coast: { bearing_degrees: south_east, shape: bay, distance_fraction: 0.5, width_metres: 500 }
    cliffs:
      - { bearing_degrees: south_west, height_metres: 15, distance_metres: 350 }
  water:
    rivers:
      - { identifier: wend, from: north, to: south_east, width_metres: 30 }
      - { identifier: lisk, from: west, to: north_east, width_metres: 12 }
districts:
  - identifier: quay
    name: The Quay
    function: harbour
    weight: 1
    constraints:
      - { rule: on_water, hard: true }
  - identifier: old_town
    name: Old Town
    function: residential
    weight: 2
    constraints:
      - { rule: near, target: quay, within_metres: 200 }
      - { rule: near, target: keep }
  - identifier: high_terrace
    name: High Terrace
    function: residential
    wealth: rich
    weight: 1
    constraints:
      - { rule: on_high_ground }
      - { rule: compass_region, region: north }
  - identifier: chapel_close
    name: Chapel Close
    function: religious_precinct
    weight: 1
    constraints:
      - { rule: near, target: old_chapel }
  - identifier: west_fields
    name: West Fields
    function: residential
    weight: 2
    constraints:
      - { rule: compass_region, region: west, width_degrees: 90 }
      - { rule: away_from_water, weight: 2 }
defences:
  walls:
    - { identifier: town_wall, kind: stone, encloses: [old_town, high_terrace, chapel_close, harbour_wall] }
    - { identifier: harbour_wall, kind: palisade, encloses: [quay], along_water: open, separate_ring: true }
  gates:
    - { kind: road_gate, identifier: west_gate, wall: town_wall, road: high_road, end: west }
    - { kind: postern, identifier: quay_postern, wall: harbour_wall, bearing_degrees: south }
landmarks:
  - identifier: corner_tower
    name: Corner Tower
    function: military
    importance: major
    resolved: { x: 300.01, y: 599.99, rotation_degrees: 0, width_metres: 20, depth_metres: 20 }
    pinned: true
  - identifier: keep
    name: Keep
    function: military
    importance: major
    resolved: { x: 420, y: 820, rotation_degrees: 0, width_metres: 30, depth_metres: 30 }
    pinned: true
  - identifier: well
    name: Well
    function: utility
    importance: minor
    resolved: { x: 470, y: 870, rotation_degrees: 0, width_metres: 5, depth_metres: 5 }
    pinned: true
  - identifier: old_chapel
    name: Old Chapel
    function: religious
    importance: minor
  - identifier: beacon
    name: Beacon
    function: utility
    importance: minor
    resolved: { x: 1150, y: 60, rotation_degrees: 0, width_metres: 5, depth_metres: 5 }
    pinned: true
open_space:
  - identifier: mill_green
    kind: green
    resolved: { x: 600, y: 1000, rotation_degrees: 0, width_metres: 40, depth_metres: 40 }
    pinned: true
roads:
  - { identifier: high_road, ends: [west, east], importance: major }
presets:
  era: early_medieval
  height_grid_points_per_side: 512
";

#[test]
fn wardholm_layout_output() {
    let specification: Specification =
        yaml::from_text(WARDHOLM).expect("the test specification is valid");
    fs::create_dir_all(PICTURES).expect("the output folder can be made");
    let city = model::generate(&specification);
    let shaded = render_png(&city, &Style::default()).expect("the map renders");
    fs::write(format!("{PICTURES}/wardholm-layout.png"), shaded).expect("the picture is written");
    let plain = Style {
        district_shading: false,
        ..Style::default()
    };
    let unshaded = render_png(&city, &plain).expect("the map renders");
    fs::write(format!("{PICTURES}/wardholm-layout-unshaded.png"), unshaded)
        .expect("the picture is written");
    let site = site::run(&specification);
    insta::assert_json_snapshot!(layout::run(&specification, &site));
}
