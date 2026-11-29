//! The town and its districts in S1 (ADR-081): the land wards nearest the core make the town
//! (E1, F1), walls take successive rings of it around the core (I1), and each district seeds at
//! its best ward and grows in turns into neighbouring wards (G2), in dependency order (O1).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::{Cover, Ward, touching};
use crate::geometry::{self, Point};
use crate::identifier::{Identifier, IdentifierKind};
use crate::random::random_stream_for;
use crate::rules::{self, Judgement, Place, Surroundings, Target};
use crate::site::SiteOutput;
use citymap_specification::specification::{Constraint, District, Rule, Specification};

/// The town's area in hectares is `TOWN_AREA_FACTOR_HECTARES × population^TOWN_AREA_EXPONENT`,
/// the scaling law of the density research (ADR-081, E1): 85.7 ha for 10,000 people, 10.1 ha
/// for 500. A pass 1 placeholder until the density questions are decided.
pub const TOWN_AREA_FACTOR_HECTARES: f64 = 0.1194;

/// The exponent of the town-area law; see `TOWN_AREA_FACTOR_HECTARES`.
pub const TOWN_AREA_EXPONENT: f64 = 0.714;

/// How one district was laid out, and why: the explanation of ADR-081, L3.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DistrictLayout {
    /// Derived from the district's identifier in the specification.
    pub identifier: Identifier,
    /// The district's identifier as the specification writes it.
    pub name: String,
    /// The wall whose ring the district lies in, if any.
    pub wall: Option<String>,
    /// The ward the district grew from; `None` when its ring had no ward left.
    pub seed: Option<Identifier>,
    /// The district's wards, sorted by identifier.
    pub wards: Vec<Identifier>,
    /// The area it got, in whole square metres.
    pub area_square_metres: u64,
    /// The area its weight asked for, in whole square metres.
    pub share_square_metres: u64,
    /// Whether it ran out of neighbouring wards and took a ward elsewhere in its ring; such a
    /// cut-off piece then went to a district around it where that district's rules allow.
    pub boxed_in: bool,
    /// Each rule's result, in the order the specification lists them.
    pub rules: Vec<RuleResult>,
}

/// One rule's result for a district: judged on its seed ward, with the share of its wards that
/// meet it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuleResult {
    /// The rule, as a short text such as `near harbour`.
    pub rule: String,
    /// Whether the rule is hard.
    pub hard: bool,
    /// Whether the seed meets it, or why it was not judged.
    pub outcome: Outcome,
    /// The share of the district's wards that meet it, in whole percent.
    pub wards_meeting_percent: u8,
}

/// Whether a rule holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// The rule holds.
    Met,
    /// The rule does not hold.
    Unmet,
    /// The rule could not be judged; the reason says why.
    Skipped(String),
}

/// The town's area for `population` people, in square metres.
pub fn town_area_square_metres(population: u32) -> f64 {
    let hectares = TOWN_AREA_FACTOR_HECTARES
        * citymap_specification::direction::power(f64::from(population), TOWN_AREA_EXPONENT);
    hectares * 10_000.0
}

