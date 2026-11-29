//! The walls and gates of S1 (ADR-081, H, J, K): each wall is the outline of the land wards of
//! its ring and the rings of the walls inside it; the outline closes over a river as wide as the
//! widest river, so a wall crosses a river that runs through its area (Jeffrey in slice c). The
//! water side is left out when its `along_water` is open, and a gate stands wherever a road
//! crosses a wall.

use serde::Serialize;

use super::{Cover, Ward};
use crate::geometry::{self, Area, Point, Polygon, Polyline};
use crate::identifier::{Identifier, IdentifierKind};
use crate::site::SiteOutput;
use citymap_specification::specification::{
    AlongWater, Gate, GateKind, Road, Specification, Wall, WallKind,
};

/// One wall: the outline of the land wards of its area.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WallLayout {
    /// Derived from the wall's identifier in the specification.
    pub identifier: Identifier,
    /// The wall's identifier in the specification.
    pub name: String,
    /// What the wall is built of, copied from the specification.
    pub kind: WallKind,
    /// The stretches that stand: closed rings, or open pieces where the water side is left out.
    /// Where two walls' areas touch, both hold the shared stretch; the renderer draws it once in
    /// the stronger style (ADR-063).
    pub lines: Vec<Polyline>,
}

/// One gate: a place where a road crosses a wall.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GateLayout {
    /// Derived from `name`.
    pub identifier: Identifier,
    /// A listed gate's identifier, or `<road>.<wall>`, with `.<n>` counted from 1 along the
    /// road from its first end when the road crosses the wall more than once (ADR-081, J1).
    pub name: String,
    /// The wall the gate is in.
    pub wall: Identifier,
    /// The road that passes through.
    pub road: Identifier,
    /// Where the road crosses the wall's line.
    pub position: Point,
}

/// A listed road gate that the walls and roads give no place to: a generation failure, exit
/// code 3 (ADR-064).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GateFailure {
    /// The road never crosses the wall.
    NoCrossing {
        /// The listed gate.
        gate: String,
        /// Its road.
        road: String,
        /// Its wall.
        wall: String,
    },
    /// Another listed gate already took the crossing this gate picks.
    SameCrossing {
        /// The listed gate left without a place.
        gate: String,
        /// The listed gate that took the crossing first, in file order.
        taken_by: String,
    },
    /// The road crosses the wall more than once and the gate names no `end` to pick one.
    SeveralCrossings {
        /// The listed gate.
        gate: String,
        /// Its road.
        road: String,
        /// Its wall.
        wall: String,
        /// How often the road crosses the wall.
        count: usize,
    },
    /// The gate's wall is razed, and a razed wall has no gates (Jeffrey in slice c).
    RazedWall {
        /// The listed gate.
        gate: String,
        /// Its wall.
        wall: String,
    },
}

/// The walls, gates and gate failures of the town.
pub(super) struct Defences {
    pub(super) walls: Vec<WallLayout>,
    pub(super) gates: Vec<GateLayout>,
    pub(super) failures: Vec<GateFailure>,
}

