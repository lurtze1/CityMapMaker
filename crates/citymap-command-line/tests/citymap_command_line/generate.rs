//! The `generate` command end to end: real files in, real files out, in the temporary folder
//! Cargo gives integration tests.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

use citymap_command_line::CommandLineError;
use citymap_command_line::arguments::GenerateArguments;
use citymap_command_line::generate::generate;

const EXAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../specifications/example.yaml"
);

/// The example with a coarse height grid, so a debug build generates it in milliseconds; the
/// file keeps its name, which the output is named after.
fn example() -> PathBuf {
    static COARSE: OnceLock<PathBuf> = OnceLock::new();
    COARSE
        .get_or_init(|| {
            let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("coarse_example");
            fs::create_dir_all(&folder).expect("the folder can be made");
            let path = folder.join("example.yaml");
            let text = fs::read_to_string(EXAMPLE).expect("the example reads");
            fs::write(&path, format!("{text}  height_grid_points_per_side: 64\n"))
                .expect("the coarse example is written");
            path
        })
        .clone()
}

fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    folder
}

fn arguments(specification: &Path, seed: Option<u64>, output: &Path) -> GenerateArguments {
    GenerateArguments {
        specification: specification.to_path_buf(),
        seed,
        output: output.to_path_buf(),
        png: false,
    }
}

#[test]
fn the_example_becomes_an_svg_named_after_the_file_and_seed() {
    let output = folder("example");
    let files = generate(&arguments(&example(), None, &output))
        .expect("the example works")
        .files;
    assert_eq!(files, [output.join("example-seed-1.svg")]);
    let text = fs::read_to_string(&files[0]).expect("the file was written");
    assert!(text.starts_with("<svg"), "{text}");
}

#[test]
fn the_example_gives_the_core_notice() {
    let output = folder("notice");
    let generated = generate(&arguments(&example(), None, &output)).expect("the example works");
    assert_eq!(generated.notices.len(), 1, "{:?}", generated.notices);
    assert!(
        generated.notices[0].contains("`market_road.ash`"),
        "{:?}",
        generated.notices
    );
    assert!(
        generated.notices[0].contains("`market_road+north_road`"),
        "{:?}",
        generated.notices
    );
}

#[test]
fn the_seed_argument_replaces_the_specification_seed_in_the_name() {
    let output = folder("seed");
    let files = generate(&arguments(&example(), Some(42), &output))
        .expect("it works")
        .files;
    assert_eq!(files, [output.join("example-seed-42.svg")]);
}

#[test]
fn the_png_flag_also_writes_a_png() {
    let output = folder("png");
    let request = GenerateArguments {
        png: true,
        ..arguments(&example(), None, &output)
    };
    let files = generate(&request).expect("the example works").files;
    assert_eq!(
        files,
        [
            output.join("example-seed-1.svg"),
            output.join("example-seed-1.png")
        ]
    );
    let png = fs::read(&files[1]).expect("the file was written");
    assert_eq!(png[..4], [0x89, b'P', b'N', b'G']);
}

#[test]
fn a_missing_file_is_a_reading_error() {
    let output = folder("missing");
    let error = generate(&arguments(&output.join("absent.yaml"), None, &output))
        .expect_err("the file does not exist");
    assert!(matches!(error, CommandLineError::Reading { .. }), "{error}");
    assert_eq!(error.exit_code(), 1);
}

#[test]
fn a_broken_specification_is_invalid_input() {
    let output = folder("broken");
    fs::create_dir_all(&output).expect("the folder can be made");
    let specification = output.join("broken.yaml");
    fs::write(&specification, "schema: 1\ncolour: red\n").expect("the file can be written");
    let error = generate(&arguments(&specification, None, &output)).expect_err("it is invalid");
    assert!(
        matches!(error, CommandLineError::InvalidSpecification { .. }),
        "{error}"
    );
    assert_eq!(error.exit_code(), 2);
}

#[test]
fn a_specification_that_breaks_rules_lists_them_and_is_invalid_input() {
    let output = folder("rules");
    fs::create_dir_all(&output).expect("the folder can be made");
    let text = fs::read_to_string(example())
        .expect("the example reads")
        .replace("population: 6000", "population: 0")
        .replace("ends: [west, core]", "ends: [west, guildhall]");
    let specification = output.join("rules.yaml");
    fs::write(&specification, text).expect("the file can be written");
    let error = generate(&arguments(&specification, None, &output)).expect_err("it breaks rules");
    let CommandLineError::BrokenRules { errors, .. } = &error else {
        panic!("expected broken rules, got {error}");
    };
    assert_eq!(errors.len(), 2, "{error}");
    assert!(error.to_string().contains("west_road"), "{error}");
    assert_eq!(error.exit_code(), 2);
}