/// Lays out the town and its districts on `wards`, setting each town ward's `district`.
pub(super) fn lay_out(
    specification: &Specification,
    site: &SiteOutput,
    wards: &mut [Ward],
) -> (Vec<DistrictLayout>, Vec<(String, Vec<usize>)>) {
    let core = site.core.position;
    let town = town_wards(
        wards,
        core,
        town_area_square_metres(specification.settlement.population),
    );
    let neighbours = neighbours(wards);
    let places = places(site, wards, &neighbours);
    let reach = across_rivers(wards, &neighbours);
    let land_heights = land_heights(wards, &places);
    let ties: Vec<u64> = wards
        .iter()
        .map(|ward| {
            random_stream_for(specification.identity.seed, "macro", ward.identifier).next_u64()
        })
        .collect();
    let rings = rings(specification, wards, &town);
    let order = dependency_order(&specification.districts);
    let mut owner: Vec<Option<usize>> = vec![None; wards.len()];
    let mut layouts: BTreeMap<usize, Layout> = BTreeMap::new();
    for ring in &rings {
        let members: Vec<usize> = order
            .iter()
            .copied()
            .filter(|&district| ring.districts.contains(&district))
            .collect();
        let weight: f64 = members
            .iter()
            .map(|&district| specification.districts[district].weight.get())
            .sum();
        let ring_area: f64 = ring.wards.iter().map(|&ward| area(&wards[ward])).sum();
        for &district in &members {
            let share = ring_area * specification.districts[district].weight.get() / weight;
            layouts.insert(district, Layout::new(ring.wall.clone(), share));
        }
        let judge = Judge {
            specification,
            site,
            wards,
            places: &places,
            ties: &ties,
            land_heights,
        };
        grow(&judge, &members, ring, &reach, &mut owner, &mut layouts);
        merge_strays(&judge, &members, &reach, &mut owner, &mut layouts);
    }
    for (ward, district) in owner.iter().enumerate() {
        wards[ward].district =
            district.map(|district| district_identifier(&specification.districts[district]));
    }
    let explanations = order
        .iter()
        .filter(|district| layouts.contains_key(district))
        .map(|&district| explained(specification, site, wards, &places, district, &layouts))
        .collect();
    let wall_rings = rings
        .into_iter()
        .filter_map(|ring| ring.wall.map(|wall| (wall, ring.wards)))
        .collect();
    (explanations, wall_rings)
}

fn district_identifier(district: &District) -> Identifier {
    Identifier::new(IdentifierKind::District, &[], &[&district.identifier])
}

fn area(ward: &Ward) -> f64 {
    ward.shape.area_square_metres()
}

/// The land wards nearest the core, by their sites, until their area reaches `target`; ties
/// go to the identifier.
fn town_wards(wards: &[Ward], core: Point, target: f64) -> Vec<usize> {
    let mut land: Vec<usize> = (0..wards.len())
        .filter(|&ward| wards[ward].cover == Cover::Land)
        .collect();
    land.sort_by_key(|&ward| {
        (
            geometry::squared_centimetres(wards[ward].site, core),
            wards[ward].identifier,
        )
    });
    let mut total = 0.0;
    land.into_iter()
        .take_while(|&ward| {
            let taking = total < target;
            total += area(&wards[ward]);
            taking
        })
        .collect()
}

/// For every ward, the wards it shares a border with, found by a sweep over their bounds.
pub(super) fn neighbours(wards: &[Ward]) -> Vec<Vec<usize>> {
    let west = |ward: &Ward| ward.shape.exterior().iter().map(|point| point.x).min();
    let east = |ward: &Ward| ward.shape.exterior().iter().map(|point| point.x).max();
    let mut by_west: Vec<usize> = (0..wards.len()).collect();
    by_west.sort_by_key(|&ward| west(&wards[ward]));
    let mut found = vec![Vec::new(); wards.len()];
    for (position, &first) in by_west.iter().enumerate() {
        let reach = east(&wards[first]).map(|east| east.steps() + 2);
        for &second in &by_west[position + 1..] {
            let start = west(&wards[second]).map(citymap_specification::units::SignedLength::steps);
            if start > reach {
                break;
            }
            if touching(&wards[first].shape, &wards[second].shape)
                && geometry::shared_border_metres(&wards[first].shape, &wards[second].shape) > 0.0
            {
                found[first].push(second);
                found[second].push(first);
            }
        }
    }
    found
}

/// The lowest and highest heights at the land wards' sites, so the sea floor and the foot of
/// a sea cliff do not count as low ground.
fn land_heights(wards: &[Ward], places: &[Place]) -> (f64, f64) {
    wards
        .iter()
        .zip(places)
        .filter(|(ward, _)| ward.cover == Cover::Land)
        .map(|(_, place)| place.height_metres)
        .fold(None, |range: Option<(f64, f64)>, height| {
            Some(range.map_or((height, height), |(lowest, highest)| {
                (lowest.min(height), highest.max(height))
            }))
        })
        .unwrap_or((0.0, 0.0))
}