/// Lays out every wall from `wall_rings`, the town wards each wall's own ring took, then a gate
/// wherever a road crosses a wall.
pub(super) fn lay_out(
    specification: &Specification,
    site: &SiteOutput,
    wards: &[Ward],
    wall_rings: &[(String, Vec<usize>)],
) -> Defences {
    let water: Vec<&Polygon> = wards
        .iter()
        .filter(|ward| ward.cover != Cover::Land)
        .map(|ward| &ward.shape)
        .collect();
    let water = Area::from_polygons(&water);
    let rivers = site.rivers.iter().fold(Area::empty(), |rivers, river| {
        rivers.union(&Area::widened(&river.course, river.width_metres.get()))
    });
    let widest_river = site
        .rivers
        .iter()
        .map(|river| river.width_metres.get())
        .fold(0.0, f64::max);
    let walls: Vec<WallLayout> = specification
        .defences
        .walls
        .iter()
        .map(|wall| {
            let shapes: Vec<&Polygon> = area_wards(specification, wall, wall_rings)
                .into_iter()
                .map(|ward| &wards[ward].shape)
                .collect();
            let rings = Area::from_polygons(&shapes).straight_across(
                &geometry::outline(&shapes, widest_river),
                &rivers,
                &water,
            );
            let lines = match wall.along_water {
                AlongWater::Wall => rings,
                AlongWater::Open => water.parts_outside(&rings),
            };
            WallLayout {
                identifier: Identifier::new(IdentifierKind::Wall, &[], &[&wall.identifier]),
                name: wall.identifier.clone(),
                kind: wall.kind,
                lines,
            }
        })
        .collect();
    let mut gates = Vec::new();
    let mut failures: Vec<GateFailure> = specification
        .defences
        .gates
        .iter()
        .filter(|gate| {
            walls
                .iter()
                .any(|wall| wall.name == gate.wall && wall.kind == WallKind::Razed)
        })
        .map(|gate| GateFailure::RazedWall {
            gate: gate.identifier.clone(),
            wall: gate.wall.clone(),
        })
        .collect();
    for layout in walls.iter().filter(|wall| wall.kind != WallKind::Razed) {
        for (road, course) in specification.roads.iter().filter_map(|road| {
            let identifier = Identifier::new(IdentifierKind::Road, &[], &[&road.identifier]);
            site.roads
                .iter()
                .find(|course| course.identifier == identifier)
                .map(|course| (road, course))
        }) {
            let crossings = geometry::crossings_with(&course.course, &layout.lines);
            let names = gate_names(
                &specification.defences.gates,
                road,
                &layout.name,
                crossings.len(),
                &mut failures,
            );
            for (position, name) in crossings.into_iter().zip(names) {
                gates.push(GateLayout {
                    identifier: Identifier::new(IdentifierKind::Gate, &[], &[&name]),
                    name,
                    wall: layout.identifier,
                    road: course.identifier,
                    position,
                });
            }
        }
    }
    let gates = gates
        .iter()
        .filter(|gate| !shared_with_outer_wall(specification, &walls, &gates, gate))
        .cloned()
        .collect();
    Defences {
        walls,
        gates,
        failures,
    }
}

/// The wards of `wall`'s own ring and of the rings of every wall inside it.
fn area_wards(
    specification: &Specification,
    wall: &Wall,
    wall_rings: &[(String, Vec<usize>)],
) -> Vec<usize> {
    let inside = walls_inside(specification, &wall.identifier);
    wall_rings
        .iter()
        .filter(|(name, _)| inside.contains(name))
        .flat_map(|(_, wards)| wards.iter().copied())
        .collect()
}

/// `wall` and every wall it encloses, directly or through another wall.
fn walls_inside(specification: &Specification, wall: &str) -> Vec<String> {
    let walls = &specification.defences.walls;
    let mut inside = vec![wall.to_string()];
    let mut next = 0;
    while let Some(current) = inside.get(next).cloned() {
        next += 1;
        let enclosed = walls
            .iter()
            .filter(|candidate| candidate.identifier == current)
            .flat_map(|candidate| candidate.encloses.iter())
            .filter(|name| walls.iter().any(|other| &other.identifier == *name));
        for name in enclosed {
            if !inside.contains(name) {
                inside.push(name.clone());
            }
        }
    }
    inside
}

/// Whether `gate` stands where a wall enclosing its own wall has a gate on the same road: the
/// two walls share that stretch, and the outer wall owns the one opening (Jeffrey in slice c,
/// after ADR-063).
fn shared_with_outer_wall(
    specification: &Specification,
    walls: &[WallLayout],
    gates: &[GateLayout],
    gate: &GateLayout,
) -> bool {
    let name_of = |identifier: Identifier| {
        walls
            .iter()
            .find(|wall| wall.identifier == identifier)
            .map(|wall| wall.name.as_str())
    };
    let Some(own_wall) = name_of(gate.wall) else {
        return false;
    };
    gates.iter().any(|other| {
        other.wall != gate.wall
            && other.road == gate.road
            && geometry::squared_centimetres(other.position, gate.position) <= 4
            && name_of(other.wall).is_some_and(|outer| {
                walls_inside(specification, outer)
                    .iter()
                    .any(|inner| inner == own_wall)
            })
    })
}