#[test]
fn an_output_folder_that_is_a_file_is_a_writing_error() {
    let output = folder("blocked");
    fs::create_dir_all(&output).expect("the folder can be made");
    let blocker = output.join("blocker");
    fs::write(&blocker, "").expect("the file can be written");
    let error = generate(&arguments(&example(), None, &blocker))
        .expect_err("a file cannot hold other files");
    assert!(matches!(error, CommandLineError::Writing { .. }), "{error}");
    assert_eq!(error.exit_code(), 1);
}

#[test]
fn an_unknown_label_warns_and_a_road_to_a_pinned_landmark_gets_a_notice() {
    let output = folder("landmark");
    fs::create_dir_all(&output).expect("the temporary folder can be made");
    let example = fs::read_to_string(example()).expect("the example is readable");
    let road = example.replace("ends: [west, core]", "ends: [west, well]");
    assert_ne!(road, example, "the example has the road to change");
    let text = road
        + concat!(
            "landmarks:\n",
            "  - identifier: well\n",
            "    name: The Well\n",
            "    function: utility\n",
            "    label: wel\n",
            "    resolved: { x: 600, y: 1200, rotation_degrees: 0, width_metres: 3, depth_metres: 3 }\n",
            "    pinned: true\n",
        );
    let specification = output.join("landmark.yaml");
    fs::write(&specification, text).expect("the specification can be written");
    let generated =
        generate(&arguments(&specification, None, &output)).expect("a warning is no error");
    assert_eq!(generated.warnings.len(), 1, "{:?}", generated.warnings);
    assert!(
        generated.warnings[0].contains("`wel`"),
        "{:?}",
        generated.warnings
    );
    assert!(
        generated.notices.iter().any(|notice| notice
            .contains("road `west_road` ends at the pinned landmark or open space `well`")),
        "{:?}",
        generated.notices
    );
    let path = specification.to_str().expect("the temporary path is text");
    let folder_text = output.to_str().expect("the temporary path is text");
    let program = run(&["generate", path, "--output", folder_text]);
    assert_eq!(program.status.code(), Some(0));
    let stderr = String::from_utf8(program.stderr).expect("stderr is text");
    assert!(stderr.contains("\nwarning: landmarks[0].label"), "{stderr}");
}

#[test]
fn an_unknown_style_and_pack_warn() {
    let output = folder("presets");
    fs::create_dir_all(&output).expect("the temporary folder can be made");
    let example = fs::read_to_string(example()).expect("the example is readable");
    let text = example.replace(
        "  era: early_medieval\n",
        "  era: early_medieval\n  style: inc\n  packs: [jotun]\n",
    );
    assert_ne!(text, example, "the example has the era to change");
    let specification = output.join("presets.yaml");
    fs::write(&specification, text).expect("the specification can be written");
    let path = specification.to_str().expect("the temporary path is text");
    let folder_text = output.to_str().expect("the temporary path is text");
    let program = run(&["generate", path, "--output", folder_text]);
    assert_eq!(program.status.code(), Some(0));
    let stderr = String::from_utf8(program.stderr).expect("stderr is text");
    assert!(stderr.contains("\nwarning: presets.style"), "{stderr}");
    assert!(stderr.contains("\nwarning: presets.packs[0]"), "{stderr}");
}

#[test]
fn a_file_with_errors_also_shows_its_warnings() {
    let output = folder("errors_and_warnings");
    fs::create_dir_all(&output).expect("the temporary folder can be made");
    let example = fs::read_to_string(example()).expect("the example is readable");
    let text = example.replace("population: 6000", "population: 0")
        + "landmarks:\n  - { identifier: well, name: The Well, function: utility, label: wel }\n";
    let specification = output.join("broken.yaml");
    fs::write(&specification, text).expect("the specification can be written");
    let error = generate(&arguments(&specification, None, &output))
        .expect_err("a population of 0 breaks a rule");
    let message = error.to_string();
    assert!(message.contains("settlement.population"), "{message}");
    assert!(
        message.contains("\nwarning: landmarks[0].label"),
        "{message}"
    );
    assert_eq!(error.exit_code(), 2);
}

fn run(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_citymap"))
        .args(arguments)
        .output()
        .expect("the program runs")
}

#[test]
fn the_program_exits_with_the_codes_of_requirement_f20() {
    let output = folder("program");
    let output_text = output.to_str().expect("the temporary path is text");
    let example = example();
    let example_text = example.to_str().expect("the temporary path is text");
    let success = run(&["generate", example_text, "--output", output_text]);
    assert_eq!(success.status.code(), Some(0));
    let notices = String::from_utf8(success.stderr).expect("stderr is text");
    assert!(notices.starts_with("notice: the town core"), "{notices}");
    let missing = run(&["generate", "absent.yaml", "--output", output_text]);
    assert_eq!(missing.status.code(), Some(1));
    let invalid = run(&["generate", "--bogus"]);
    assert_eq!(invalid.status.code(), Some(2));
    let message = String::from_utf8(invalid.stderr).expect("stderr is text");
    assert!(
        message.starts_with("error: unexpected argument"),
        "{message}"
    );
    assert!(!message.contains("error: error:"), "{message}");
}