/// Every land ward's land neighbours, together with the land wards on the far bank of a river
/// ward it borders, so a district can grow across a river as a town does over its bridges.
pub(super) fn across_rivers(wards: &[Ward], neighbours: &[Vec<usize>]) -> Vec<Vec<usize>> {
    neighbours
        .iter()
        .map(|near| {
            let mut reach: Vec<usize> = near
                .iter()
                .flat_map(|&other| {
                    let beyond: &[usize] = if wards[other].cover == Cover::River {
                        &neighbours[other]
                    } else {
                        &[]
                    };
                    std::iter::once(other).chain(beyond.iter().copied())
                })
                .filter(|&other| wards[other].cover == Cover::Land)
                .collect();
            reach.sort_unstable();
            reach.dedup();
            reach
        })
        .collect()
}

/// What every ward offers a rule: its site, its height and whether it touches water.
fn places(site: &SiteOutput, wards: &[Ward], neighbours: &[Vec<usize>]) -> Vec<Place> {
    wards
        .iter()
        .enumerate()
        .map(|(index, ward)| Place {
            position: ward.site,
            height_metres: site
                .terrain
                .height_at(crate::terrain::Terrain::surface(), ward.site)
                .map_or(0.0, citymap_specification::units::SignedLength::get),
            touches_water: neighbours[index]
                .iter()
                .any(|&other| wards[other].cover != Cover::Land),
        })
        .collect()
}

/// A part of the town that one wall, or no wall, holds, with the districts that belong to it.
struct Ring {
    wall: Option<String>,
    wards: Vec<usize>,
    districts: Vec<usize>,
}

/// The town split into successive rings around the core (ADR-081, I1): the innermost wall
/// first, then each wall around it, then the districts outside every wall. A wall's ring is as
/// big as its own districts' weights ask for; walls side by side take rings in file order.
fn rings(specification: &Specification, wards: &[Ward], town: &[usize]) -> Vec<Ring> {
    let walls = &specification.defences.walls;
    let district_index = |name: &str| {
        specification
            .districts
            .iter()
            .position(|district| district.identifier == name)
    };
    let depth = |wall: &str| -> usize {
        let mut level = 0;
        let mut current = vec![wall.to_string()];
        while !current.is_empty() && level <= walls.len() {
            current = walls
                .iter()
                .filter(|candidate| current.contains(&candidate.identifier))
                .flat_map(|candidate| candidate.encloses.iter())
                .filter(|name| walls.iter().any(|other| &other.identifier == *name))
                .cloned()
                .collect();
            if !current.is_empty() {
                level += 1;
            }
        }
        level
    };
    let mut ordered: Vec<(usize, usize)> = walls
        .iter()
        .enumerate()
        .map(|(index, wall)| (depth(&wall.identifier), index))
        .collect();
    ordered.sort_unstable();
    let mut claimed: Vec<usize> = Vec::new();
    let mut groups: Vec<(Option<String>, Vec<usize>)> = ordered
        .iter()
        .map(|&(_, index)| {
            let wall = &walls[index];
            let own: Vec<usize> = wall
                .encloses
                .iter()
                .filter_map(|name| district_index(name))
                .filter(|district| !claimed.contains(district))
                .collect();
            claimed.extend(&own);
            (Some(wall.identifier.clone()), own)
        })
        .collect();
    let walled: Vec<usize> = groups.iter().flat_map(|(_, own)| own.clone()).collect();
    let outside: Vec<usize> = (0..specification.districts.len())
        .filter(|district| !walled.contains(district))
        .collect();
    if !outside.is_empty() || groups.is_empty() {
        groups.push((None, outside));
    }
    let total_weight: f64 = specification
        .districts
        .iter()
        .map(|district| district.weight.get())
        .sum();
    let town_area: f64 = town.iter().map(|&ward| area(&wards[ward])).sum();
    let mut remaining = town.iter().copied().peekable();
    let last = groups.len() - 1;
    groups
        .into_iter()
        .enumerate()
        .map(|(index, (wall, districts))| {
            let weight: f64 = districts
                .iter()
                .map(|&district| specification.districts[district].weight.get())
                .sum();
            let target = town_area * weight / total_weight;
            let mut taken = Vec::new();
            let mut got = 0.0;
            while let Some(&ward) = remaining.peek() {
                if index != last && got >= target {
                    break;
                }
                got += area(&wards[ward]);
                taken.push(ward);
                remaining.next();
            }
            Ring {
                wall,
                wards: taken,
                districts,
            }
        })
        .collect()
}

