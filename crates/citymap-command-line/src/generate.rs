//! The `generate` command: specification file in, map files out (REQUIREMENTS.md F17).

use std::fs;
use std::path::{Path, PathBuf};

use citymap_core::identifier::{Identifier, IdentifierKind};
use citymap_core::layout::{DistrictLayout, GateFailure, Outcome};
use citymap_core::model::{self, CityModel};
use citymap_core::town_core::CoreNotice;
use citymap_render::{Style, render_png, render_svg};
use citymap_specification::specification::{GateKind, RoadEnd, Seed, Specification};

use crate::CommandLineError;
use crate::arguments::GenerateArguments;
use crate::validate::{ValidSpecification, read_valid};

/// Reads the specification, generates the city and writes its SVG map, and with `--png` its
/// PNG, to the output folder as `<specification file name>-seed-<seed>.svg` and `.png`;
/// returns the paths written and the notices to show.
///
/// # Errors
///
/// `Reading` or `Writing` for a file problem, `InvalidSpecification` or `BrokenRules` for a
/// bad specification,
/// `Rendering` when the PNG cannot be drawn.
///
/// # Panics
///
/// Never: a path that could be read as a file has a file name.
pub fn generate(arguments: &GenerateArguments) -> Result<Generated, CommandLineError> {
    let path = &arguments.specification;
    let ValidSpecification {
        mut specification,
        warnings,
    } = read_valid(path)?;
    if let Some(seed) = arguments.seed {
        specification.identity.seed = Seed::new(seed);
    }
    let model = model::generate(&specification);
    let style = Style::default();
    let name = path
        .file_stem()
        .expect("a path that could be read as a file has a file name")
        .to_string_lossy();
    let stem = format!("{name}-seed-{}", specification.identity.seed.value());
    let output = &arguments.output;
    fs::create_dir_all(output).map_err(|error| CommandLineError::Writing {
        path: output.clone(),
        message: error.to_string(),
    })?;
    let mut files = vec![(
        output.join(format!("{stem}.svg")),
        render_svg(&model, &style).into_bytes(),
    )];
    if arguments.png {
        let png =
            render_png(&model, &style).map_err(|source| CommandLineError::Rendering { source })?;
        files.push((output.join(format!("{stem}.png")), png));
    }
    let files = files
        .into_iter()
        .map(|(file, bytes)| write(&file, &bytes))
        .collect::<Result<Vec<PathBuf>, CommandLineError>>()?;
    let notices = model
        .site
        .core
        .notice
        .iter()
        .map(core_notice)
        .chain(model.site.zero_length_roads.iter().map(|road| {
            format!("road `{road}` has length zero: the town core lies on its own edge stretch")
        }))
        .chain(roads_to_places(&specification))
        .collect();
    let (district_warnings, district_failures) = district_messages(&model.layout.districts);
    Ok(Generated {
        files,
        notices,
        warnings: warnings
            .into_iter()
            .chain(district_warnings)
            .chain(defence_warnings(&specification, &model))
            .collect(),
        failures: district_failures
            .into_iter()
            .chain(model.layout.gate_failures.iter().map(gate_failure))
            .collect(),
    })
}

/// The warnings and the constraint failures of S1's districts (ADR-059, ADR-081): an unmet or
/// unjudged soft rule and a boxed-in district are warnings; an unmet hard rule and a district
/// without a ward are failures, exit code 3 (REQUIREMENTS.md F20).
fn district_messages(districts: &[DistrictLayout]) -> (Vec<String>, Vec<String>) {
    let mut warnings = Vec::new();
    let mut failures = Vec::new();
    for district in districts {
        let name = &district.name;
        if district.seed.is_none() {
            failures.push(format!(
                "district `{name}` got no ward: its ring of the town had none left"
            ));
        }
        if district.boxed_in {
            warnings.push(format!(
                "district `{name}` ran out of neighbouring wards before reaching its share; the \
                 wards it took elsewhere went to the districts around them where their rules allow"
            ));
        }
        for result in &district.rules {
            let rule = &result.rule;
            match (&result.outcome, result.hard) {
                (Outcome::Met, _) => {}
                (Outcome::Unmet, true) => failures.push(format!(
                    "district `{name}`: no ward of its ring meets the hard rule `{rule}`"
                )),
                (Outcome::Unmet, false) => warnings.push(format!(
                    "district `{name}`: the soft rule `{rule}` is not met where it was placed"
                )),
                (Outcome::Skipped(reason), _) => {
                    warnings.push(format!(
                        "district `{name}`: the rule `{rule}` was not judged: {reason}"
                    ));
                }
            }
        }
    }
    (warnings, failures)
}