/// The name of each of the `count` places where `road` crosses `wall`, in order along the road:
/// the listed road gate that picks it, else `<road>.<wall>` with `.<n>` when there are several.
/// A listed gate the crossings cannot place goes to `failures`.
fn gate_names(
    gates: &[Gate],
    road: &Road,
    wall: &str,
    count: usize,
    failures: &mut Vec<GateFailure>,
) -> Vec<String> {
    let mut listed: Vec<Option<String>> = vec![None; count];
    let mut names: Vec<String> = (1..=count)
        .map(|number| {
            if count == 1 {
                format!("{}.{wall}", road.identifier)
            } else {
                format!("{}.{wall}.{number}", road.identifier)
            }
        })
        .collect();
    for gate in gates.iter().filter(|gate| gate.wall == wall) {
        let GateKind::RoadGate {
            road: gate_road,
            end,
        } = &gate.kind
        else {
            continue;
        };
        if *gate_road != road.identifier {
            continue;
        }
        let chosen = match (end, count) {
            (_, 0) => {
                failures.push(GateFailure::NoCrossing {
                    gate: gate.identifier.clone(),
                    road: road.identifier.clone(),
                    wall: wall.to_string(),
                });
                continue;
            }
            (Some(end), _) if *end == road.ends[0] => 0,
            (Some(_), _) => count - 1,
            (None, 1) => 0,
            (None, _) => {
                failures.push(GateFailure::SeveralCrossings {
                    gate: gate.identifier.clone(),
                    road: road.identifier.clone(),
                    wall: wall.to_string(),
                    count,
                });
                continue;
            }
        };
        if let Some(taken_by) = &listed[chosen] {
            failures.push(GateFailure::SameCrossing {
                gate: gate.identifier.clone(),
                taken_by: taken_by.clone(),
            });
            continue;
        }
        listed[chosen] = Some(gate.identifier.clone());
        names[chosen].clone_from(&gate.identifier);
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;
    use citymap_specification::specification::{
        CompassRegion, Importance, RiverCrossingKind, RoadEnd,
    };

    fn high_road() -> Road {
        Road {
            identifier: "high_road".to_string(),
            ends: [
                RoadEnd::Region(CompassRegion::West),
                RoadEnd::Region(CompassRegion::East),
            ],
            importance: Importance::Major,
            river_crossing: RiverCrossingKind::Bridge,
        }
    }

    fn road_gate(identifier: &str, end: Option<RoadEnd>) -> Gate {
        Gate {
            kind: GateKind::RoadGate {
                road: "high_road".to_string(),
                end,
            },
            identifier: identifier.to_string(),
            wall: "town_wall".to_string(),
        }
    }

    #[test]
    fn a_listed_gate_on_a_wall_its_road_never_crosses_fails() {
        let mut failures = Vec::new();
        let names = gate_names(
            &[road_gate("lost_gate", None)],
            &high_road(),
            "town_wall",
            0,
            &mut failures,
        );
        assert_eq!(names, Vec::<String>::new());
        assert_eq!(
            failures,
            vec![GateFailure::NoCrossing {
                gate: "lost_gate".to_string(),
                road: "high_road".to_string(),
                wall: "town_wall".to_string(),
            }]
        );
    }

    #[test]
    fn a_second_listed_gate_on_the_same_crossing_fails() {
        let mut failures = Vec::new();
        let names = gate_names(
            &[
                road_gate("west_gate", Some(RoadEnd::Region(CompassRegion::West))),
                road_gate("east_gate", Some(RoadEnd::Region(CompassRegion::East))),
            ],
            &high_road(),
            "town_wall",
            1,
            &mut failures,
        );
        assert_eq!(names, ["west_gate"]);
        assert_eq!(
            failures,
            vec![GateFailure::SameCrossing {
                gate: "east_gate".to_string(),
                taken_by: "west_gate".to_string(),
            }]
        );
    }

    #[test]
    fn a_road_crossing_once_names_its_gate_after_road_and_wall() {
        let mut failures = Vec::new();
        let names = gate_names(&[], &high_road(), "town_wall", 1, &mut failures);
        assert_eq!(names, ["high_road.town_wall"]);
        assert_eq!(failures, Vec::new());
    }

    #[test]
    fn a_listed_gate_on_another_wall_or_road_names_nothing_here() {
        let mut other_wall = road_gate("other_gate", None);
        other_wall.wall = "keep_wall".to_string();
        let mut failures = Vec::new();
        let names = gate_names(&[other_wall], &high_road(), "town_wall", 1, &mut failures);
        assert_eq!(names, ["high_road.town_wall"]);
        assert_eq!(failures, Vec::new());
    }
}