/// The districts in an order where each comes after every district its rules point at; ties
/// and cycles keep file order (ADR-081, O1).
pub(super) fn dependency_order(districts: &[District]) -> Vec<usize> {
    let points_at = |district: &District| -> Vec<usize> {
        district
            .constraints
            .iter()
            .filter_map(|constraint| match &constraint.rule {
                Rule::Near { target, .. } | Rule::FarFrom { target, .. } => Some(target),
                _ => None,
            })
            .filter_map(|target| {
                districts
                    .iter()
                    .position(|other| &other.identifier == target)
            })
            .collect()
    };
    let mut placed: Vec<usize> = Vec::new();
    while placed.len() < districts.len() {
        let ready = (0..districts.len()).find(|district| {
            !placed.contains(district)
                && points_at(&districts[*district])
                    .iter()
                    .all(|target| placed.contains(target) || target == district)
        });
        let next = ready.unwrap_or_else(|| {
            (0..districts.len())
                .find(|district| !placed.contains(district))
                .expect("a district is left")
        });
        placed.push(next);
    }
    placed
}

struct Layout {
    wall: Option<String>,
    share: f64,
    wards: Vec<usize>,
    area: f64,
    seed: Option<usize>,
    at_seed: Vec<Judgement>,
    boxed_in: bool,
    stuck: bool,
}

impl Layout {
    fn new(wall: Option<String>, share: f64) -> Layout {
        Layout {
            wall,
            share,
            wards: Vec::new(),
            area: 0.0,
            seed: None,
            at_seed: Vec::new(),
            boxed_in: false,
            stuck: false,
        }
    }
}

struct Judge<'a> {
    specification: &'a Specification,
    site: &'a SiteOutput,
    wards: &'a [Ward],
    places: &'a [Place],
    ties: &'a [u64],
    land_heights: (f64, f64),
}

impl Judge<'_> {
    /// How a ward suits a district: `None` when a hard rule rejects it, else the summed weight
    /// of the soft rules it meets in thousandths, then the ward's own tie-breaking draw.
    fn score(
        &self,
        district: usize,
        ward: usize,
        layouts: &BTreeMap<usize, Layout>,
    ) -> Option<(i64, u64)> {
        let mut total = 0;
        for constraint in &self.specification.districts[district].constraints {
            let judgement = judge_on(self, constraint, ward, layouts);
            match (judgement, constraint.hard) {
                (Judgement::Unmet, true) => return None,
                (Judgement::Met, false) => {
                    total += (constraint.weight.get() * 1000.0).round() as i64;
                }
                _ => {}
            }
        }
        Some((total, self.ties[ward]))
    }
}