/// What `generate` did: the files it wrote, and the notices and warnings to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Generated {
    /// Every file written, the SVG first.
    pub files: Vec<PathBuf>,
    /// Remarks about the result that are no error, one sentence each.
    pub notices: Vec<String>,
    /// Remarks about the specification that may point to a mistake, such as a misspelt label,
    /// and soft rules the map does not meet.
    pub warnings: Vec<String>,
    /// Hard rules the map does not meet; the map is still written, and the program exits with
    /// code 3 (REQUIREMENTS.md F20).
    pub failures: Vec<String>,
}

/// The defences of the specification that pass 1 of S1 does not place yet: a separate ring's
/// gap, posterns, water gates, the citadel, and road gates on a road without a course (ADR-081,
/// H3 and K1).
fn defence_warnings<'a>(
    specification: &'a Specification,
    model: &'a CityModel,
) -> impl Iterator<Item = String> + 'a {
    let defences = &specification.defences;
    let rings = defences
        .walls
        .iter()
        .filter(|wall| wall.separate_ring)
        .map(|wall| {
            format!(
                "wall `{}` keeps a separate ring: the gap is not drawn yet, it shares the outer \
                 wall's line",
                wall.identifier
            )
        });
    let gates = defences.gates.iter().filter_map(|gate| {
        let kind = match &gate.kind {
            GateKind::RoadGate { road, .. } => {
                let course = Identifier::new(IdentifierKind::Road, &[], &[road]);
                let laid = model
                    .site
                    .roads
                    .iter()
                    .any(|laid| laid.identifier == course);
                return (!laid).then(|| {
                    format!(
                        "gate `{}` is not placed yet: its road `{road}` has no course yet",
                        gate.identifier
                    )
                });
            }
            GateKind::Postern { .. } => "postern",
            GateKind::WaterGate { .. } => "water gate",
        };
        Some(format!(
            "{kind} `{}` is not placed yet: only road gates are",
            gate.identifier
        ))
    });
    let citadel = defences.citadel.iter().map(|citadel| {
        format!(
            "citadel `{}` is not placed yet: only walls and road gates are",
            citadel.identifier
        )
    });
    rings.chain(gates).chain(citadel)
}

/// A listed road gate the map gives no place to, a generation failure (ADR-064).
fn gate_failure(failure: &GateFailure) -> String {
    match failure {
        GateFailure::NoCrossing { gate, road, wall } => {
            format!("gate `{gate}`: road `{road}` never crosses wall `{wall}`")
        }
        GateFailure::RazedWall { gate, wall } => {
            format!("gate `{gate}`: wall `{wall}` is razed, and a razed wall has no gates")
        }
        GateFailure::SameCrossing { gate, taken_by } => {
            format!("gate `{gate}` picks the same crossing as gate `{taken_by}`")
        }
        GateFailure::SeveralCrossings {
            gate,
            road,
            wall,
            count,
        } => format!(
            "gate `{gate}`: road `{road}` crosses wall `{wall}` {count} times; give the gate \
             an `end` to pick one"
        ),
    }
}

fn roads_to_places(specification: &Specification) -> impl Iterator<Item = String> + '_ {
    specification.roads.iter().filter_map(|road| {
        road.ends.iter().find_map(|end| match end {
            RoadEnd::Place(place) => Some(format!(
                "road `{}` ends at the pinned landmark or open space `{place}`; S0 lays out such \
                 roads from milestone 4, so this map does not show it yet",
                road.identifier
            )),
            RoadEnd::Region(_) | RoadEnd::Core => None,
        })
    })
}

fn core_notice(notice: &CoreNotice) -> String {
    format!(
        "the town core is the river crossing `{}`, chosen over the road crossing `{}` of equally \
         important roads because it is on the river; a finer importance level (#48) might \
         describe the town better",
        notice.chosen, notice.passed_over
    )
}

fn write(file: &Path, bytes: &[u8]) -> Result<PathBuf, CommandLineError> {
    fs::write(file, bytes).map_err(|error| CommandLineError::Writing {
        path: file.to_path_buf(),
        message: error.to_string(),
    })?;
    Ok(file.to_path_buf())
}