#[test]
fn two_program_runs_write_the_same_bytes() {
    let example = example();
    let example_text = example.to_str().expect("the temporary path is text");
    for seed in ["1", "2", "18446744073709551615"] {
        let written = |name: &str| {
            let output = folder(name);
            let output_text = output.to_str().expect("the temporary path is text");
            let run = run(&[
                "generate",
                example_text,
                "--seed",
                seed,
                "--output",
                output_text,
                "--png",
            ]);
            assert_eq!(run.status.code(), Some(0), "seed {seed}");
            let mut files: Vec<(String, Vec<u8>)> = fs::read_dir(&output)
                .expect("the output folder exists")
                .map(|entry| {
                    let path = entry.expect("an entry").path();
                    let name = path
                        .file_name()
                        .expect("a file")
                        .to_string_lossy()
                        .into_owned();
                    (name, fs::read(&path).expect("the file reads"))
                })
                .collect();
            files.sort();
            files
        };
        let (first, second) = (written("first_run"), written("second_run"));
        assert_eq!(first.len(), 2, "an SVG and a PNG for seed {seed}");
        assert_eq!(first, second, "seed {seed}");
    }
}

const TRURO: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../specifications/truro.yaml"
);

#[test]
fn truros_core_lies_on_its_one_river_nearest_the_centre() {
    let text = fs::read_to_string(TRURO).expect("Truro is readable");
    let mut specification: citymap_specification::specification::Specification =
        citymap_command_line::yaml::from_text(&text).expect("Truro is valid");
    specification.presets.height_grid_points_per_side = 64;
    let core = citymap_core::site::run(&specification).core;
    assert_eq!(
        core.rule,
        citymap_core::town_core::CoreRule::River,
        "both of Truro's roads end at the core, so the river rule decides (#258)"
    );
    assert_eq!(
        (core.position.x.get(), core.position.y.get()),
        (1200.0, 1200.0)
    );
}

#[test]
fn an_unmet_hard_rule_writes_the_map_and_exits_with_code_3() {
    let output = folder("hard_rule");
    fs::create_dir_all(&output).expect("the folder can be made");
    let example = fs::read_to_string(example()).expect("the example reads");
    let text = example.replace(
        "    weight: 1\n",
        "    weight: 1\n    constraints:\n      - { rule: far_from, target: core, beyond_metres: 5000, hard: true }\n",
    );
    assert_ne!(text, example, "the example has a district weight to follow");
    let specification = output.join("example.yaml");
    fs::write(&specification, text).expect("the specification is written");
    let path = specification.to_str().expect("the temporary path is text");
    let folder_text = output.to_str().expect("the temporary path is text");
    let program = run(&["generate", path, "--output", folder_text]);
    assert_eq!(program.status.code(), Some(3));
    let message = String::from_utf8(program.stderr).expect("stderr is text");
    assert!(
        message.contains("error: district `old_town`: no ward of its ring meets the hard rule `far_from core beyond 5000 m`"),
        "{message}"
    );
    assert!(
        output.join("example-seed-1.svg").exists(),
        "the map is still written"
    );
}

#[test]
fn a_gate_on_a_road_crossing_its_wall_several_times_without_end_exits_with_code_3() {
    let output = folder("gate_failure");
    fs::create_dir_all(&output).expect("the folder can be made");
    let example = fs::read_to_string(example()).expect("the example reads");
    let text = example.replace(
        "presets:\n",
        "defences:\n  walls:\n    - { identifier: town_wall, kind: stone, encloses: [old_town] }\n  gates:\n    - { kind: road_gate, identifier: north_gate, wall: town_wall, road: north_road }\n    - { kind: postern, identifier: mill_postern, wall: town_wall, bearing_degrees: east }\npresets:\n",
    );
    assert_ne!(
        text, example,
        "the example has presets to put the walls before"
    );
    let specification = output.join("example.yaml");
    fs::write(&specification, text).expect("the specification is written");
    let path = specification.to_str().expect("the temporary path is text");
    let folder_text = output.to_str().expect("the temporary path is text");
    let program = run(&["generate", path, "--output", folder_text]);
    assert_eq!(program.status.code(), Some(3));
    let message = String::from_utf8(program.stderr).expect("stderr is text");
    assert!(
        message.contains("error: gate `north_gate`: road `north_road` crosses wall `town_wall` ")
            && message.contains("times; give the gate an `end` to pick one"),
        "{message}"
    );
    assert!(
        message.contains("warning: postern `mill_postern` is not placed yet: only road gates are"),
        "{message}"
    );
}