fn judge_on(
    judge: &Judge,
    constraint: &Constraint,
    ward: usize,
    layouts: &BTreeMap<usize, Layout>,
) -> Judgement {
    let specification = judge.specification;
    let target =
        |name: &str| -> Option<Target> {
            if let Some(index) = specification
                .districts
                .iter()
                .position(|district| district.identifier == name)
            {
                let layout = layouts.get(&index)?;
                let points: Vec<Point> = layout
                    .wards
                    .iter()
                    .map(|&other| judge.wards[other].site)
                    .collect();
                return (!points.is_empty()).then_some(Target::Points(points));
            }
            if let Some(road) =
                judge.site.roads.iter().find(|road| {
                    road.identifier == Identifier::new(IdentifierKind::Road, &[], &[name])
                })
            {
                return Some(Target::Line(&road.course));
            }
            if let Some(river) = judge.site.rivers.iter().find(|river| {
                river.identifier == Identifier::new(IdentifierKind::River, &[], &[name])
            }) {
                return Some(Target::Line(&river.course));
            }
            pinned_centre(specification, name).map(|centre| Target::Points(vec![centre]))
        };
    let (lowest, highest) = judge.land_heights;
    let surroundings = Surroundings {
        core: judge.site.core.position,
        centre_radius_metres: specification.presets.centre_radius_metres.get(),
        heights: (lowest, highest),
        target: &target,
    };
    rules::judge(&constraint.rule, &judge.places[ward], &surroundings)
}

fn pinned_centre(specification: &Specification, name: &str) -> Option<Point> {
    let landmark = specification
        .landmarks
        .iter()
        .find(|landmark| landmark.identifier == name && landmark.pinned)
        .and_then(|landmark| landmark.resolved.clone());
    let open_space = || {
        specification
            .open_space
            .iter()
            .find(|space| space.identifier == name && space.pinned)
            .and_then(|space| space.resolved.clone())
    };
    let crossing = || {
        specification
            .crossings
            .iter()
            .find(|crossing| crossing.identifier == name && crossing.pinned)
            .and_then(|crossing| crossing.resolved.clone())
    };
    let placement = landmark.or_else(open_space).or_else(crossing)?;
    Some(Point {
        x: citymap_specification::units::SignedLength::new(placement.x.get()).ok()?,
        y: citymap_specification::units::SignedLength::new(placement.y.get()).ok()?,
    })
}

/// Seeds every district of a ring at its best free ward, in order, then lets the district
/// with the smallest filled share take its best free neighbouring ward, until the ring's wards
/// are used up or no district can take one (ADR-081, G2).
fn grow(
    judge: &Judge,
    members: &[usize],
    ring: &Ring,
    neighbours: &[Vec<usize>],
    owner: &mut [Option<usize>],
    layouts: &mut BTreeMap<usize, Layout>,
) {
    let best = |district: usize,
                candidates: &mut dyn Iterator<Item = usize>,
                owner: &[Option<usize>],
                layouts: &BTreeMap<usize, Layout>| {
        candidates
            .filter(|&ward| owner[ward].is_none())
            .filter_map(|ward| {
                judge
                    .score(district, ward, layouts)
                    .map(|score| (score, Reverse(ward)))
            })
            .max()
            .map(|(_, Reverse(ward))| ward)
    };
    for &district in members {
        let seed = best(district, &mut ring.wards.iter().copied(), owner, layouts);
        let Some(layout) = layouts.get_mut(&district) else {
            continue;
        };
        match seed {
            Some(ward) => {
                owner[ward] = Some(district);
                layout.seed = Some(ward);
                layout.wards.push(ward);
                layout.area += area(&judge.wards[ward]);
            }
            None => layout.stuck = true,
        }
        let at_seed: Vec<Judgement> = judge.specification.districts[district]
            .constraints
            .iter()
            .map(|constraint| {
                seed.map_or(Judgement::Unmet, |ward| {
                    judge_on(judge, constraint, ward, layouts)
                })
            })
            .collect();
        if let Some(layout) = layouts.get_mut(&district) {
            layout.at_seed = at_seed;
        }
    }
    loop {
        let next = members
            .iter()
            .copied()
            .filter(|district| layouts.get(district).is_some_and(|layout| !layout.stuck))
            .min_by(|first, second| {
                let fill = |district: &usize| {
                    let layout = &layouts[district];
                    layout.area / layout.share.max(1.0)
                };
                fill(first).total_cmp(&fill(second))
            });
        let Some(district) = next else {
            break;
        };
        let in_ring = |ward: &usize| ring.wards.contains(ward);
        let touching_district: Vec<usize> = layouts[&district]
            .wards
            .iter()
            .flat_map(|&ward| neighbours[ward].iter().copied())
            .filter(in_ring)
            .collect();
        let near = best(district, &mut touching_district.into_iter(), owner, layouts);
        let (ward, boxed) = match near {
            Some(ward) => (Some(ward), false),
            None => (
                best(district, &mut ring.wards.iter().copied(), owner, layouts),
                true,
            ),
        };
        let Some(layout) = layouts.get_mut(&district) else {
            break;
        };
        match ward {
            Some(ward) => {
                owner[ward] = Some(district);
                layout.wards.push(ward);
                layout.area += area(&judge.wards[ward]);
                layout.boxed_in |= boxed;
            }
            None => layout.stuck = true,
        }
    }
}

/// Gives every piece of a district that is cut off from its seed's piece to the district of the
/// same ring it shares the longest border with, ties to the earlier district in the file, when
/// that district's hard rules allow every ward of the piece; a piece no district may take stays
/// (ADR-081, Jeffrey at stage 6). A river crossing counts as connected.
fn merge_strays(
    judge: &Judge,
    members: &[usize],
    neighbours: &[Vec<usize>],
    owner: &mut [Option<usize>],
    layouts: &mut BTreeMap<usize, Layout>,
) {
    loop {
        let found = members.iter().find_map(|&from| {
            pieces(from, &layouts[&from], neighbours, owner)
                .into_iter()
                .skip(1)
                .find_map(|piece| {
                    taker(judge, &piece, from, members, neighbours, owner, layouts)
                        .map(|to| (piece, from, to))
                })
        });
        let Some((piece, from, to)) = found else {
            break;
        };
        let moved: f64 = piece.iter().map(|&ward| area(&judge.wards[ward])).sum();
        for &ward in &piece {
            owner[ward] = Some(to);
        }
        if let Some(layout) = layouts.get_mut(&from) {
            layout.wards.retain(|ward| !piece.contains(ward));
            layout.area -= moved;
        }
        if let Some(layout) = layouts.get_mut(&to) {
            layout.wards.extend(&piece);
            layout.area += moved;
        }
    }
}

/// The connected pieces of a district's wards, the piece holding its seed first.
fn pieces(
    district: usize,
    layout: &Layout,
    neighbours: &[Vec<usize>],
    owner: &[Option<usize>],
) -> Vec<Vec<usize>> {
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for start in layout.seed.into_iter().chain(layout.wards.iter().copied()) {
        if !seen.insert(start) {
            continue;
        }
        let mut piece = vec![start];
        let mut next = 0;
        while let Some(&ward) = piece.get(next) {
            next += 1;
            for &other in &neighbours[ward] {
                if owner[other] == Some(district) && seen.insert(other) {
                    piece.push(other);
                }
            }
        }
        found.push(piece);
    }
    found
}

/// The district of the ring that takes a stray piece, if any may.
fn taker(
    judge: &Judge,
    piece: &[usize],
    from: usize,
    members: &[usize],
    neighbours: &[Vec<usize>],
    owner: &[Option<usize>],
    layouts: &BTreeMap<usize, Layout>,
) -> Option<usize> {
    let mut borders: BTreeMap<usize, f64> = BTreeMap::new();
    for &ward in piece {
        for &other in &neighbours[ward] {
            if let Some(district) = owner[other].filter(|&district| district != from) {
                *borders.entry(district).or_default() += geometry::shared_border_metres(
                    &judge.wards[ward].shape,
                    &judge.wards[other].shape,
                );
            }
        }
    }
    let position = |district: usize| members.iter().position(|&member| member == district);
    borders
        .into_iter()
        .filter(|&(district, _)| position(district).is_some())
        .filter(|&(district, _)| {
            piece
                .iter()
                .all(|&ward| judge.score(district, ward, layouts).is_some())
        })
        .max_by(|first, second| {
            first
                .1
                .total_cmp(&second.1)
                .then_with(|| position(second.0).cmp(&position(first.0)))
        })
        .map(|(district, _)| district)
}

fn explained(
    specification: &Specification,
    site: &SiteOutput,
    wards: &[Ward],
    places: &[Place],
    district: usize,
    layouts: &BTreeMap<usize, Layout>,
) -> DistrictLayout {
    let layout = &layouts[&district];
    let entry = &specification.districts[district];
    let ties = vec![0; wards.len()];
    let judge = Judge {
        specification,
        site,
        wards,
        places,
        ties: &ties,
        land_heights: land_heights(wards, places),
    };
    let rules = entry
        .constraints
        .iter()
        .zip(&layout.at_seed)
        .map(|(constraint, at_seed)| {
            let on = |ward: usize| judge_on(&judge, constraint, ward, layouts);
            let outcome = match at_seed {
                Judgement::Met => Outcome::Met,
                Judgement::Unmet => Outcome::Unmet,
                Judgement::Skipped(reason) => Outcome::Skipped(reason.clone()),
            };
            let meeting = layout
                .wards
                .iter()
                .filter(|&&ward| on(ward) == Judgement::Met)
                .count();
            let percent = (meeting * 100).checked_div(layout.wards.len()).unwrap_or(0);
            RuleResult {
                rule: describe(&constraint.rule),
                hard: constraint.hard,
                outcome,
                wards_meeting_percent: u8::try_from(percent).unwrap_or(100),
            }
        })
        .collect();
    let mut identifiers: Vec<Identifier> = layout
        .wards
        .iter()
        .map(|&ward| wards[ward].identifier)
        .collect();
    identifiers.sort();
    DistrictLayout {
        identifier: district_identifier(entry),
        name: entry.identifier.clone(),
        wall: layout.wall.clone(),
        seed: layout.seed.map(|ward| wards[ward].identifier),
        wards: identifiers,
        area_square_metres: layout.area.round() as u64,
        share_square_metres: layout.share.round() as u64,
        boxed_in: layout.boxed_in,
        rules,
    }
}

fn describe(rule: &Rule) -> String {
    match rule {
        Rule::CompassRegion {
            region,
            width_degrees,
        } => {
            format!(
                "compass_region {}{}",
                bearing_text(*region),
                width_text(*width_degrees)
            )
        }
        Rule::NotInCompassRegion {
            region,
            width_degrees,
        } => {
            format!(
                "not_in_compass_region {}{}",
                bearing_text(*region),
                width_text(*width_degrees)
            )
        }
        Rule::Near {
            target,
            within_metres,
        } => format!("near {target} within {} m", within_metres.get()),
        Rule::FarFrom {
            target,
            beyond_metres,
        } => format!("far_from {target} beyond {} m", beyond_metres.get()),
        Rule::OnWater => "on_water".to_string(),
        Rule::AwayFromWater => "away_from_water".to_string(),
        Rule::OnHighGround => "on_high_ground".to_string(),
        Rule::OnLowGround => "on_low_ground".to_string(),
        Rule::InsideWalls { target } => format!("inside_walls {target}"),
        Rule::OutsideWalls { target } => format!("outside_walls {target}"),
        Rule::InDistrict { target } => format!("in_district {target}"),
        Rule::NotInDistrict { target } => format!("not_in_district {target}"),
        Rule::MinSpacing { metres } => format!("min_spacing {} m", metres.get()),
    }
}

fn bearing_text(bearing: citymap_specification::specification::Bearing) -> String {
    match bearing {
        citymap_specification::specification::Bearing::Degrees(degrees) => format!("{degrees}°"),
        citymap_specification::specification::Bearing::Word(word) => word.name().to_string(),
    }
}

fn width_text(width: Option<u16>) -> String {
    width
        .map(|width| format!(" width {width}°"))
        .unwrap_or_default()
}
