# Decision log — CityMapMaker

One entry per real decision. Newest at the bottom. Format: context, decision, consequences.
Superseded entries stay and point at their replacement.

## ADR-001 Requirements and research before code (2026-10-19)

Context: vibe-coded project with a single reviewer; risk of building the wrong thing fast.
Decision: write ground rules, requirements and architecture first; research prior art with
four reports in `documentation/research/`; proceed in small reviewed milestones.
Consequences: slower start, months-long project by intent.
Rejected: none recorded; founding decision of 2026-10-19 (line added 2026-10-27, #117).

## ADR-002 Spec-driven generator, not a GUI driven by an AI (2026-10-19)

Context: the original idea was a map editor that an AI would operate like a human.
Decision: the input is a declarative spec; an AI writes specs. A GUI comes later and only
emits spec edits through the same command path.
Consequences: no UI is planned. If Jeffrey requests one, it becomes a milestone after 10 and
depends on `citymap-core` and `citymap-commands` only. The spec schema is the primary API and
is versioned (REQUIREMENTS.md F1).
Rejected, as named in the text above: a map editor an AI operates like a human.
No other alternative was recorded; founding decision of 2026-10-19 (line added 2026-10-27, #117).

## ADR-003 Rust (2026-10-19)

Context: compared TypeScript, Rust, C#, Java, C++, C, Odin, Python. Deciding factors were a
robust 2D geometry kernel, headless SVG rasterisation, deterministic floats, enforced module
purity, and the reviewer's fluency. Jeffrey knows C# and wants to learn Rust.
Decision: Rust, stable, native Windows MSVC toolchain. Python allowed only under `analysis/`.
Rejected: TypeScript (browser-first advantage not needed, weaker determinism), C# (close second,
chosen against for learning value), Java (JTS is excellent but tooling joyless), C++ (CGAL but
build and safety cost), Odin and C (no ecosystem).
Consequences: slower first weeks; a rough.js-style sketch renderer must be ported; a browser
preview is built only if Jeffrey asks for one, and then through WASM.

## ADR-004 Hash-based per-object RNG, never sequential (2026-10-19)

Context: pinned landmarks must survive seed changes and additions; adding one landmark must
not reshuffle the city. Sequential RNG consumption breaks this by construction.
Decision: every random value derives from `hash(master_seed, stage_salt, stable_object_id)`.
Stable ids derived from parents and keys, never array indices. See research-determinism.md.
Consequences: lint-level ban on ambient randomness; ordering discipline on all collections.
Rejected, as named in the text above: sequential random numbers, which break pins by construction.
No other alternative was recorded; founding decision of 2026-10-19 (line added 2026-10-27, #117).

## ADR-005 Pins are resolved intent stored in the spec (2026-10-19)

Context: Lipp et al. 2011 protected layers and Azgaar's burg lock both keep user placements
across regeneration; Azgaar loses ids.
Decision: a landmark spec carries `constraints` (intent), optional `resolved` placement and
`pinned`. Pinned placements are inputs: copied into the model untouched and injected upstream
as fixed sites and obstacles. `--write-back` persists generated placements so they can be
pinned.
Consequences: the spec file is also the save file; no separate project format.
Rejected, as named in the text above: a separate project format.
No other alternative was recorded; founding decision of 2026-10-19 (line added 2026-10-27, #117).

## ADR-006 Setting rules as rule packs (2026-10-19)

Context: Jeffrey does not want today's world physics baked in as binding future rules.
Decision: rules are data referencing registered evaluator types; packs have their own crates
and RNG salts; unknown evaluators are errors.
Consequences: Arcachon's seasonal districts and the "uncertain alleys" layer are the first
pack, built at milestone 8, not before.
Rejected, as named in the text above: rules built into the code as today's world physics.
No other alternative was recorded; founding decision of 2026-10-19 (line added 2026-10-27, #117).

## ADR-007 Ink line-art overview maps, SVG-first (2026-10-19)

Context: existing campaign maps are bought painted battlemaps; no city maps exist.
Decision: output is an ink-and-parchment overview handout with a numbered legend, SVG with
layer groups, PNG via resvg. No painted textures. Battlemaps stay out of scope.
Consequences: sketchiness lives in geometry (deterministic), SVG filters only for paper.
Rejected, as named in the text above: painted textures and battlemaps.
No other alternative was recorded; founding decision of 2026-10-19 (line added 2026-10-27, #117).

## ADR-008 Calibration cities and diversity check (2026-10-19)

Context: single-sample calibration bias ("every photo was a cloudy day").
Decision: calibrate on Truro, then Arcachon, then Bearna, chosen for different geometry; build
an expressive range harness early and tune presets per era, never from one city.
Consequences: `citymap-metrics` and `cli sweep` exist by milestone 5.
Rejected, as named in the text above: calibrating on a single city.
No other alternative was recorded; founding decision of 2026-10-19 (line added 2026-10-27, #117).

## ADR-009 Never invent lore (2026-10-19)

Context: vault rule "interview, don't invent"; a past AI-invented NPC file had to be deleted.
Decision: the generator never names anything; briefs list unknowns as GM? questions.
Consequences: filler buildings are anonymous; name generation is out of scope.
Rejected, as named in the text above: a generator that names things.
No other alternative was recorded; founding decision of 2026-10-19 (line added 2026-10-27, #117).

## ADR-010 Feedback loop is "open a PNG" (2026-10-19)

Context: no website needed; tool is for one person.
Decision: CLI writes files to `output/`; the user opens them. A folder-viewer wrapper is built only if
Jeffrey asks for one. No web UI is planned.
Rejected, as named in the text above: a website or web UI.
No other alternative was recorded; founding decision of 2026-10-19 (line added 2026-10-27, #117).

## ADR-011 Model in metres, scale is a render parameter (2026-10-19)

Context: cities differ hugely in size; previous hand-made maps used ad-hoc scales.
Decision: all model coordinates are metres. The renderer fits to page by default, draws a
scale bar and north arrow on every map, and accepts `--scale 1:N` for comparable series. A
legibility guard warns when buildings would be too small and suggests insets.
Consequences: Foundry export derives pixels-per-grid from metres; no pixel units in core.
Rejected, as named in the text above: pixel units in the core and ad-hoc scales per map.
No other alternative was recorded; founding decision of 2026-10-19 (line added 2026-10-27, #117).

## ADR-012 License: MIT OR Apache-2.0 (2026-10-19)

Context: Jeffrey wants the most open practical license and worries about AI-generated code
of unknown provenance.
Decision: dual MIT OR Apache-2.0, the Rust ecosystem convention. `LICENSE-MIT` and
`LICENSE-APACHE` at the root; crates declare `license = "MIT OR Apache-2.0"`.
Consequences: the license does not cure copied copyleft code; the mitigation stays the
CLAUDE.md rule to re-implement ideas and never paste from GPL or LGPL sources. `cargo deny`
checks dependency licenses in CI.
Rejected: none recorded; founding decision of 2026-10-19 (line added 2026-10-27, #117).

## ADR-013 CI on GitHub Actions, Windows and Linux (2026-10-19)

Context: the determinism claim "byte-identical on every CI platform" needs two platforms;
the repo already has a GitHub remote; Actions is free for a public repository and within
the free allowance for a private one at this project's size.
Decision: GitHub Actions, one Windows and one Linux job, both required for merge.
Rejected: GitLab CI (a second system next to the GitHub remote); no CI (determinism across
platforms would be untested).
Consequences: milestone 0 adds `.github/workflows/ci.yml`.

## ADR-014 Branch and pull request per step (2026-10-19)

Context: one developer with an AI pair; CI exists from milestone 0.
Decision: a branch and PR per step from the start; Jeffrey merges; CI gates the merge.
Rejected: direct commits to `main` with review in the IDE (no CI gate, no PR record).
Consequences: the founding documents were committed directly to `main` before this ADR;
that is accepted and not repeated.

## ADR-015 No releases; tiers are tagged (2026-10-19)

Context: a personal tool with one user.
Decision: no releases, no version bumps; `main` is the product; a `tier-N` git tag marks
each passed tier.
Rejected: semantic-versioned releases (nothing consumes them).

## ADR-016 Real-city specs live in the vault, not in this public repository (2026-10-19)

Context: the repository is MIT OR Apache-2.0 and public on GitHub; the specs carry private
campaign lore.
Decision: real-city specs live in the vault at `Maps/specifications/` and are git-ignored here. Only
`specifications/example.yaml`, a fictional city, is committed and used by tests.
Rejected: committing specs to a private repository (loses the public CI allowance and the
open-source intent); committing them publicly (leaks campaign lore to players).
Consequences: golden tests for the calibration cities run only on Jeffrey's machine with a
`CITYMAP_SPECS` environment variable pointing at the vault; CI runs goldens on the example
spec only.
Superseded by ADR-054 (2026-10-28).

## ADR-017 Constraint parameters are a closed enum; one trait object in core (2026-10-19)

Context: the first sketch put `Box<dyn EvaluatorParams>` inside `Spec`. A trait object there
cannot derive serde, schemars, `PartialEq` or `Clone`, and the usual fix (`typetag`) needs
link-time registration that does not build for `wasm32`, which breaks the purity check.
Decision: `ConstraintParams` is a closed enum with one variant per F3 rule, tagged by rule
name. Evaluators are the single trait object in core, held in a `BTreeMap` built explicitly
in the CLI. Packs add attribute stages, not constraint kinds; a new kind is a new variant
plus an ADR.
Rejected: trait object in the spec (above); `typetag`; `inventory`/`linkme` registration.
Consequences: the "rules are data" goal holds for packs; the constraint vocabulary is
versioned with the schema.
Amended by ADR-059 (2026-10-28): `Constraint` is `{rule, hard, weight}` with `Rule` the closed enum.

## ADR-018 RNG is Pcg64Mcg seeded by SplitMix64; distributions are our own (2026-10-19)

Context: `rand`'s `SmallRng` is documented as subject to change, and `gen_range` on floats
changed between `rand` 0.8 and 0.9. Every golden snapshot depends on the exact bit stream.
Decision: the generator is `Pcg64Mcg` from `rand_pcg`, pinned to an exact version. Streams
are seeded by `splitmix64(master_seed, stage_salt, object_id)`. The two distributions we
need, uniform `f64` in `[0,1)` from 53 bits and uniform integer in a range, are implemented
in `citymap-core::rng`, so a `rand` upgrade cannot change goldens.
Rejected: `SmallRng` (unstable algorithm); `rand` distributions (version-dependent);
`Xoshiro256**` (equally good; Pcg64Mcg chosen for its smaller state and one-line seeding).

## ADR-019 Workspace lint levels and the allow list (2026-10-19)

Context: CODING_STANDARDS.md requires `clippy::pedantic` with an allow list decided once,
never at a use site, and a ban on platform-dependent float methods. Lint: an automated
check that flags code the compiler accepts but a reviewer would reject.
Decision: lints live only in `[workspace.lints]` in the root `Cargo.toml`, inherited by
every crate through `[lints] workspace = true`. Levels: `missing_docs` warn,
`unsafe_code` forbid, `clippy::pedantic` warn at priority -1, `float_cmp` deny,
`disallowed_methods` deny with the banned `f64` methods `sin`, `cos`, `tan`, `atan2`,
`exp`, `ln`, `powf`, `hypot` listed in `clippy.toml`, each pointing at `libm`. CI runs
clippy with `-D warnings`, so a warn here fails CI.
Allowed, with reasons:
- `cast_precision_loss`, `cast_possible_truncation`, `cast_sign_loss`: geometry converts
  between integer cell indices and float metres constantly; each cast site is reviewed
  instead of flagged.
- `many_single_char_names`, `similar_names`: `x`, `y`, `dx`, `dy` are the correct names in
  geometry code.
- `module_name_repetitions`: `spec::Spec` is clearer than `spec::Root`.
- `must_use_candidate`: flags every pure function whose result could be ignored; all of
  core is pure, so the lint is noise.
Rejected: per-crate `#![warn]` attributes (two places to keep in sync); `clippy::restriction`
group (too broad, meant for picking single lints); allowing lints at use sites with a
comment (forbidden by the comment rule).
Consequences: adding or removing an allowed lint is a new ADR entry, approved by Jeffrey in
the PR that carries it.

## ADR-020 Geometry behind a facade; same-machine determinism first (2026-10-21)

Context: the geometry spike (PR #19, `documentation/research/geometry-spike-2026-10.md`) compared
option A (`geo` with `spade` and `rstar` at the versions `geo` pins) and option B (`spade`,
`i_overlay` 9 and `rstar` 0.13 directly). A determinism proof (draft PR #66, closed) showed
that `libm` gives bit-identical results on Windows and Linux (140,020 inputs, hash
`0xbe131fd168e2f9fd`) and that std `sin`, `cos`, `tan`, `atan2`, `exp`, `ln`, `powf` and
`hypot` do not. An audit found that the `geo` functions on our path (point and shape
distance, simplify, concave hull, densify, rotate, skew, buffer, Voronoi) reach std `hypot`,
`sin_cos`, `tan` or `atan2`.
Implementation status: target contract. It is enforced once the `citymap-core::geom` facade,
its `geo` dependency and the Windows golden snapshots exist; until then it binds new code.
Decision (Jeffrey): all geometry goes through one facade module, `citymap-core::geom`, with
its own types; no other module imports `geo`, `spade`, `i_overlay` or `rstar`. Behind the
facade, version 1 uses `geo` for everything it offers. The facade's crate manifest has one
direct geometry dependency, `geo = { version = "0.33.1", default-features = false }`
with only the features the facade needs (the default `multithreading` feature stays off,
because core is single-threaded, CLAUDE.md hard rule 1); `spade`, `rstar` and `i_overlay` come in at the
versions `geo` selects, and `Cargo.lock` records the resolution. A direct dependency on any
of them, a version change, or a change to `geo`'s feature set is an ADR that Jeffrey
approves. Version 1 guarantees the same output for the same spec and seed on the
same machine and toolchain; identical output across platforms is a later goal (#67), reached
by replacing what sits behind the facade, never the callers. Our own code outside the facade
keeps the float rules (`libm` for transcendentals, the banned std methods), so only the
facade's backend needs replacing later. Golden snapshot tests run on Windows in CI, the
reference platform; Linux CI runs every other test. Jeffrey decides when #67 is complete. The four spike rules hold: jittered
sites only, a minimum site spacing, coordinates quantised to 0.01 m after every overlay,
zero-area polygons rejected at the boundary.
Rejected: option B now (about 200 to 300 lines of our own geometry before the first map;
Jeffrey wants the generator working first); a mixed backend now with our own code for the
risky functions (same reason); `geo` called directly without a facade (a later replacement
would touch every call site); one snapshot set for both platforms (fails on one of them
from day one); a snapshot set per platform (every visual change approved twice, the Linux
set cannot be viewed on Jeffrey's machine); no snapshot tests until #67 (visual regressions
go unnoticed).
Consequences: ARCHITECTURE.md §5 and §8, CODING_STANDARDS.md "Rust conventions" and CLAUDE.md
hard rule 5 name the facade and the same-machine scope. A Windows or Rust update can shift
unpinned geometry on the same machine (pins stay); a snapshot change after a toolchain update
is accepted like any other, with the update named in the commit subject. Closes #12.
Added 2026-10-25 in #98 (Jeffrey approved the design): `geo = "=0.33.1"` with
`default-features = false` is the facade's dependency in `crates/citymap-core/Cargo.toml`,
with no features turned on, because every `geo` item the facade calls compiles without one.
The facade is the module `citymap-core::geometry` (full word, ADR-035), and only
`geometry.rs` imports `geo`; its module doc lists every `geo` function and type it calls.
Closes #73.
Added 2026-11-27 (Jeffrey, ADR-081 B1): `geo` gets its `spade` feature for Voronoi; `spade`
comes in at the version `geo` selects (MIT OR Apache-2.0, tested in the spike).

## ADR-021 Spec schema version 1 (2026-10-20)

Context: `documentation/proposals/specification-version-1.md` proposed the version-1 spec with five open questions.
ADR-020 is reserved for the geometry spike (PR #19).
Decision: the proposal is accepted with these changes, decided by Jeffrey:
- The settlement block holds only `population`. `level` is dropped because it belongs to one
  game system (Pathfinder); `size_class` is dropped because status words carry
  culture-specific presumptions (a town with a parish church is European). Every feature a
  status implies is written in the spec explicitly: a market is an open space, walls are
  defences, a cathedral is a landmark.
- Entry roads hold `id`, `side` and `importance`; the free-text `destination` is dropped
  because the generator cannot use it. (Superseded by the second and fourth rounds: roads
  have `ends`.)
- A landmark `footprint` is optional and has three optional parts, `class`, `width_m` and
  `depth_m`. Each landmark kind has a default class; each class has a default width and
  depth; a written class overrides the kind's default, and a written width or depth
  overrides one side. Core receives only the resolved width and depth. (Superseded in part
  by the second round: landmark kinds became functions with a default class and shape.)
- The `fixed` constraint is dropped; pinning (F7) is the only exact placement.
- A constraint target is any spec id with a position: landmark, district, open space,
  crossing, river, lake, harbour, road, wall, gate, citadel. The harbour gets an `id` for
  this. (Road was added in the second round below.)
Rejected: keeping `size_class` and checking it against `population` (two fields for one
fact); `size_class` as a status that validation enforces (hides culture-specific rules in
the schema); a required `destination` (forces GM? questions for a label); footprint as
either a class or exact metres but not both (cannot override only one side); keeping both
`fixed` and `pinned` (two names for one mechanism; "fixed" also reads as "repaired");
keeping F3's four target kinds (makes "near the river" impossible to say).
Second round, decided by Jeffrey on 2026-10-20 while processing the CodeRabbit review:
- Roads are site features with a course (`from`, `to` a compass region or `core`; superseded
  by the fourth round: undirected `ends`), laid out
  in S0 like rivers, and can be constraint targets. Road courses are fixed in version 1; the
  town core forms where a road crosses a river or another road; through roads become main
  streets; ending roads end at the core or at the market square (superseded by the fifth and
  sixth rounds: ending roads end at the core or a pinned landmark or open space, and local
  roads exist). A gate stands wherever a
  road crosses a wall; `defences.gates[]` only names such gates or lists posterns and water
  gates. A road crossing a river implies a bridge (superseded by the third round: a crossing
  of the road's `river_crossing` kind, bridge or ford).
- An unpinned `resolved` is ignored unless `presets.reuse_positions` is on (default false,
  command-line override), which adds a soft `near_point` rule (within 50 m, weight 1). This
  amends ADR-017's closed list with `near_point`, which only the generator writes.
- Constraints are flat in YAML; in Rust one closed enum, each variant carrying `hard` and
  `weight`, no `#[serde(flatten)]` and no macro. A scratch test (serde 1.0.229,
  serde_yaml_ng 0.10) showed flatten plus `deny_unknown_fields` rejects every valid rule.
- Crossings join the candidate kinds; district rules are scored on wards.
- Landmarks, open spaces and crossings can be pinned; `resolved` stores the centre, rotation,
  width and depth.
- Districts have a closed `function` list of eleven (residential, craft, works, commerce,
  harbour, seat_of_power, military, religious_precinct, farmland, cemetery, open_ground) plus
  `wealth`, `group`, `enclosure` and `jurisdiction`, at one level.
- Landmarks have a closed `function` list of twelve (thirteen since the seventh round) plus a
  free `label`; rule packs map
  labels to defaults; an unknown label warns.
- Footprint classes are tiny (6 m), small (12 m), medium (25 m), large (50 m) and huge
  (100 m) with half-open area ranges and a default shape per function; without explicit
  width and depth the area is drawn within the class by the object's own random stream.
Rejected in the second round: bending roads toward the core in version 1 (puts the effect
before the cause in road-first towns); requiring a market square for every major road (many
towns held the market in the street); `resolved` as a hint by default (two meanings of "keep
this here"); nested `params:` YAML (more typing in every spec); `#[serde(flatten)]` (breaks
`deny_unknown_fields`); a macro for the shared fields (hides code from the reviewer); a
two-step reader (more code than the duplication it removes); landmarks-only pinning (a
market square or bridge could not be kept); pinning gates and wall shapes in version 1 (gates
follow roads; a wall shape is an area, not a point); two district levels (a fixed depth
blocks later recursive nesting); keeping `noble` and `shanty` as types (they are wealth,
not function); specific landmark kinds such as shrine and tower (they duplicate size); a
label that changes generation without a pack (a typo would silently change the map); always
the nominal size (stamped-out maps); a precinct class in version 1 (an area, not a building).
Consequences: REQUIREMENTS.md F1, F2, F3, F6, F7, F8, F9, F10, F12, F17 and Q2, the T4 review
question, and the ARCHITECTURE.md type and
stage descriptions are updated in the same PR, and F5 (embedding the Pathfinder 2e settlement
block) is withdrawn: game-system data never enters the spec. Future ideas: status templates
and game-system translators (#30), richer roads and roads that bend toward a site placed
first (#31), per-object soft pinning (#40), pinning a wall shape (#41), pinning listed gates
(#42), mixed districts (#43), special per-district attributes for Arcachon and Truro (#44),
recursive district nesting (#45), precincts (#46).
Third round, decided by Jeffrey on 2026-10-20 while processing the second CodeRabbit review:
- With several road–river or road–road crossings, the town core is the crossing on the most
  important road, then the one closest to the site centre; id order breaks only an exact tie.
  With none, the core is the point on the most important road closest to the site centre.
- Landmarks get `importance` (minor, major; default minor), one ordered list shared with
  roads, so levels can be added later (#48). F10 links every major landmark.
- Where a road crosses a river, S0 creates a crossing `<road>.<river>` whose kind is the
  road's `river_crossing` (bridge by default, or ford); its position is fixed by the courses.
  A road that crosses the same river more than once gets `<road>.<river>.<n>`, numbered from
  1 along the road from its first listed end.
- `near`, `far_from` and `min_spacing` measure edge to edge, from the candidate's rotated
  footprint to the target's geometry; `min_spacing` counts every placed landmark, open space
  and crossing. Pass/fail versus graded soft scoring is decided with the placement code (#49).
Rejected in the third round: the first crossing in id order (renaming an id would move the
town); the crossing closest to the centre regardless of roads (two minor tracks could beat
the main road's bridge); GUIDs as spec ids (unreadable in hand-written rules, and their order
is just as meaningless); rejecting a spec without a crossing (one-road towns exist);
making the market square the core (a town without one would be rejected); deriving
importance from footprint size (a small site can be very important); a `major` boolean (no
room for more levels); a number from 1 to 5 (says less to a reader than a word); requiring
every road bridge to be listed (validation would need geometry before generation); always a
bridge (a ford town could not be written); a crossing kind chosen by era (a hidden rule);
bridges as part of street geometry in S3 (two kinds of crossing in the model); measuring to
the target's centroid (wrong for a long river); measuring from the candidate's centre (an
80 m hall 50 m from a square would pass while standing 10 m from it); `min_spacing` per kind
or for landmarks only (cannot say "the square far from any bridge").
Fourth round, Jeffrey reviewing Claude's own fills on 2026-10-20:
- `presets.reuse_within_m` (default 50) and `presets.reuse_weight` (default 1) replace fixed
  numbers.
- The function-to-footprint table lives in the default rule pack as data; packs override rows.
- Roads have no direction: `ends: [a, b]`, each a compass region, `core` or a pinned landmark
  (pinned open spaces added in the sixth round);
  a road gate names its end by value. Rivers keep `from` and `to`, because water flows.
- Placement is in dependency order: pinned objects first; then an object follows everything
  its rules target, then the kind order (crossings, open spaces, landmarks), then spec order; mutual targets are a
  validation error.
Rejected in the fourth round: fixed reuse numbers (magic values); a stronger fixed default
weight (untested); the table in the schema (a change would be a schema change); `from`/`to`
on roads (implies a direction roads do not have); `first`/`last` gate values (still an
order to remember); a compass side for gates (ambiguous for bent or diagonal roads); road
ends at unpinned landmarks in version 1 (the landmark is placed after S0; issue #31); a
fixed kind order that rejects or skips rules pointing forward (cannot write "a ford near the
market").
Fifth round, Jeffrey on 2026-10-20 after an independent review agent and CodeRabbit:
- Roads are laid out in three steps within S0: every road without a `core` end; then the
  core; then roads with a `core` end. Roads without a compass end are
  local roads and may lie inside or outside the walls.
- One visibility rule: a rule, road end or gate points only to something laid out earlier or
  pinned; anything else is a validation error. A pinned object's rules are checked once
  their targets exist.
- `compass_region` is measured from the town core: eight 45° sectors and `centre` within
  `presets.centre_radius_m` (default 150).
- `encloses` lists districts and walls and is the only source for what lies inside a wall;
  nesting is transitive; separate walls stand side by side; the boundary follows water, with
  `along_water: wall | open`.
- F8's promise is per kind: a new object never moves objects of its own or an earlier kind.
- A gate's `end` is optional; a road that crosses its wall more than once without `end`, or
  never, stops generation with a message.
Rejected in the fifth round: aiming core-ending roads at the site centre (they may miss the
core); no core-ending roads (no side road into town); objects before districts (landmarks
would decide districts); skipping forward rules with a warning (quiet rule-skipping); case-
by-case fixes for each forward reference (the problem keeps returning); a dependency graph or
growth phases in version 1 (larger architecture change; issues #50, #51); a 3 × 3 grid over
the site (can lie outside the town; an absolute grid is issue #52); the whole footprint
inside a sector (a building on a boundary belongs nowhere); district rules and `encloses`
both deciding walls (two sources for one fact); dropping `encloses` (a wall's contents not
visible in one place); one shared object list to keep a global promise (schema change, and
a later bridge could not shape the streets); dropping the kind order (bridges and squares no
longer come first); requiring every road to leave the site (no castle-to-temple street); a
through road always crossing a wall twice (false for walls from water to water and for
separate walls).
Sixth round, Jeffrey on 2026-10-20 after a second independent review agent:
- A road with a `core` end ends at the core; S3 links the core to every market square with a
  main street; a road end may also name a pinned open space. This replaces "or at the market
  square" from the second round, which S0 cannot do because the market is placed in S2.
- District rules see only S0 objects, earlier districts and pinned objects; walls, gates and
  the citadel are made from the districts. A ward around a keep uses a pinned `defence`
  landmark. Several passes over the stages are a future idea (#51).
Rejected in the sixth round: ending at an unpinned market square (not placed yet in S0); only
roads to pinned markets (an unpinned market would not be connected); a pinnable citadel in
version 1 (a pinned landmark already covers it).
Seventh round, Jeffrey on 2026-10-21, the group-A questions of the cross-analysis
(documentation/research/cross-analysis/README.md; facts in data/research/, batch 1 of #74 verified the
ones these rest on where the sources were reachable):
- Core ranking: among equally important roads a road–river or road–harbour candidate comes
  before a road–road crossing (Bosker and Buringh 2017: river +1.2, Roman road +0.4), and the
  generator prints a notice when that rule decided, pointing to a finer importance level
  (#48). A road meeting the harbour is a core candidate (Vitruvius; Ordinance 112).
- Castle-first towns are decided together with #31; the 150 m centre radius stays, with a
  revisit when #27 measures real cores (no source supports a value).
- `core` becomes a constraint target; the default pack gives the market a soft
  `near: core` (road-first towns, cross-analysis core.md §3.2; no figure behind it).
- A one-road town keeps a point core; the default pack widens the road around it into a
  street market; a better representation is #76.
- Footprints: no new labels in version 1 (religious, defence, caravanserai and ropewalk
  subtypes go to #77); `cathedral` 2 : 1 (measured outlines 1.7 and 2.0); `commerce` small
  (three of three market halls); a `micro` class (1 to 9 m²) keeps real well sizes
  (2.3 to 3.6 m²) and the renderer draws a minimum size; open spaces get size ranges per
  kind (market squares 2,500 to 11,250 m²).
- A population outside the law's range of 1,000 to 200,000 is extrapolated with a warning.
- An unpinned crossing is 8 m wide and as long as the river's `width_m`, plus 5 m on each bank
  for a bridge: Claude's estimate without a source, provisional default-pack data that Jeffrey
  revisits when street widths are decided (group C). Rejected: no default (placement, collision
  search and `min_spacing` need a footprint); the road's width (street widths are not decided
  yet).
- A thirteenth landmark function, `production` (smithy, carpenter, wheelwright, mill,
  tannery, brewery, ropewalk), default small 1.5 : 1, for named workshops a GM wants on the
  map; ordinary workshops stay in `craft` districts. The default is Claude's estimate without
  a source and is pack data.
Rejected in the seventh round: production buildings under `commerce` until #77 (a named
workshop would carry the wrong function, and a later addition is a schema change); no
workshop landmarks at all (a GM's named smithy could not be placed); ranking by road
importance only (ignores the water-first evidence); a river crossing always first (a minor track's ford would beat the main road);
the harbour never a candidate, or always the core; a `core` field now (roads would end in
the wrong place without #31); a population formula for the radius (no figure to scale by);
no default market rule, or a market-form enum now (a larger schema change); a core segment
(changes every measurement that uses the core); the four religious and four defence labels,
a caravanserai and a ropewalk label (subtypes are designed once, in #77); keeping
`cathedral` at 2.5 : 1 (nave against transept, not the outline); keeping `commerce` medium;
lowering `tiny` to 2 m² or a fixed `well` label (a micro class keeps real sizes and the
renderer keeps them visible); scaling market squares with population, or no sizes until
the stage exists; silent extrapolation, or rejecting a valid spec.
Amended by ADR-059 (2026-10-28): `hard` and `weight` sit next to the rule, not in every variant.

## ADR-022 Open review conversations block a merge (2026-10-20)

Context: CodeRabbit left 72 comments on PR #35, 23 on #38 and 21 on #20 that nobody had
processed, while its status check was green. Jeffrey wants unprocessed review points to stop
a merge the way failing CI does.
Decision: the repository ruleset requires review thread resolution. Every review comment is
fixed or denied with a reply, then resolved; the merge button stays disabled while any
conversation is open. CODING_STANDARDS.md "Review hygiene" describes the procedure.
Rejected: CodeRabbit's request-changes mode with a required approval (depends on a
third-party verdict and an option name not yet verified); a GitHub Actions job that fails on
open threads (a workflow to maintain, and resolving a thread does not trigger a new run by
itself).
Consequences: open PRs #19, #20, #35 and #38 cannot merge until their comments are
processed. Applied to the ruleset on 2026-10-20, before this entry merged.

## ADR-023 Research reports keep their sources' uncertainty (2026-10-20)

Context: CodeRabbit asked the research reports on PR #35 to follow the CLAUDE.md
explicit-language rule: no hedge words, a decision owner for every proposed rule.
Decision: research reports under `documentation/research/` that report outside sources are exempt
from that rule. The folder decides what counts as a research report; Jeffrey decides, when
reviewing the PR, whether a document belongs in that folder. Where a source is approximate
or weak, the report says so in the source's own terms. The source's own wording decides;
where the report author adds a judgement of a source's strength, the report marks it as the
author's, and Jeffrey decides disputes when reviewing the PR. Documents that turn research
into decisions (ADRs, the cross-analysis, rule packs) follow the rule in full.
Rejected: applying the rule fully to research (rewriting an approximate figure as exact
misrepresents the source); a partial exemption that keeps hedges but adds decision owners
to every proposed rule in a report (decision owners belong where the decision is made).
Consequences: review comments asking a research report to remove a hedge are denied with a
reference to this entry.

## ADR-024 CodeRabbit reviews in rounds Claude starts (2026-10-20)

Context: CodeRabbit reviewed every push and paused itself after five reviewed commits (its
default), so on #20 and #39 the status read "Review paused" and a commit went unreviewed
while its check showed green.
Decision: `.coderabbit.yaml` sets `reviews.auto_review.auto_incremental_review: false`.
CodeRabbit reviews a PR automatically only when it is opened. A round is: Claude processes
every comment of one review (ADR-022), including comments listed outside the diff, pushes
the fixes in as many commits as they take, then comments `@coderabbitai review` once. Rounds
repeat until a review adds nothing new. Claude decides when that is reached and when a
commit only merges `main`; Jeffrey overrules either in the PR and decides whether to merge
after the last round. The same PR adds the ADR-023 research exemption to CodeRabbit's
`documentation/**` instructions.
Rejected: turning the pause off (`auto_pause_after_reviewed_commits: 0`; reviews every push,
including half-finished work, and uses more of the rate limit); keeping the default pause of
five (a pause at an unpredictable moment, and a green check on an unreviewed commit); a
lower pause such as one or two (the same manual tagging, with the pause still surprising); a
tag after every commit (reviews half a batch of fixes).
Consequences: a "Review paused" or untriggered status is never read as approval; a merge
waits for a completed review after the last round of fixes. A commit that only merges
`main` into the branch needs no new round, because `main` was reviewed in its own PRs.
Stop rule (Jeffrey, 2026-10-21, after the fact PRs #54–#60 kept producing new Minor points
each round, many outside the diff): after three rounds on a PR, the remaining Minor and
Trivial points go into one follow-up issue per PR, and their conversations are resolved with
a reply naming that issue. Major and Critical points are always fixed before a merge.
Jeffrey decides the merge. Rejected: rounds until CodeRabbit finds nothing (each round of
fixes is new text for it to read, so the count did not reach zero); fixing one more round
without a new review (unreviewed changes).
Replaced 2026-10-26 by ADR-040 (Jeffrey): CodeRabbit reviews only when Jeffrey asks; the
rounds and the stop rule no longer apply.

## ADR-025 Research facts as YAML in git, queried through generated SQLite (2026-10-20)

Context: the research reports (#34, #35, #38, #28) hold hundreds of figures in prose, with
conflicts between reports and corrections in verification reports. Jeffrey wants them
cross-analysed and kept as data, so that generator defaults can cite them.
Decision: Jeffrey chose the hybrid setup on 2026-10-20. Facts live as YAML under
`data/research/` (`sources.yaml`, `units.yaml`, `quantities.yaml`, `facts/<topic>.yaml`),
one record per fact with source, locator, status and the report it came from; the format is
in `data/research/README.md`. `analysis/validate_facts.py` checks ids, references, units
against quantities, statuses and report paths; CI runs it and its unit tests on Windows and
Linux. `analysis/build_facts_db.py` writes `output/facts.sqlite`, git-ignored and never edited.
Python 3.12 with PyYAML 6.0.3 as the only dependency, under `analysis/` only. Superseded
facts stay with `superseded_by`; the prose reports stay unchanged. The cross-analysis fills
the facts one topic per PR and ends each topic with what it means for the spec; Jeffrey
decides those consequences.
Rejected: Markdown reports only (figures cannot be compared or queried); CSV files (no
nesting, no comments, fragile quoting for citations); PostgreSQL or another server (a
service to run and back up, while the whole dataset fits in one file); SQLite as the source of truth (binary diffs, no
review in a PR); Datasette as a dependency (optional browsing only).
Consequences: every new research figure that a decision cites becomes a fact first. A
generator default that rests on research names the fact ids it rests on.
Review of fact PRs (Jeffrey, 2026-10-21): CodeRabbit skips the per-topic fact, source, unit
and quantity files, because it cannot check a figure against its source and the validator
already checks their structure; it reviews the cross-analysis reports. An independent agent
checks a sample of 20 facts per topic against the report each fact cites. Rejected: CodeRabbit
on every file (hundreds of comments on data it cannot verify, and its hourly review limit);
sampling agents only (the reports turn research into decisions and need a full review).
Format, second version (Jeffrey, 2026-10-21, after the sample check found 15 errors in 120
facts): facts gain `approximate`, `year_basis` (closed list, required with years),
`year_approximate`, `source_via` and `disputes` (both sides must list each other; status
`disputed` requires at least one). The database gains the columns and a `disputes` table.
Rejected: keeping estimates, year meaning and disputes in `note` (free text, easy to drop,
not checkable); one-sided `disputes` (the sample found one-sided disputes); approximate years
as a `year_basis` value (then the basis of an approximate year is lost); invented ranges for
approximate years (the boundaries would not come from the source).
Year basis, two more values (Jeffrey, 2026-10-21, after the repair round gave the same case
two different values): `depicted`, the moment or period a plan or reconstruction shows; and
`valid_until`, a figure known to hold until that year with no known start, whatever changed
it afterwards ("before 1634", "until abandoned c. 1837"), recorded with `year_to` only. It
was first named `ended`; Jeffrey renamed it because the point is that the figure is certain
up to that year, not that something ended. Rejected names: `ended`, `until` (vague on its
own), `last_attested` (suggests nothing is known afterwards), `before` (misses "until
abandoned"); and a separate `before` value next to it (two values for one meaning). Rejected: filing depictions under `built` or `plan_date` (two
topics did, so a query on either mixed them up); dropping end dates (they place a figure in an
era, which the per-era presets need).

## ADR-026 A proof-of-concept slice before the full spec (2026-10-21)

Context: the build order (ARCHITECTURE.md §9) reaches the first image at milestone 2, after
the whole spec and its validation (milestone 1). Jeffrey wants a first proof of concept as
soon as the documentation is done, to see the pipeline work end to end.
Decision (Jeffrey): milestone 0b, after the workspace skeleton (milestone 0), is a thin
vertical slice: the spec subset that S0 roads need, the `geom` facade (ADR-020), S0 road
courses with the town core and road–river crossings, and an SVG plus PNG of them. Every rule
still holds: one small PR per issue, a ten-line design and Jeffrey's yes before each code
step, unit, property and golden tests, and a PNG Jeffrey looks at. Milestone 1 then completes
the spec on top of the slice; nothing in the slice is thrown away. The road course algorithm
in the slice is the simplest one the spec allows; the least-cost courses of REQUIREMENTS.md
F10 replace it at milestone 5. A PNG needs a rasteriser dependency (`resvg`, which
ARCHITECTURE.md §7 names for PNG output): it sits behind a facade in `citymap-render`, and
Jeffrey approves it with its own ADR in the PR that adds it.
Rejected: following §9 unchanged (the first image comes after the full spec and validation);
a throwaway prototype on a spike branch (fast, but without tests or review, and its code
would be rebuilt); SVG only without a PNG (the definition of done asks for a PNG Jeffrey
looked at).
Consequences: ARCHITECTURE.md §9 gains milestone 0b; GitHub gets a milestone "0b Proof of
concept" with one issue per smallest testable piece; milestone numbers 1 to 10 keep their
meaning.

## ADR-027 Dependency licences checked by cargo deny (2026-10-21)

Context: ADR-012 licenses the project MIT OR Apache-2.0 and promises that `cargo deny`
checks dependency licences in CI. A copyleft crate pulled in several levels deep would
change what the project may be distributed under, and nobody reads every transitive
licence by hand.
Decision: Jeffrey approved on 2026-10-21. `deny.toml` at the repository root. Allowed
licences: MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception, BSD-2-Clause, BSD-3-Clause, ISC,
Zlib, Unicode-3.0, CC0-1.0; any other licence fails the check, including GPL, LGPL, AGPL and
MPL in every version. Sources: crates.io only; git sources and other registries fail.
Wildcard versions (`*`) fail; path dependencies between our own crates are exempt;
cargo deny grants that exemption only to unpublished crates, so the workspace sets
`publish = false` (ADR-015: nothing is released). Two
versions of one crate in the tree give a warning, not a failure. RustSec advisories fail;
yanked crates give the default warning. CI runs `cargo deny check` on the Linux job only, through
`EmbarkStudios/cargo-deny-action` pinned by commit SHA (v2.1.1); the action is a Linux
container and the result does not depend on the platform. Adding a licence to the list
needs a new entry here.
Rejected: allowing MPL-2.0 (weak copyleft with file-level obligations to publish changes to
those files); no automated check (a copyleft crate deep in the tree would go unnoticed);
denying multiple versions (common in the ecosystem and outside our control; a warning is
enough to notice it); running the check on both CI jobs (the same result twice).
Consequences: every new dependency passes `cargo deny check` before merge. With no
third-party dependencies yet the check passes trivially; it guards future additions.

## ADR-028 serde for spec and model types; serde_json and proptest for tests (2026-10-21)

Context: issue #11 adds the `Metres` newtype (`citymap-core::units`), which owns
fixed-precision serialisation (CODING_STANDARDS.md "Rust conventions"). Spec and model
types need one serialisation contract that YAML, JSON and snapshot tests all share, and
ARCHITECTURE.md §8 requires property tests with `proptest`.
Decision (Jeffrey, 2026-10-21): three dependencies, each pinned to an exact version.
- `serde = { version = "=1.0.229", default-features = false }`, a normal dependency of
  `citymap-core`. `Metres` implements `Serialize` and `Deserialize` by hand, so the
  `derive` feature is off; `std` is off because `Metres` needs nothing from it. Turning
  on `derive`, `std` or `alloc` later (spec types holding `String` or `Vec` need one of
  the last two) is a feature change recorded as a new line in this entry.
- `serde_json = "=1.0.151"`, a dev-dependency of `citymap-core`, used only in tests to
  check that a value survives serialisation with the same bits.
- `proptest = "=1.11.0"`, a dev-dependency of `citymap-core`, with default features.
All three are MIT OR Apache-2.0, and so is every crate they pull in, or it offers one of
those licences as an option. Each version was published at least two weeks before
2026-10-21; newer releases of `serde_json` (1.0.152 to 1.0.154) and `proptest` (1.12.0)
were younger than that and were not chosen.
serde gets no facade (the facade preference of ADR-020): serde is a data-format contract,
expressed as trait impls and derives on our own types, not a library whose functions the
generator logic calls. A facade would wrap traits that every type must implement directly.
Rejected: writing our own parser and serialiser (far more code, and every format crate
would need its own adapter); `quickcheck` instead of `proptest` (ARCHITECTURE.md §8 names
`proptest`, and `proptest` shrinks a failing input to a smaller one more reliably); the
latest `serde_json` and `proptest` releases (less than two weeks old on 2026-10-21).
Consequences: the YAML crate from "Open decisions" must work with `serde` 1.x. A `serde`,
`serde_json` or `proptest` version change is a new ADR line that Jeffrey approves.
Amended 2026-10-25 (#94, Jeffrey approved the plan): `citymap-core` turns on the `serde`
features `derive` (the specification types derive `Serialize` and `Deserialize`) and
`alloc` (their `String` fields); `std` stays off. `citymap-cli` gets `serde = "=1.0.229"`
without default features, for the trait bounds of its YAML facade, and
`proptest = "=1.11.0"` as a dev-dependency for the round-trip property test.
Amended 2026-10-26 (#99, Jeffrey approved the plan in batch 1): `insta = "=1.49.0"` with the
`json` feature, a dev-dependency of `citymap-command-line`, for the golden snapshot tests of
ARCHITECTURE.md §8. Apache-2.0; published 2026-10-03, more than two weeks before. Rejected
by Claude: comparing JSON against a hand-kept file (§8 names `insta`, and `cargo insta
review` is how Jeffrey accepts a change). The model types derive `Serialize` only.
Confirmed 2026-10-27 (#111, Jeffrey): serde keeps no facade. The experiment of 2026-10-25,
a scratch workspace outside the repository: serde can be routed through a module of our own
with `#[serde(crate = "…")]` on every derive, but the derives and `#[serde(...)]` attributes
on our types stay serde's, so only the import path moves. Rejected by Jeffrey: that
re-export facade on all 25 derives (our types still depend on serde's derives).

## ADR-029 thiserror for library error types, without a facade (2026-10-22)

Context: CODING_STANDARDS.md "Rust conventions" says library crates use `thiserror` enums
for errors. `UnitError` (issue #11) is the first library error; the first draft of PR #82
wrote its `Display` and `std::error::Error` implementations by hand, and CodeRabbit
flagged the mismatch.
Decision (Jeffrey, 2026-10-22): `thiserror = "=2.0.21"`, a normal dependency of
`citymap-core` with default features. Every error enum in a library crate derives
`thiserror::Error` and states its message in an `#[error("...")]` attribute on each
variant. 2.0.21 is MIT OR Apache-2.0 and was published on 2026-09-23, more than two
weeks before 2026-10-22. It pulls in `thiserror-impl`, `proc-macro2`, `quote` and `syn`
(all MIT OR Apache-2.0) and `unicode-ident` ((MIT OR Apache-2.0) AND Unicode-3.0); every
one of those licences is on the ADR-027 allow list.
`thiserror` gets no facade, an exception to the facade preference of ADR-020: it is a
derive macro, which writes the `Display` and `Error` code into our own types at compile
time. The generator never calls a `thiserror` function, so a facade would have nothing
to wrap, and the generated code only uses the standard library.
Rejected: hand-written `Display` and `Error` implementations (about ten lines of
boilerplate per error enum, and CODING_STANDARDS.md would need to change); `thiserror`
1.x (superseded by 2.x); `snafu` (a larger API built around context selectors, which
this project does not need).
Consequences: a `thiserror` version change is a new ADR line that Jeffrey approves.
Added 2026-10-25 in #94 (Jeffrey, after CodeRabbit's review): `thiserror = "=2.0.21"` in
`citymap-cli`, whose library part (ADR-036) counts as a library crate under
CODING_STANDARDS.md. `YamlError` is a thiserror enum holding the YAML crate's message and,
when reading, its line and column copied into our own `TextPosition`. Rejected: the
hand-written `Display` and `Error` of #94's first commit (the reason above); the message
alone (a program could not use the line and column); keeping `serde_saphyr`'s error inside
(its type would leave the facade, against ADR-034 and ADR-035).
Confirmed 2026-10-27 (#111, Jeffrey): thiserror keeps no facade. The experiment of 2026-10-25,
a scratch workspace outside the repository: thiserror can be routed through a module of our
own only by naming its hidden internal module, which thiserror-impl 2.0.21 builds as
`__private` plus the patch version (`__private21`), so the path changes with every patch
release. Rejected by Jeffrey: that hidden path; dropping thiserror for hand-written `Display`
and `Error` (the code this entry replaced). CODING_STANDARDS.md "Naming" lists the exception.

## ADR-030 Id derivation, kinds and text form (2026-10-22)

Context: issue #6 adds `citymap-core::id::Id`, the stable id every stage output carries
(ARCHITECTURE.md §5). §5 fixes the inputs (kind, parent ids, stable keys) but not how they
are hashed, how a kind is represented, or how a parcel id looks.
Decision (Jeffrey, 2026-10-22):
- `Id` holds an `IdKind` and a `u64` hash. `IdKind` is a closed enum: node, street, block,
  parcel, landmark, district, open space, crossing, road, river. Each kind has a fixed tag
  (1 to 10); the tag, not the enum order, goes into the hash and the ordering, so a new kind
  is appended with the next tag and no existing id changes.
- The hash starts at 0 and absorbs one 64-bit word at a time with `mix64(state ^ word)`
  (the SplitMix64 finaliser, ADR-018): the kind tag; the number of parents; each parent's
  tag and hash; the number of keys; each key as its byte length followed by its UTF-8 bytes
  in 8-byte little-endian words, the last one padded with zeros. The length words keep
  `["ab", "c"]`, `["a", "bc"]` and `["abc"]` apart.
- Callers pass parents and keys in a canonical order (street: sorted endpoint ids); the
  order is part of the id.
- Ids sort by kind tag, then by hash. The text form is `kind:` plus 16 lower-case hex
  digits, for example `landmark:0b3a1c74f76182bc`.
- A parcel id is the same shape as every other id: kind parcel, the block as parent, the
  parcel number as key. This replaces the `block_id:k` form in §5.
Rejected: kinds as free strings (a typo silently makes a new kind; constraint kinds are a
closed enum for the same reason, ADR-017); deriving the ordering from the enum order (inserting a kind would reorder every
golden); concatenating keys without lengths (different keys collide); a general-purpose
hash crate such as `xxhash` or `fnv` (a new dependency for a few lines, and a version change
could alter every id); the readable `block_id:k` parcel form (a second id shape that every
consumer would have to parse).
Consequences: changing the absorption order, a tag or the text form changes every id and
every golden snapshot, and needs a new ADR entry. Serialising an `Id` is decided when stage
output is first written as JSON.
Amended 2026-10-26 (#99, proposed by Claude, confirmed by Jeffrey at stage 6): an `Identifier`
serialises as its text form, `kind:` plus 16 hex digits, the same string `Display` writes.
Rejected by Claude: an object `{kind, value}` (two fields to read where one string is
enough); the bare 64-bit number (loses the kind, and JSON readers round numbers above 2^53).

## ADR-031 Duplicate-id check with a BTreeSet; HashMap and HashSet banned (2026-10-22)

Context: ARCHITECTURE.md §5 says two objects with the same id in one stage output is an
error, checked by a debug assertion and a property test (issue #7). The check needs a set
to remember the ids it has seen. CODING_STANDARDS.md allowed `HashMap` for lookups whose
order never leaks, which leaves every use of a hash collection to the reviewer's judgement.
Decision (Jeffrey, 2026-10-22; the check design on Claude's proposal, the `BTreeSet` and the
ban chosen by Jeffrey, the workspace-wide scope of the ban decided by Jeffrey on Claude's
proposal):
- `id::check_unique(&[Id])` walks the ids once, inserts each into a `BTreeSet`, and returns
  `DuplicateId` naming the first id that is already in the set. The set lives only for one
  call; there is no registry of all ids, because uniqueness holds per stage output and a
  shared registry would be hidden state in a pure core.
- `id::debug_assert_unique(&[Id])` panics with the `DuplicateId` message in debug builds;
  release builds skip it, as §5 says. No stage exists yet; every stage, in the PR that
  builds it, calls it on its output.
- `std::collections::HashMap` and `HashSet` are banned through `clippy::disallowed_types`
  (`clippy.toml`, lint level in the workspace `Cargo.toml`). The ban covers every crate in
  the workspace: the render and export crates write output too, and one shared
  `clippy.toml` keeps a single list of banned methods and types.
Rejected: `HashSet` for this check (constant-time lookup and safe here, because the check
never iterates the set; rejected so that one rule covers the whole workspace and Clippy,
not a reviewer, enforces it; a `BTreeSet` lookup is about 14 comparisons for 10,000 ids);
keeping the per-use judgement of CODING_STANDARDS.md (a misuse that leaks iteration order
breaks determinism and is easy to miss in review);
banning hash collections in `citymap-core` only (a second `clippy.toml` in that crate,
which must repeat the shared banned-methods list, because Clippy reads one file per crate); one registry of every id ever created
(the same landmark id appears in several stage outputs on purpose, and a registry is
shared mutable state, which hard rule 1 forbids); sorting a copy of the ids and comparing
neighbours (it loses which duplicate came first); checking in release builds too (§5 asks
for a debug assertion).
Consequences: a crate that needs a hash collection later needs a new ADR entry and a
scoped `#[expect(clippy::disallowed_types)]` with its reason.

## ADR-032 rand_pcg version, the RngStream facade and stream seeding (2026-10-22)

Context: issue #9 adds `rng_for`, the per-object random stream of ADR-018. ADR-018 chose
`Pcg64Mcg` from `rand_pcg`, pinned to an exact version, but not the version, how the
generator is exposed, or how a 64-bit mixed seed becomes its 128-bit state.
Decision (Jeffrey, 2026-10-22, on Claude's proposal):
- `rand_pcg = "=0.10.2"`, a normal dependency of `citymap-core` with default features. It is
  MIT OR Apache-2.0, was published on 2026-04-11, and pulls in `rand_core` 0.10.1 (MIT OR
  Apache-2.0). `rand_core` is used through `rand_pcg`'s re-export, so it is not a direct
  dependency.
- `rng::rng_for(seed: Seed, stage: &str, id: Id) -> RngStream`. `Seed` wraps the `u64`
  master seed (the newtype rule of CODING_STANDARDS.md). `RngStream` is our facade: it holds
  the `Pcg64Mcg` privately, offers only `next_u64`, and is not `Clone`, so no two users share
  one stream. No other module names `rand_pcg`.
- The stage label (`"placement"`, `"pack:<id>"`) becomes the stage salt through the same
  length-prefixed byte hashing as id keys (ADR-030); those helpers moved from `id` to `rng`.
- The 128-bit state is `narrow << 64 | mix64(narrow)`, where `narrow` is
  `splitmix64(seed, salt, id.value())`; `Pcg64Mcg::new` sets the low bit, as PCG requires.
- The first three draws for seed 1, stage `placement`, landmark `market` are pinned in a
  test and were cross-checked with an independent Python implementation of `Pcg64Mcg`.
Rejected: returning `Pcg64Mcg` directly, as issue #9 first said (breaks the facade rule;
every stage would depend on `rand_pcg`); `SeedableRng::seed_from_u64` (its expansion lives
in `rand_core` and could change in an upgrade, changing every golden); a bare `u64` seed
(the newtype rule); a closed enum of stages (pack streams need a label per pack id);
`rand_pcg` 0.9 (superseded; 0.10.2 is more than two weeks old).
Consequences: a `rand_pcg` version change, or any change to the seeding, changes every
golden snapshot and needs a new ADR entry. `proptest` still brings in `rand_core` 0.9 as a
test-only dependency, so the lock file holds two `rand_core` versions; `cargo deny check`
passes with no warning about it.

## ADR-033 Our own unit-float and bounded-integer draws (2026-10-22)

Context: ADR-018 decided that the two distributions the generator needs are written in
`citymap-core::rng`, so a `rand` upgrade cannot change goldens; issue #10 builds them.
Decision (Jeffrey, 2026-10-22, on Claude's proposal):
- `RngStream::next_unit_f64()`: the top 53 bits of one draw times 2^-53, giving a value from
  0 up to but not including 1. 53 bits is the precision of an `f64`, so every result is
  exact; only a shift and a multiplication are used, which give the same bits on every
  platform (ADR-020).
- `RngStream::next_below(bound: NonZeroU64)`: Lemire's multiply-and-reject method (Lemire
  2019, "Fast Random Integer Generation in an Interval"): the 128-bit product of a draw and
  the bound; its high half is the result unless its low half falls in the uneven remainder
  `2^64 mod bound`, in which case the stream draws again. Every value is equally likely.
  `NonZeroU64` makes a bound of zero impossible to write, so there is no error case.
- No signed range: a signed whole-number range is `next_below(n)` minus an offset, and
  signed decimal ranges are a scaled `next_unit_f64`. Issue #88 holds the idea of adding
  `next_between(low, high)` when a stage needs it (Jeffrey, 2026-10-22).
- Known answers for both methods were cross-checked with an independent Python
  implementation; one test pins a bound where the first three draws are rejected.
Rejected: `rand`'s distributions (ADR-018: their output changed between versions); `x % n`
(small values come up more often when `n` does not divide 2^64); `(next_unit_f64() * n)`
rounded down (the same unevenness, through a float); dividing by 2^64 - 1 or using 64 bits
for the float (rounding makes some values more likely and can produce 1.0); a `u64` bound
with a panic or error on zero (a type that cannot be zero removes the case).
Consequences: changing either method changes every golden snapshot and needs a new ADR
entry. One `next_below` call can use more than one draw of the stream.

## ADR-034 serde-saphyr reads and writes spec YAML (2026-10-24)

Context: spec files are YAML (ARCHITECTURE.md §2). `serde_yaml` is archived upstream, and
milestone 0b needs a YAML crate for `specifications/poc.yaml` (issue #93), earlier than the
milestone 1 that "Open decisions" planned.
Decision (Jeffrey, 2026-10-24, on Claude's proposal): `serde-saphyr = "=2.0.0"`, with
default features (`serialize` and `deserialize`), a normal dependency of `citymap-cli` only,
which owns YAML parsing (ARCHITECTURE.md §2). The generator code calls it only through a
facade module in `citymap-cli` with our own error type (the facade preference of ADR-020).
The dependency is added in #94, the first issue that reads YAML.
- Exception to the two-week rule: 2.0.0 was published 2026-10-13, eleven days before this
  entry. Jeffrey chose it over 1.3.0 so the project starts on 2.x and never migrates from
  1.x; no 2.0.x patch release existed on 2026-10-24.
- Licence: MIT OR Apache-2.0. `cargo deny check` with this repo's `deny.toml` passed for
  a scratch crate using `serde = "=1.0.229"` and `serde-saphyr = "=2.0.0"`: advisories,
  bans, licences and sources all ok.
- Maintenance: releases 1.1.0 to 2.0.0 between 2026-08-15 and 2026-10-13.
- `unsafe`: `serde-saphyr` and its parser `granit-parser` both declare
  `#![forbid(unsafe_code)]` and contain no `unsafe` blocks. Some of their dependencies
  (for example `smallvec`, `simdutf8`, `encoding_rs`) use `unsafe`.
- wasm32: the upstream CI builds for `wasm32-unknown-unknown` and `wasm32-wasip1`. Not built
  in this repo: the wasm32 target is not installed here.
- Scratch test (2026-10-24, not committed): a spec-shaped struct with
  `#[serde(deny_unknown_fields)]` survived spec -> YAML -> spec unchanged; an unknown key,
  a duplicate key and an unknown enum value were each an error naming line and column;
  the value `no` stayed the string `"no"` (YAML 1.2, not a boolean).
Rejected: `serde-saphyr` 1.3.0 (a 1.x -> 2.x migration later); `yaml_serde` 0.10.7 (the
YAML organisation's continuation of `serde_yaml`, but built on `libyaml-rs`, a machine
translation of C with about 240 `unsafe` uses); `serde_yaml_ng` 0.10.0 (no release since
2024-05, MIT only, built on `unsafe-libyaml`, which RustSec lists as unmaintained,
RUSTSEC-2024-0449); `serde_yml` (unsound and unmaintained, RUSTSEC-2025-0068);
`serde_norway` (no release since 2024-12, built on `unsafe-libyaml`); the archived
`serde_yaml`.
Consequences: a version change of `serde-saphyr` is a new line in this entry that Jeffrey
approves.
Added 2026-10-25 in #94: `serde-saphyr = "=2.0.0"` in `citymap-cli`, called only from its
`yaml` facade module (`from_text`, `to_text`, `YamlError`).
ADR-021's scratch test of `#[serde(flatten)]` ran on `serde_yaml_ng`, not on
`serde-saphyr`; ADR-021's rule (no `#[serde(flatten)]` in spec types) stays as written.
Corrected 2026-10-25 (Claude): the wasm32 sentence above is wrong. The target is installed
for the project toolchain 1.99.1 (rust-toolchain.toml), not for the default `stable`
toolchain, which is where the first check ran. A scratch crate with `serde-saphyr = "=2.0.0"`
built for `wasm32-unknown-unknown` with 1.99.1 without errors on 2026-10-25.

## ADR-035 Names are full words (2026-10-25)

Context: issue #94 introduced a type named `Spec`. Jeffrey asked for full words: autocomplete
makes length free, and readable names matter more than short ones (2026-10-24).
Decision (Jeffrey, 2026-10-24 and 2026-10-25; the boundary list proposed by Claude):
- Full words in our own Rust names, document text, file and folder names, and YAML keys.
  This includes the YAML key `id` (becomes `identifier`), the unit suffixes `_m` and `_deg`
  (become `_metres` and `_degrees`) and the folder `docs/` (becomes `documentation/`).
- Stays short: Rust keywords, macros and standard-library names, which cannot be renamed
  (a type alias would leave `u64` in literals, compiler messages and documentation, so the
  code would mix two names for one thing); names of external crates; the format names
  YAML, JSON, SVG and PNG (Jeffrey); process identifiers (ADR numbers, issue and PR numbers,
  `T0` to `T9`, `GM?`); folder and file names a tool requires (`src/`, `.github/`,
  `Cargo.toml`).
- A function implementing a published algorithm gets a name for what it does, and its doc
  comment names the algorithm (Jeffrey): `mix64` becomes `mix_seed`, `splitmix64` becomes
  `stream_seed`.
- External libraries sit behind facades with full-word names (Jeffrey). A library without
  a facade needs Jeffrey's exception in an ADR entry; serde (ADR-028) and thiserror
  (ADR-029) are such exceptions until #111 decides whether they can be wrapped.
- Older ADR entries are not edited: they are history and keep the names of their time.
- The renames are separate PRs: existing code (#112), documents, files and folders (#113),
  YAML keys (#114, a schema change that amends ADR-021). New code uses full words from
  this entry on.
Rejected: Rust's usual short names (`rng`, `id`; common in the ecosystem, but a reader
must know the convention to read them, and autocomplete removes the typing they save);
full words in new code only (two naming styles side by side for months); renaming only
`Spec` (the same question returns with every type); format names in full (Jeffrey: YAML and JSON are their real names); keeping
algorithm names such as `splitmix64` as function names (a proper name says where the code
comes from, not what it does; the doc comment keeps that link); type aliases for Rust's own
names (see above).
Consequences: CODING_STANDARDS.md "Naming" holds the rule and its reviewer test. Until #112,
#113 and #114 are merged, existing short names remain and are not a review finding.
Amended 2026-10-25 (Jeffrey; #120): the rule covers our Python names in `analysis/` too, not
only Rust names. Python's own names (`self`, `_`, standard-library names) and SQLite, a product
name, stay as they are. Rejected: Python outside the rule with an explicit exception (two
naming styles in one repository).
Amended 2026-10-25 (Jeffrey, on Claude's proposal; #113): file paths inside old ADR entries
are updated when a file or folder moves (`docs/` to `documentation/`), because a path points
at a file and is not a name of its time; the rest of the old text stays. Rejected: leaving old
paths as they were (seven links would lead nowhere).

## ADR-036 The command-line crate has a library part (2026-10-25)

Context: the YAML facade of #94 lives in `citymap-cli`, a binary crate. Until `main` reads a
file (#105), only tests call the facade, so the compiler reports it as unused code and
`clippy -D warnings` fails.
Decision (Jeffrey, 2026-10-25, on Claude's proposal): `citymap-cli` has a library target,
`src/lib.rs`, next to its binary `src/main.rs`. The library holds the facades and file
handling (`pub mod yaml` first); the binary calls them. Public items of a library are never
reported as unused, and integration and golden tests in `crates/citymap-cli/tests/`
(ARCHITECTURE.md §8) can only call a library, not a binary.
Rejected: `main` calling the facade now (pulls part of #105 into #94); an `expect(dead_code)`
on the module until #105 (a lint exception at a use site, which CODING_STANDARDS.md
forbids); a separate facade crate (rejected by Claude, not offered: one more crate for
one module).
Consequences: nothing outside `citymap-cli` depends on its library; ARCHITECTURE.md §2's rule
"nothing depends on `cli`" still holds.

## ADR-037 YAML keys in full words: city file and research data (2026-10-25)

Context: ADR-035 makes YAML keys full words. The city-file format (ADR-021) and the
research data (ADR-025) still used `id`, `_m`, `_deg`, `metres_per_km`, `min` and `max`.
Decision (Jeffrey, 2026-10-25, on Claude's proposal; issue #114):
- City file: `id` becomes `identifier`; every `_m` key becomes `_metres` (`extent_metres`,
  `width_metres`, `depth_metres`, `radius_metres`, `height_metres`, `length_metres`,
  `within_metres`, `beyond_metres`, `reuse_within_metres`, `centre_radius_metres`);
  `rotation_deg` becomes `rotation_degrees`; `metres_per_km` becomes
  `metres_per_kilometre`. Rule packs follow: their `id` key becomes `identifier`.
- The schema version stays 1: no city file existed on 2026-10-25 (the vault has no
  `Maps/` folder yet), so no file breaks.
- Research data (Jeffrey chose to include it): `id` becomes `identifier`, `min` becomes
  `minimum`, `max` becomes `maximum`, in every file under `data/research/`; the SQLite
  columns follow (`identifier`, `minimum`, `maximum`, `base_minimum`, `base_maximum`), and so
  do the validator messages. A script renamed 3,240 keys; a comparison of all 30,130 values
  before and after found every value unchanged.
- Never changed (Jeffrey): values that come from sources, such as quotes, notes, place
  names, citations, URLs and locators.
- Added to ADR-035's stays-short list: the SI unit symbols used as unit identifiers (`m`,
  `km`, `m2`, `ha`, `km2`, `people_per_ha`, `people_per_km2`), because they are the official
  symbols (Jeffrey); the key `url`, an acronym like YAML (Claude, in the plan Jeffrey
  approved).
- History keeps the old names: old ADR entries and specification-version-1.md section 6, Jeffrey's
  answers of 2026-10-20 (Claude, applying ADR-035's history rule).
- Python variable names in `analysis/` are not renamed: ADR-035 covers our Rust names,
  documents, file and folder names and YAML keys, not Python code.
Rejected by Jeffrey: SI unit symbols in full (`hectare`, `people_per_hectare`; 1,585 value
changes for names that are already international standards); leaving the research data as
an exception (two key styles in one repository); a separate issue for the research data.
Rejected by Claude in the approved plan: schema version 2 (no version-1 file exists that a
reader would need to tell apart).
Consequences: #95 builds `site.extent_metres` directly. Any query on `output/facts.sqlite`
uses the new column names.

## ADR-038 Two length types: SignedLength and Length (2026-10-25)

Context: issue #83. `Metres` (ADR-028) was signed: it holds positions measured from the site's
south-west corner and steps between points, both of which can be negative. Widths, sizes and
distances are never negative, and the first of them (`width_metres` of a river, #95) arrived.
Decision (Jeffrey, 2026-10-25, on Claude's proposal; the names are Jeffrey's choice):
- Every value in the model is in metres; type names say what a value is, not its unit.
- `SignedLength` (the former `Metres`, renamed): one signed number, for the x and y of points
  and of vectors (steps between points).
- `Length`: zero or more, for widths, sizes and distances. `Length::new` rejects a value
  below zero with `UnitError::Negative` and never flips it, so a mistyped `-18` in a file is
  an error, not a silent 18. Negative zero becomes `0.0`.
- `SignedLength::absolute` gives the size of a signed length as a `Length`; that is where a
  sign is removed on purpose.
- Both share the checks of ADR-020: finite, within `MAXIMUM_ABSOLUTE_METRES`, rounded to
  the centimetre, compared with `total_cmp`, serialised as a plain number.
Rejected: one signed type with a check at every place that reads a size (option a of #83; a
forgotten check goes unnoticed; Jeffrey); `Coordinate` as the name of the signed type (a
coordinate is a position, not a step between points; Jeffrey); `Metres` plus
`PositiveMetres` (two names for one unit, and "positive" excludes zero; Jeffrey); a macro to
share the trait implementations (ADR-021: no macros that hide code from the reviewer; Claude).
Consequences: closes #83. ADR-028's `Metres` is now `SignedLength`; older entries keep the
old name. The geometry facade (#98) builds `Point` from two `SignedLength` values; a `Vector`
type follows when a calculation needs one.
Amended 2026-10-26 (#99, Jeffrey at stage 6): JSON writes a length in the shortest form that
reads back as the same value (`1200.0`, `4.5`), which `serialize_f64` already does; the
centimetre rounding makes it byte-stable. ARCHITECTURE.md §3 and §5 said "fixed decimal
precision" and now match the code. Rejected by Jeffrey: always two decimals (`1200.00`; own
serialisation code for no gain in stability); a follow-up issue (leaves the documents wrong).

## ADR-039 S0 river courses: straight lines between edge stretches (2026-10-26)

Context: #99 builds the first stage. A river names its ends by compass region
(`from`, `to`); the issue left open where on an edge stretch a course starts.
Decision (Jeffrey, batch 1 of milestone 0b): the site's edge is split into eight stretches of
equal length, one per compass direction and centred on it: north is the middle half of the
north side, north-east the last quarter of the north side plus the first quarter of the east
side, and so on round the site. A river's course is a straight line from the middle of its
`from` stretch to the middle of its `to` stretch: the side's middle for north, east, south and
west, the corner for the diagonals. The river's identifier is `Identifier::new(River, [],
[identifier])`. `site::run` calls `identifier::debug_assert_unique` on its output.
Confirmed by Jeffrey at stage 6: `Centre` maps to the site's middle and needs no case of its
own; a river that rises on the site, as at Wardat Sha's spring, is a future idea (#130).
`site::run` takes only the specification and returns `SiteOutput` without `Result`, because
S0 in milestone 0b draws no random number and cannot fail; the `Ctx` and `StageError` of
ARCHITECTURE.md §4 arrive with the first stage that needs them.
Rejected in the batch Jeffrey approved, reason by Claude: a seeded point within the stretch
(randomness the first picture does not need). Rejected by Jeffrey at stage 6: the full §4
form now (an empty `Ctx`, a `StageError` and a `Result` that do nothing yet); a debug panic on
`Centre` until #97.
Consequences: closes #99; #104 draws these courses. Moving a course off the stretch middle
later changes every snapshot that holds a river.

## ADR-040 Seven stages per issue; CodeRabbit on request (2026-10-26)

Context: Jeffrey set a fixed workflow per issue and called CodeRabbit a nice-to-have, not a
requirement.
Decision (Jeffrey): every issue goes through seven stages: 1. Claude picks up the issue and
discusses it with Jeffrey; 2. Claude writes the code; 3. Claude reviews it, and one agent
started without context reviews it; 4. Claude cuts as much code as possible while keeping
the core functionality; 5. Claude reviews again; 6. Claude and Jeffrey review it together;
7. Claude opens the PR. `.coderabbit.yaml` sets `reviews.auto_review.enabled: false`;
CodeRabbit reviews a PR only when Jeffrey comments `@coderabbitai review`, with the review
instructions in that file. Claude runs the local CodeRabbit command line when time and quota
allow, and never waits for it (Jeffrey, 2026-10-25).
Proposed by Claude, confirmed by Jeffrey at stage 6 (2026-10-26): stage 1 ends with the ten-line
design and Jeffrey's yes; Claude starts the stage 3 agent and gives it the diff and the
documents, never Claude's conclusions; stage 6 happens in the conversation and Jeffrey
decides on the cuts there; "stage", because the glossary uses "step" for one PR; the file
cannot limit who triggers a review, so Claude never posts `@coderabbitai review`.
Rejected by Jeffrey: CodeRabbit as a required review on every PR (the rounds of ADR-024);
removing CodeRabbit completely; keeping its automatic review on every new PR as optional.
Consequences: replaces ADR-024. ADR-022 stays: any review comment, from CodeRabbit or a
person, is fixed or denied and resolved before a merge. Jeffrey's PR review and merge
(ADR-014) stay after stage 6.
Amended by ADR-073 (2026-11-23): pre-flight check, plan file, file limit and hand-back; the
pick-up-issue skill runs the stages.

## ADR-041 Squash merges and rebased branches (2026-10-26)

Context: Jeffrey wants a history that reads back clearly, and every change on `main` whole:
a feature is in or it is not, never half. Merge commits put every commit of a PR on `main`.
Decision (Jeffrey): the ruleset on `main` and the repository settings allow only squash
merges. The squash commit takes the PR title as its subject and the PR body as its message.
Claude updates a branch by rebasing it on `main` and pushing with `--force-with-lease`,
never by merging `main` into it. A file rename (`git mv`) is its own PR, because a squash
joins it with content changes and git then loses the file's history (#121 showed this).
Rejected by Jeffrey, in the plan Claude proposed: merge commits (the setting until now; half
states on `main`); rebase merges (every commit of a PR lands on `main` one by one, the same
half states); squashing and accepting the lost history of renamed files.
Consequences: idioms are explained in the PR body instead of the commit body. Snapshot
changes stay a separate commit inside a PR for review, and are squashed on `main`. The
`tier-N` tags (ADR-015) go on squash commits. Applied 2026-10-26 by Claude through `gh`.

## ADR-042 The SVG renderer reads a CityModel, through an svg facade (2026-10-26)

Context: #104 builds `citymap-render`, the first renderer. ARCHITECTURE.md §7 says it takes
a `CityModel` and a `Style`; no `CityModel` existed, and the site's size lived only in the
specification.
Decision (Jeffrey, stage 1 of #104 to #106):
- `citymap-core::model::CityModel { site }` now, built by `model::generate`, which runs every
  stage. `SiteOutput` gains `extent_metres`, so the renderer reads only the model. `Style`
  (colours and the site's outline width, with documented defaults) stays outside the model.
  No empty fields for later stages; each arrives with its stage (Claude, in the approved plan).
- `render_svg(&CityModel, &Style) -> String` draws a `terrain` group with the site and a
  `water` group with one polyline per river, as wide as the river, `id` = its identifier.
- Doc comments (Jeffrey at stage 6): three lines is the target for a doc comment, and a
  longer one is allowed when shortening it would lose information; Claude names each in the
  PR body and Jeffrey decides in review. A facade's `# <Crate> functions used` list is always
  allowed; `geometry.rs` (#126) already had one. Rejected by Jeffrey: shortening the facade
  comments to three lines with the lists moved into ADRs (the ADRs would have to follow every
  facade change); removing the lists (the `use` lines then are the only record).
- The site's outline is a `frame` group drawn last, so rivers and later roads run under it
  and off the map (Jeffrey at stage 6, after looking at the first PNG). F13 lists no frame
  layer; it is added here. Rejected by Jeffrey: the outline in the `terrain` group, under
  the rivers.
- SVG is written through the facade module `svg_document` over `svg = "=0.18.0"`
  (2024-09-27, MIT OR Apache-2.0, no dependencies of its own). The crate writes `f64` with
  `to_string`, so the facade writes every number itself with two decimals. The crate sorts
  attributes by name and escapes their values, so the text is byte-stable.
- The y axis is flipped in Rust, `y = extent - y`, as each point is written.
- Golden tests live in the lowest crate that can build their input: the SVG test in
  `citymap-render/tests/`, the S0 test (it reads YAML) in `citymap-command-line/tests/`. SVG
  snapshots are allowed for the renderer's test models too. ARCHITECTURE.md §8 is amended.
- The site's outline is drawn inside the site: the rectangle is inset by half the outline's
  width, so no part of the stroke falls outside the view and is cut off (Claude).
Rejected by Jeffrey: taking `&Site` from the specification plus `&SiteOutput` until S1
(departs from §7 for less code); only `&SiteOutput` with the extent, no `CityModel` yet;
writing SVG by hand behind the same facade (escaping would be ours to build by milestone 7);
by hand without a facade; an SVG `transform="scale(1,-1)"` for the y axis (text drawn later
would need a second flip); the golden test in `citymap-command-line/tests/` with a render
dev-dependency; no SVG golden test until #105.
Consequences: the S0 snapshot gains `extent_metres`; Jeffrey accepts it again. Swapping the
`svg` crate for another writer touches only `svg_document.rs`.

## ADR-043 The generate command: clap behind a facade, our own error type (2026-10-26)

Context: #105 makes `citymap generate` work end to end, the first code that reads a file
and writes a map. REQUIREMENTS.md F17 names the arguments and F20 the exit codes.
Decision (Jeffrey, 2026-10-26, stage 1 of #104 to #106):
- `clap = "=4.6.7"` (2026-09-14, MIT OR Apache-2.0) with its builder API, called only in the
  facade module `arguments`, which returns our own `Request` and `GenerateArguments`. Default
  features stay on (Claude): coloured help and "did you mean" suggestions pull in `anstream`,
  `anstyle*`, `colorchoice`, `strsim`, `utf8parse` and `windows-sys`, all MIT or Apache-2.0;
  `cargo deny check` passes. Rejected by Claude: default features off (plainer messages for
  a handful of small crates).
- `CommandLineError` (thiserror, ADR-029) with one variant per kind of failure and
  `exit_code()`: 2 for invalid arguments or an invalid specification, 1 for reading or
  writing. `main` prints `error:` and the message and exits with that code.
Settled by the documents, not asked: `--seed` is optional and overrides the specification's
seed for one run, and the seed is in every output file name (F17); the specification file
is `specifications/example.yaml` (ADR-016), and §9's done-when command now names it.
Added by Claude in the approved plan: the file is named
`<specification file name>-seed-<seed>.svg` (rejected: the city's `identity.name`, which can
hold spaces and characters a file name cannot); `--output` defaults to `output`, the
git-ignored folder (rejected: a required `--output`; the current folder); help text is
printed with exit code 0 as `Request::Show` (rejected: letting clap exit the process itself,
which skips our exit-code mapping). The argument facade strips clap's own `error: ` prefix,
because `main` adds it to every error.
Rejected by Jeffrey: clap's derive API (its attributes would sit on our types, outside the
facade); our own parsing of `std::env::args` (help and error text to build ourselves);
`anyhow` (a test cannot tell which error happened without reading message text).
Consequences: F1's `serde_path_to_error` messages wait for validation (#97); until then a bad
specification reports the YAML reader's message with line and column. `--png` arrives with
#106. S0 draws no random number yet, so a different seed gives the same map; the seed
reaches the model unused until a stage draws from it.
Amended CODING_STANDARDS.md "Rust conventions": thiserror in every crate; its old line
allowing `anyhow` in `citymap-command-line` contradicted this entry.

## ADR-044 PNG through resvg behind the raster facade (2026-10-26)

Context: #106 makes the first picture: `generate --png` writes a PNG next to the SVG.
ARCHITECTURE.md §7 names `resvg`; ADR-026 put it behind a render facade at milestone 0b.
Decision (Jeffrey, 2026-10-26, stage 1 of #104 to #106):
- `resvg = { version = "=0.48.1", default-features = false }` (2026-08-02, Apache-2.0 OR
  MIT), called only in the facade module `raster` of `citymap-render`, through
  `png_from_svg(svg, width_pixels)`; `RasterError` holds resvg's messages as our own text.
  Without default features there is no text, no system fonts and no raster images, so no
  file on the computer can change the picture. `resvg` brings `tiny-skia` 0.12.0 and `usvg`;
  `cargo deny check` passes, with one warning: `miniz_oxide` in versions 0.8.9 and 0.9.1,
  which `deny.toml` allows as a warning. `tiny-skia` computes in `f32`, so `f32` is allowed
  inside `raster` only (Claude).
- A PNG is written only with `--png` (F17); §9's done-when command now has the flag.
- The PNG is `Style::width_pixels` wide, default 2048; the height keeps the map's shape.
  `--dpi`, `--scale` and paper sizes come at milestone 7, with a check that the city fits
  the paper at the chosen scale.
- `render_png(&CityModel, &Style)` renders the SVG and rasterises it. A rendering failure is
  `CommandLineError::Rendering`, exit code 1 (an internal error under F20).
Settled by the two-week rule of ADR-028, applied by Claude, not asked: 0.48.1, because 0.49.0
was published 2026-10-24.
Rejected by Jeffrey: always writing a PNG in 0b and amending F17; pixels per metre (a large
site gives a huge file); `--dpi` and `--scale` now.
Consequences: a PNG is never snapshot-tested (§8); Jeffrey looks at it in `output/`.
`generate` renders every file before it writes any, and returns the paths it wrote. Once
`width_pixels` can be set from outside (milestone 7), validation rejects zero and a size the
computer cannot hold, with exit code 2 (F20); today it is fixed in code.

## ADR-045 Road types in the specification (2026-10-26)

Context: #96, the first issue of the roads batch (#96, #97, #100, #103, #101, #102, built
as one stack in that order, Jeffrey 2026-10-26). specification-version-1 §2 defines
`roads[]` as `{identifier, ends, importance, river_crossing}`, at least one road.
Decision (Jeffrey, stage 1 of the roads batch):
- `Specification.roads: Vec<Road>`, required. A `Road` has `identifier`, `ends: [RoadEnd; 2]`
  (the first end is where crossing numbers start), `importance` and `river_crossing`
  (default `bridge`).
- `RoadEnd` is written as one word and read as a compass region, `core`, or otherwise
  `Place(identifier)` for a pinned landmark or open space. Milestone 0b has no landmarks, so
  validation (#97) rejects a `Place` end, naming the road.
- `Importance` is `minor` or `major`, ordered so a major road outranks a minor one.
- `specifications/example.yaml` gets three roads: `north_road` (major, north to south),
  `west_road` (minor, west to the core) and `market_road` (major, south-west to north-east;
  name by Claude). The third adds a road-road candidate for the core.
Settled by the documents, not asked: the fields, `bridge` as the default and at least one
road (specification-version-1 §2); the key `identifier` (ADR-037).
Added by Claude in the approved plan: `RoadEnd` reads through `From<String>` with
`CompassRegion::ALL` and `CompassRegion::name`; a unit test keeps `name` equal to what serde
writes (rejected: serde's untagged enum, which needs a separate one-value type for `core`).
Rejected by Jeffrey: no `Place` case, so the YAML reader refuses a landmark end (its message
cannot name the road); a hidden raw struct converted with `TryFrom` (code milestone 1
replaces); only the two roads of specification-version-1, or only `north_road`, in the example.
Consequences: every specification file and test needs `roads`. S0 ignores roads until #100.

## ADR-046 Validation of the milestone 0b fields, in the core (2026-10-26)

Context: #97. The types reject unknown keys and wrong shapes; specification-version-1 §5
lists the rules between fields that the types cannot hold.
Decision (Jeffrey, stage 1 of the roads batch): `citymap-core::validation::validate` returns
every broken rule as a list of `ValidationError` (thiserror), each message starting with the
field it is about; one problem gives one error (a name used three times, or two equal place
ends, is reported once). Every rule rather than the first is settled by issue #97 (Jeffrey).
The limits are named constants (`NAME_CHARACTERS`, `POPULATION`, `EXTENT_METRES`) that the
messages print. `generate` validates after reading and before
S0; broken rules are `CommandLineError::BrokenRules`, exit code 2 (F20): a line naming the
file and the count, then one rule per line.
Rules checked in 0b: schema version 1; a name of 1 to 80 characters; population 1 to
1,000,000; extent 500 to 5000 m; an identifier used once across rivers and roads, never
`core`, `centre`, a compass region or containing `.`; a river wider than 0 m, not ending at
`centre`, with `from` and `to` different (Jeffrey, #99 stage 6); at least one road; a road
with two different ends, at most one `core`, no `centre` end and no landmark or open-space
end, naming the road (ADR-045).
Rejected by Jeffrey: validation in `citymap-command-line` (a UI would have to repeat it);
stopping at the first broken rule (issue #97).
`centre` as a river end stays possible later for a spring or a lake (#130).
Consequences: S0 can rely on these rules. The population warning (1,000 to 200,000) is not in
0b (#191, ADR-068), nor are the `serde_path_to_error` field paths of F1 (#138); reading errors keep the YAML
reader's line and column.

## ADR-047 S0 roads, step one: straight between edge stretches (2026-10-26)

Context: #100, step one of the road layout of specification-version-1 §2: every road
without a `core` end.
Decision (Jeffrey, stage 1 of the roads batch):
- `SiteOutput.roads: Vec<RoadCourse { identifier, course, importance }>`, in specification
  order. A road with two compass-region ends runs straight from the middle of its first
  end's stretch to the middle of its second's, as rivers do (ADR-039); no random number.
  Roads with a `core` end wait for step three (#102); a `Place` end never reaches S0,
  because validation rejects it (ADR-046).
- A road identifier is `Identifier::new(Road, [], [identifier])`; `debug_assert_unique`
  runs over rivers and roads together.
- A road that lies on a river, or runs along the frame, is accepted in 0b; roads beside
  rivers (#136) and curved courses (#131) solve it later.
- The renderer draws a `roads` group after `water` and before `frame`; a road's width comes
  from its importance (`Style::major_road_width` 10 m, `minor_road_width` 5 m, colour
  `#8a6f4e`; values by Claude). F13 lists the new S0 groups `roads`, `crossings` and `core`.
Rejected by Jeffrey: a seeded point within each stretch (needs a stream key §4 does not
name); a bent course with a seeded midpoint; refusing a road on a river or along the frame
in validation; a generation error for it (needs `Result` in S0); one `streets` group shared
with S3 later; one `site` group for everything (no switching roads off).
Consequences: the S0 and SVG snapshots gain roads; Jeffrey accepts them.

## ADR-048 S0 road-river crossings (2026-10-26)

Context: #103. specification-version-1 §2: where a road crosses a river, S0 creates a
crossing of the road's `river_crossing` kind, named `<road>.<river>`, or `<road>.<river>.<n>`
numbered from 1 along the road from its first listed end when it crosses that river again.
Decision (Jeffrey, stage 1 of the roads batch):
- `SiteOutput.crossings: Vec<RiverCrossing>` with `identifier`, `name`, `road`, `river`,
  `kind`, `position`, `span` and `width`; by road, then river, in specification order, and
  along the road. The identifier is `Identifier::new(Crossing, [], [name])`, the derivation a
  crossing listed in a specification will get, so the two match and can be pinned.
- Only a real crossing counts. Touching a river at one of the road's own two ends is no
  crossing: `west_road` ends on the core, which already lies on a bridge. A road lying on the
  same straight line as a river, with no offset, is no crossing either (Jeffrey: in the
  future no such overlap exists, except with height levels; #136).
- The geometry facade gains `crossings_along(road, river)`, ordered along the road and
  without touches at the ends of either line or overlaps, and `span_through(segment, centre,
  length)`; both use our own `+ - * / sqrt` next to `geo`'s segment intersection. It replaces
  `segment_intersections` of ADR-020's facade, which nothing used any more (Claude, review).
  A river that starts on a road is a touch, not a crossing (Claude, review). With straight
  courses every crossing is a single proper point; touches at an inner vertex of a bent line,
  and the ends of a bent overlap, need a side test that comes with curved courses (#131).
- A crossing's footprint (specification-version-1 §2, crossings row): `CROSSING_WIDTH_METRES`
  8 m wide; its `span` runs along the road, as long as the river is wide plus
  `BRIDGE_BANK_METRES` 5 m on each bank for a bridge, no banks for a ford (Claude). These are
  the provisional default-pack values of ADR-021, kept as named constants until the default
  rule pack exists (Jeffrey at stage 6; rejected: a `SiteSettings` passed into S0 now, and
  overrides in the specification file). Jeffrey: almost every real bridge differs in length,
  width, build and style, so per-bridge values follow later (#140). The span is measured
  along the road, so at a slanted crossing it is shorter than the road's way across the
  water; that stays in 0b and is designed with #140 (Jeffrey at stage 6; rejected: river
  width divided by the sine of the angle, which needs `libm` and a cap; the road's own
  entry and exit points on both river banks).
- The renderer draws a `crossings` group after `roads`: each span 8 m wide, in
  `Style::bridge_colour` (`#5b4a3a`) or `ford_colour` (`#c9b38a`) (values by Claude).
Rejected by Jeffrey: every touch a crossing (two bridges at the core); skipping only touches
at the core; two numbered crossings, or one, for an overlap; the road and river as parent
identifiers with the number as key (a listed crossing would get another identifier).
Consequences: straight courses cross at most once, so the `.<n>` numbering is tested on a
hand-built zig-zag course. Roads to the core get their crossings in #102.

## ADR-049 The town core of S0 (2026-10-26)

Context: #101. specification-version-1 §4 chooses the town core after the roads of step one
and before the roads that end at it. #103 already finds the road-river crossings.
Decision (Jeffrey, stage 1 of the roads batch):
- `citymap-core::town_core::TownCore { identifier, position, rule, notice }` in
  `SiteOutput.core`. The core has a new identifier kind, `Core` (tag 11, appended as ADR-030
  allows), so it works like every other object: SVG `id`, uniqueness, later S3 links.
- Candidates are the road-river crossings of #103 and the points where two step-one roads
  really cross inside the site; roads that only share an end, or touch at one, give none.
  Ranking, from specification-version-1 §4: the candidate whose more important road ranks
  highest; among those, a river crossing before a road crossing; then the one nearest the
  site centre; an exact tie goes to the alphabetically first name. A river crossing is named
  as in ADR-048, a road crossing by its two roads in alphabetical order joined by `+`
  (`market_road+north_road`; the `+` by Claude).
- Distances are compared as whole square centimetres (`geometry::squared_centimetres`), so
  the order is exact.
- No candidate: the point nearest the site centre on a road of the highest importance, by
  `geo`'s `ClosestPoint` behind the facade. No step-one road: the river point nearest the
  centre over all rivers, a tie to the alphabetically first river (replaced by the widest
  river after #137, below); no river either: the site centre.
- The notice travels as data: `TownCore.notice` names the chosen river crossing and the best
  road crossing of equally important roads that it beat. `generate` returns it and the
  program prints `notice: …` on stderr. S0 stays pure, without a `Result` or warning list.
- The renderer draws a `core` group on top of the crossings: an open ring, `Style::core_size`
  (40 m) across, line `core_line_width` (4 m), in `core_colour` (`#2e8b57`, green), so the
  bridge or junction under the core stays visible (Jeffrey at stage 6, after the first PNG
  with a core). Rejected by Jeffrey: the filled red square of the first draft (it hid the
  bridge); a smaller filled square; leaving it to labels at milestone 7.
- In `specifications/example.yaml` the core lands on `market_road.ash` at (1600, 1600), with
  the notice.
Rejected by Jeffrey: no identifier for the core (the one exception); a `Vec<Warning>` next to
the model now; postponing the notice; the hashed identifier order for ties; counting every
meeting point of two roads; our own closest-point arithmetic; the first or the widest river
for the river rule (the widest waits for #137).
Added by Jeffrey at stage 6 (2026-10-27): the core never floats on a bare position.
`SiteOutput.junctions` registers every place where two roads really cross as a
`RoadJunction` (identifier kind `Junction`, tag 12; name as above, `.<n>` when two roads
cross again; found like river crossings), and `TownCore.on` names what the core lies on: the
river crossing or junction it was chosen at, the road of the one-road rule, or the river of
the river rule. Only the site centre has nothing to lie on; #139 puts a landmark before it.
Junctions are not drawn; they show as crossing roads. Rejected by Jeffrey: `on` without
registering junctions (the two roads instead of one object); keeping the position alone.
Added by Claude after review: no notice when the passed-over road crossing lies on the
chosen point itself, because the river rule then changed nothing (rejected: a notice anyway);
distances use `SignedLength::steps`, the whole centimetres of the length type, instead of
rounding in the facade. Issue #101 asks that renaming never moves the core except on exact
ties; the property test checks renaming that keeps the alphabetical order, which never moves
it at all (rejected: detecting exact ties inside the test, which repeats the ranking).
Added by Jeffrey after #137 (2026-11-23): the river rule takes the widest river
(largest `width_metres`), the point on it nearest the site centre; a width tie goes to the
alphabetically first river. Reason: in the 22 towns of
`documentation/research/settlement/core-on-rivers.md` no source names distance to the centre
as a driver, 6 cores sit on the largest river and 13 of the 14 confluence cores on its bank.
#258 changed the code. Rejected by Jeffrey:
keeping the closest-to-centre rule (it can pick the smaller river, as in 1 of 22 towns);
confluence first, then the widest river, and confluence first, then closest to centre (a
specification cannot express a confluence yet; #259).
Consequences: Jeffrey (2026-10-26): a tie decided by name gives a notice later too; the data
form carries it without a new structure. `generate` returns `Generated { files, notices }`.

## ADR-050 S0 roads, step three: straight to the core (2026-10-26)

Context: #102, step three of the road layout of specification-version-1 §2: every road
with a `core` end, laid out after the core is chosen (ADR-049).
Decision (Jeffrey, stage 1 of the roads batch): a road with one compass-region end and one
`core` end runs straight from the middle of that end's stretch to the core, in the order of
its `ends` (so crossing numbers start at the first listed end). `SiteOutput.roads` then holds
every road in specification order. Crossings are found again over all roads, so a road to the
core gets its river crossings through #103's function; the core itself is chosen from the
step-one roads and their crossings only (specification-version-1 §4).
Rejected by Jeffrey: an L-shaped course (a shape curved courses, #131 and #136, replace).
Rejected by Claude: appending the core roads' crossings to the step-one list and sorting it
again (two places that know the order instead of one).
A road to the core can have length zero when the core lies on that road's own edge stretch
(the one-road rule on an edge road). `SiteOutput.zero_length_roads` lists such roads and
`generate` prints a notice for each; the map keeps them (Jeffrey at stage 6: any road of
length zero is odd). Rejected by Jeffrey: accepting it silently with only a test; a
generation error (needs `Result` in S0, ADR-039).
Consequences: in the example `west_road` ends on the core, which lies on `market_road`'s
bridge over the Ash; touching the river at its own end, it makes no second crossing (ADR-048).

## ADR-051 A documents check in CI: hedge words and rejected alternatives (2026-10-27)

Context: #117. Reviews kept finding the same two things in documents: hedged wording and
rules or decisions without a decider or rejected alternatives (#99 stage 6, ADR-039).
Decision (Jeffrey, 2026-10-25 and the housekeeping batch of 2026-10-27):
- `analysis/check_documents.py`, a Python script with unit tests in `analysis/tests` (Python
  stays under `analysis/`, CLAUDE.md), run by CI next to `validate_facts.py`. It fails when a
  line a change adds to `CLAUDE.md` or `documentation/` uses a hedge word, and when an
  `## ADR-` section has no `Rejected` line. CI checks out the full history and compares
  against the PR's base commit (or the previous commit on `main`).
- The list of hedge words lives only in the script; `.coderabbit.yaml` loses its copy,
  because CodeRabbit is optional (ADR-040). The list: "usually", "should consider", "where
  appropriate", "if needed", "maybe", "perhaps", "roughly", "a few", "wherever possible",
  "as much as possible", "if possible".
- Only added lines are checked, so old text that mentions a word is not flagged; a word in
  straight or typographic quotes or backticks is mentioned, not used, and consecutive added
  lines are read together so a phrase split by a line break is found (Claude). Research
  reports are exempt (ADR-023), except the cross-analysis, which ADR-023 holds to the rule.
  A first push without a base compares against the previous commit (Claude, review).
  Rejected by Claude: fetching only the base commit instead of the full history (one more
  step that can fail, for a small repository).
- Every ADR is checked, the founding ones too: ADR-001, 002 and 004 to 012 got a dated
  `Rejected` line naming only an alternative their own text names, otherwise "none
  recorded"; nothing was invented.
- CODING_STANDARDS.md "Review hygiene" gains the checklist item for Claude.
Rejected by Jeffrey: the list in `.coderabbit.yaml` read by CI; a separate list file with a
second copy for CodeRabbit; the `Rejected` check for ADR-013 onwards only; dictating the
eleven founding alternatives; a Rust test that calls `git`; `grep` lines in the workflow.
Consequences: a PR that adds a hedge word, or an ADR without a rejected alternative, fails CI
on both platforms.

## ADR-052 Milestones 1 to 7 in two passes: thin, then deep (2026-10-28)

Context: every milestone is a first iteration, and what a later stage needs changes earlier
ones. The research of 2026-10-27 (`city-generation-cross-check-2026-10.md`,
`city-generation-gaps-2026-10.md`) already shows three cases: labels stay local only with
landmark priorities (S2 data), parcels stay local only with seeds from stable identifiers (S1
to S3 identifiers), and traced streets need a graph clean-up (S3 data). Built to tier quality
one milestone at a time, those surface at milestones 6 and 7, after earlier stages and their
snapshots were polished. Milestone 0b showed that a thin slice through the stages works.
Decision (Jeffrey, 2026-10-28, on Claude's proposal):
- Pass 1 runs milestones 1 to 7 in order, thin. A milestone is done in pass 1 when its stage
  produces output with the simplest algorithm that keeps every hard rule, with unit, property
  and golden tests (determinism, stable identifiers, pins, locality), and a PNG of Truro that
  Jeffrey looked at. Pass 1 has no tier reviews: Truro may look wrong; a broken hard rule is a
  failure.
- Pass 2 runs milestones 2 to 7 again, in order, to their "Done when" column, each with its
  tier review. Milestone 1 has no tier and is done once, in pass 1. Milestones 7b to 10 follow
  pass 2 and are built once.
- The pass 1 target per milestone is the "Pass 1 done when" column of ARCHITECTURE.md §9.
- Each pass 1 milestone ends with one "deepen" issue listing what was postponed; the research
  issues #157 to #171 are attached to the deepen issue of their milestone.
- Open decisions (parcel method, label placement, road cost) are settled in pass 2. Pass 1 uses
  a placeholder method, which is not an ADR. The font decision is the exception: it is settled
  in pass 1, milestone 7, so the legend is built with the final font crate and fonts.
  Rejected by Jeffrey: a placeholder font and the simplest text measurement in pass 1.
- Snapshot changes in both passes are accepted by Jeffrey with `cargo insta review`.
- GitHub milestones: one per milestone and pass for milestones 2 to 7.
Rejected by Jeffrey: one pass, each milestone to full depth with its tier review (the plan
before this entry; late discoveries rework polished code and snapshots); a thin pass through
milestones 3 to 6 only, then one deep pass from milestone 1 (leaves the label stage, where the
research found a locality conflict, untried until the deep pass).
Consequences: ARCHITECTURE.md §9 gains the "Pass 1 done when" column, and "one or two
sessions each" holds for pass 2 only; the glossary gains "pass"; CODING_STANDARDS.md names the
GitHub milestones and branches per pass (Claude, naming). The open decisions below are settled
in pass 2, except the font decision (pass 1, milestone 7); REQUIREMENTS.md §7 gets a harness
skeleton in pass 1. Each stage is touched twice and its snapshots change in both passes.

## ADR-053 Batch designs, parallel branches and side lanes (2026-10-28)

Context: in milestone 0b, waiting between PRs (one question, one yes and one review round per
issue) was the bottleneck. On 2026-10-25 Jeffrey agreed to a way of working for 0b that was
never written down here; on 2026-10-28 he carried it over to pass 1 (ADR-052) and added side
lanes.
Decision (Jeffrey, 2026-10-25 for 0b, extended on 2026-10-28 to every milestone from 1 on):
- Batch designs: Claude gives the ten-line designs of three or four consecutive issues of one
  milestone at once, with the questions one at a time; Jeffrey's yes covers the batch, and
  Claude then builds the issues one after another without a new yes for each. Each issue
  still goes through the seven stages of ADR-040.
- Parallel branches: issues of the current milestone that do not depend on each other get
  their own branches at the same time. Claude assigns ADR numbers up front so DECISIONS.md
  does not conflict.
- Follow-ups are folded into the issue they belong to instead of becoming their own PR.
- Side lanes: next to the current milestone, Claude works on issues that change no stage
  output, on their own branches: infrastructure and documentation (for example #160, #168,
  #169, #170) and research upkeep (for example #61, #74, #68 to #71). Issues tied to a
  milestone's topic (#157 to #159, #161 to #167) wait for that milestone's deepen issue
  (ADR-052).
- Jeffrey still reviews and merges every PR (ADR-014).
Rejected by Jeffrey: parallel branches inside the current milestone without side lanes; one
issue at a time, strictly in order.
Consequences: CLAUDE.md "Pace" no longer says one step per session; CODING_STANDARDS.md
"Review hygiene" names batches and lanes.

## ADR-054 Campaign city specifications are committed to the public repository (2026-10-28)

Context: ADR-016 kept the campaign cities' specifications in the vault, git-ignored here, so
players could not read lore through the public repository. The campaign cities are what the
project is for: a map that stops looking the way Jeffrey imagines the city is a failure,
more so than a mismatch with a real town. No vault specification existed yet
(`Maps/specifications/` was never created).
Decision (Jeffrey, 2026-10-28): the specifications of Truro, Arcachon and Bearna are committed
under `specifications/`, next to `example.yaml`, in the public repository. Jeffrey accepts
that players can read them. Claude writes each one from the vault notes in a conversation
with Jeffrey; the vault stays the single source of truth for lore, and a GM? answer still
goes into the vault note in the same session.
Rejected by Jeffrey: a private repository (limited free GitHub Actions minutes, Windows
minutes counted double); keeping them in the vault with goldens on his machine only through
`CITYMAP_SPECS` (ADR-016; CI would never test the cities the project is for); two files per
city, player-known facts committed and secrets in the vault, merged on reading (a second
reading path for one specification).
Consequences: supersedes ADR-016. `.gitignore` no longer ignores `specifications/`. CI runs
the calibration cities' golden tests on both platforms; `CITYMAP_SPECS` is not built.

## ADR-055 CI: the cache is saved from main only; documentation-only PRs skip Rust (2026-10-28)

Context: Jeffrey asked for a CI cache, possibly on his personal server. CI already caches
the Rust build with `Swatinem/rust-cache`; a run takes 1.5 to 2 minutes and Actions minutes
are free for this public repository. Every PR saved its own caches: 59 caches, 6.1 GB of
GitHub's 10 GB limit, which pushes the `main` cache out first. Documentation PRs (#175,
#177) ran the full Rust build for no change to Rust.
Decision (Jeffrey, 2026-10-28, on Claude's design):
- `rust-cache` saves only on a push to `main` (`save-if`); a PR restores the `main` cache.
- A first step, `scope`, lists a PR's changed files against the merge base. When every file
  lies under `documentation/`, `data/research/` or `analysis/`, or is a `.md` file in the
  root folder, the Rust toolchain, cache, fmt, clippy, test, wasm build and cargo-deny steps
  are skipped. The list is an allowlist: any other path runs Rust. A push to `main` always
  runs every step.
- The skips are on steps, not on jobs, so both required jobs still report success.
- The 36 existing PR caches were deleted by hand on 2026-10-28 (Jeffrey).
Rejected by Jeffrey: keeping CI as it was; the main-only cache without the documentation
skip. Rejected by Claude: a cache on Jeffrey's server through `sccache` or a self-hosted
runner (a public repository's PRs would run code on his machine, and a server password in
CI, for under two minutes saved); a third-party path-filter action (one more pinned
dependency for one `git diff`); skipping whole jobs (a skipped required job blocks the
merge ruleset).
Consequences: a documentation-only PR runs only checkout, the Python steps and the documents
check. A wrong skip is limited to files that hold no Rust and no specification.

## ADR-056 Terrain in the specification: named features, one ground, bearings (2026-10-28)

Context: #178, the first issue of milestone 1 batch 1. The accepted proposal
(`documentation/proposals/specification-version-1.md` §2) listed coast, cliffs, hills, slope
and plateau, with sides as four compass words. In the design Jeffrey asked whether cliffs,
hills and hollows are not all height differences, and whether a height map limits the city
to one ground.
Decision (Jeffrey, 2026-10-28, stage 1 of batch 1):
- The specification names features (`coast`, `cliffs`, `hills`, `hollows`, `slope`,
  `plateau`), because a word such as "cliff" carries a clear picture for whoever writes the
  file. Generation (S0, milestone 2) turns every feature into one ground; a cliff there is a
  large height difference over a short distance. A word is vocabulary, not a generation
  rule. The version 1 words are the ones the calibration cities need; a new word is one
  enum variant and one issue.
- `hollows[] {at, radius_metres, depth_metres}`, the mirror image of a hill, is in version 1.
- A hill has a required `height_metres`.
- Every direction on the site is a `Bearing` (`bearing_degrees`, and `toward_degrees` on the
  slope): whole degrees clockwise from north, 0 to 359, or one of the eight compass words,
  which counts as its degrees (`south_east` is 135). The type keeps the form the file used,
  so `--write-back` never rewrites a word into a number (Claude, from "the specification is
  never quietly changed"). Road and river ends stay the eight edge stretches.
- The coast is `{bearing_degrees, shape, shore}`: `shape` is bay, open, strait or estuary;
  `shore` is optional, beach, rock or salt_marsh, picked by the generator when missing, and
  ignored until milestone 2.
- An estuary needs a river whose `to` lies within 45 degrees of the coast's bearing,
  measured the short way round; otherwise validation fails with exit code 2. Reopened by
  ADR-076 AAA1 (#280): an estuary is a river's mouth, not a coast shape, so the coast's
  shapes are bay, open and strait.
- Several walkable grounds above one point (underground holds, tree cities) are reserved for
  a later version (REQUIREMENTS.md F2b); research #196 compares approaches before the
  milestone 2 design.
- Validation (Claude): one `ZeroSize` error with the field path for every size that must be
  more than 0, reused by the water and land cover issues; `BearingOutOfRange`,
  `BearingAtCentre` and `EstuaryWithoutRiver`. A negative size is already a reading error
  (`Length`).
- `Bearing` is read as text: plain digits without a leading zero (`0`, `115`) or a compass
  word; anything else (`0x10`, `+5`, `007`, `12.5`) is a reading error, because
  `--write-back` could not write it back in the same form (Jeffrey, stage 6). This is the one
  exception to REQUIREMENTS.md F1's "enums with fields are internally tagged": Jeffrey's form
  `bearing_degrees: 115` has no tag key.
- A slope's `metres_per_kilometre` is a `Gradient` (`citymap-core::units`), not a `Length`,
  with the same range and rounding (Jeffrey, stage 6).
Rejected by Jeffrey: one general shape list with signed height and steepness, and that shape
with the words as shorthands (instead of named features); hollows as a future idea; an
optional hill height with a pack default, and no hill height; degrees only with the words as
code constants, the eight words only, and four sides (instead of `Bearing`); cove, fjord,
lagoon and delta now; shape and shore in one field; a warning, or no check, for an estuary
without a river; deciding on walkable surfaces with links now, and no research issue; an
untagged serde enum that accepts every YAML number spelling (`0x10` written back as `16`);
`metres_per_kilometre` as a `Length`.
Rejected by Claude: "a stack of levels" as the F2b wording (assumes full-site layers in a
fixed order); one error variant per feature (eight variants with one message); a tagged
bearing such as `{degrees: 115}` (adds a key Jeffrey's form does not have).
Consequences: `Site` gains `terrain`, empty when the file has none; the generator ignores it
until milestone 2, so no snapshot changes. The proposal's terrain rows and its four-word
`side` are superseded by this entry.

## ADR-057 Water in the specification: lakes, harbour, tidal, canals (2026-10-28)

Context: #179, the second issue of milestone 1 batch 1. ADR-056 made every direction on the
site a `Bearing`; the proposal's harbour still had a four-word `side`.
Decision (Jeffrey, 2026-10-28, batch 1 design):
- `site.water` gains `lakes[] {identifier, at, radius_metres}`, `harbour {identifier,
  bearing_degrees, length_metres}` (optional), `tidal` (default false, only drawn) and
  `canals[] {identifier, from, to, width_metres}` (read now, generated from milestone 5).
- A harbour needs water at its bearing: a coast whose bearing, or a river whose `from` or
  `to`, lies within 45 degrees of it, measured the short way round; otherwise validation
  fails with exit code 2.
- A canal gets the checks of a river: width more than 0, no end at `centre`, two different
  ends. The identifiers of lakes, the harbour and canals join the file-wide uniqueness and
  reserved-word check.
- The three river errors become waterway errors that name their list (`ZeroWaterwayWidth`,
  `WaterwayEndAtCentre`, `WaterwayEndsEqual`), so rivers and canals share them; a river's
  messages keep their text except "a waterway is wider than that" (Claude). A lake radius
  and a harbour length of 0 use `ZeroSize` (ADR-056).
- A coast whose bearing is broken already has its own error, so the harbour is then not
  checked against water; each problem is reported once (Claude, review).
Rejected by Jeffrey: none; the batch 1 design offered this one form. Rejected by Claude:
three separate canal error variants next to the river ones (six variants for three rules);
counting a lake as harbour water (the proposal names coast and river only).
Consequences: no generator change and no snapshot change. The harbour check reads the
terrain's coast directly.

## ADR-058 Land cover in the specification: named covers and bands (2026-10-28)

Context: #180, the last issue of milestone 1 batch 1. The proposal wrote forest and marsh
twice: as names in `site.land_cover.outside` and as the placed fields `forest` and `marsh`.
Decision (Jeffrey, 2026-10-28, batch 1 design):
- `outside[]` (farmland, orchards, heath, rock, marsh, forest) and `inside[]` (gardens,
  parks, groves) name covers that are there and that the generator places: "the city lies
  in the forest".
- `bands[] {cover, bearing_degrees, depth_metres}` places an outside cover in one direction,
  reaching in from the site's edge: "forest to the north". It replaces the `forest` and
  `marsh` fields. A file may use both for one cover, and both apply.
- A band takes outside covers only (Claude): the type is `OutsideCover`, so a band of
  `gardens` is a reading error, not a validation error.
- Validation: a cover named twice in one list is `DuplicateCover`, reported at the repeat
  (`site.land_cover.outside[2]`), because a repeat is a mistake and the file is never
  quietly changed (Claude); a band's depth of 0 is `ZeroSize`; its bearing is checked like
  every other bearing (ADR-056).
Rejected by Jeffrey: only placed patches for every cover; only names, placed by the
generator; bands for forest and marsh only. Rejected by Claude: silently dropping a repeated
cover; a validation error for an inside cover in a band (the type already rejects it).
Consequences: `Site` gains `land_cover`, empty when the file has none; the generator ignores
it until milestone 2 or later, so no snapshot changes. Every `site` field of the proposal is
now read.

## ADR-059 Constraints in the specification: thirteen rules, read flat (2026-10-28)

Context: #181, the first issue of milestone 1 batch 2. The proposal (§4) listed nine rules
with `compass_region` on the nine compass words. ADR-056 made every direction a `Bearing`.
Decision (Jeffrey, 2026-10-28, batch 2 design):
- A rule name is the file's vocabulary; each has one compiled evaluator (ADR-017). Version 1
  has thirteen: the proposal's nine plus the opposites `not_in_compass_region`,
  `away_from_water`, `on_low_ground` and `not_in_district`. `higher_than` and `lower_than`
  are future idea #201.
- `compass_region` and `not_in_compass_region` take `region`, a `Bearing` or the word
  `centre`, and an optional `width_degrees`, the slice's whole width, 1 to 360, default 45
  (the width of a compass word's slice). `width_degrees` with `centre` is a validation error,
  because the centre is a circle around the core.
- An unmet soft rule is a warning on stderr naming the object and the rule; an unmet hard
  rule stays a constraint failure with exit code 3 (REQUIREMENTS.md F8). Built with the
  evaluators in milestone 4.
- A rule is read through `ConstraintAsWritten`, a flat struct with every rule field optional,
  then converted into `Constraint`; a field the rule does not take, or a missing field it
  needs, is a reading error naming both. Reason: serde reads a tagged enum into a buffer
  first, where the YAML reader has already turned `0x10` into 16, so `Bearing` could not
  keep ADR-056's "plain digits or a word" inside a rule. Writing still uses the tagged enum,
  so a file keeps the flat form `{ rule: near, target: market }`.
- Defaults are documented constants: `NEAR_WITHIN_METRES` 150, `FAR_FROM_BEYOND_METRES` 300,
  `COMPASS_REGION_WIDTH_DEGREES` 45 (Claude, from Jeffrey's "configurable over magic
  values"). A weight is a `units::Weight` with the rules of `Length`; a weight of 0 is
  `ZeroSize`. A distance of 0 is allowed: `near` within 0 means touching.
- `near_point` is not a rule a file can name, so writing it is a reading error ("unknown
  variant").
- A rule without `width_degrees` is written back without it, and the unit errors say
  "value" instead of "length", because a weight and a gradient share them (Claude, review).
- `check_constraints` checks a list on its own; whether a target exists and has the right
  type is #188.
- `Constraint` is a struct `{rule, hard, weight}` and `Rule` the closed enum of the thirteen
  rules with only their own fields (Jeffrey, stage 6). ADR-017 and ADR-021 put `hard` and
  `weight` in every variant because `#[serde(flatten)]` breaks `deny_unknown_fields` when
  reading; reading now goes through `ConstraintAsWritten`, so flatten is used for writing
  only and the file form stays `{ rule: near, target: market, weight: 2 }`. This amends
  ADR-017 and ADR-021 and saves about 150 lines.
Rejected by Jeffrey: the proposal's nine rules only; the opposites plus higher and lower now;
only higher and lower now; the nine compass words only; words or a bearing in two fields
with a required `within_degrees`; a bearing only with `near_core` for the centre; a soft rule
that fails silently; accepting numbers in a rule's `region`, so `0x10` would be written back
as 16. Rejected by Claude: a hand-written `Deserialize` for the whole enum (more code than the
flat struct for the same reading).
Rejected by Jeffrey at stage 6: `hard` and `weight` in each of the thirteen variants (ADR-017,
ADR-021 as written).
Consequences: a new rule is one `Rule` variant, one `RuleName`, one conversion arm and one
evaluator, plus a `ConstraintAsWritten` field only for a new parameter name.

## ADR-060 Districts in the specification (2026-10-28)

Context: #182, the second issue of milestone 1 batch 2. The proposal (§2, §3) set the
district fields and the closed function list; batch 2's design asked about the limit and
about `min_spacing` on a district.
Decision (Jeffrey, 2026-10-28, batch 2 design):
- `districts[] {identifier, name, function, wealth = middling, group?, enclosure = open,
  jurisdiction = town, weight, constraints[], notes = ""}` as the proposal has it; `function`
  is the closed list of eleven; `weight` is a `units::Weight`, the size relative to the
  other districts.
- A city has 1 to `MAXIMUM_DISTRICTS` (100) districts. The limit is a documented constant
  whose reason is REQUIREMENTS.md F1: a specification file is untrusted input, and a runaway
  list must fail fast. Jeffrey asked whether the limit was there "just to feel something";
  the F1 reason was the answer.
- A district's `inside_walls` or `outside_walls` rule is a validation error: what a wall
  encloses comes only from its `encloses` list. `min_spacing` is allowed on a district: the
  district keeps that gap from the landmarks, open spaces and crossings placed before it.
  A district's rules get every check of `check_constraints` (ADR-059).
- District identifiers join the file-wide uniqueness and reserved-word check.
- `districts` is a required key, like `roads`: a file without it is a reading error; an
  empty list is the validation error `NoDistricts` (Claude, from the proposal's "required").
- `specifications/example.yaml` and the test specifications gain one district, `old_town`,
  because a file without districts no longer validates (Claude).
Rejected by Jeffrey: the limits as fixed values in validation; raising them; `min_spacing` on
a district as a validation error.
Consequences: every specification needs a `districts` list. The generator ignores districts
until milestone 3, so no snapshot changes.

## ADR-061 Landmarks in the specification; the field order of F2 (2026-10-28)

Context: #183, the third issue of milestone 1 batch 2. The proposal (§2, §3) set the
landmark fields, footprint classes and the five labels of the default rule pack, which does
not exist yet. The review of #182 found that REQUIREMENTS.md F2, ARCHITECTURE.md and the
code each had another order for the top-level fields.
Decision (Jeffrey, 2026-10-28, batch 2 design):
- `landmarks[] {identifier, name, function, label?, importance = minor, footprint?,
  constraints[], resolved?, pinned = false, notes = ""}`, at most `MAXIMUM_LANDMARKS`
  (1000, a documented constant with the F1 reason); `function` is the proposal's thirteen;
  `footprint {class?, width_metres?, depth_metres?}` with the six classes, only read in
  milestone 1 and resolved to one size in milestone 4.
- `resolved {x, y, rotation_degrees, width_metres, depth_metres}` is a `Placement`, shared
  with open spaces and crossings (#184). `rotation_degrees` is a `units::Rotation`, a
  decimal rounded to 0.01 degrees, so a turn written back by the generator reads back the
  same; validation keeps it from 0 up to 360, so 0 and 360 cannot both mean no turn
  (Claude). It wraps a `SignedLength`, whose range and 0.01 rounding it shares (Claude,
  review). `pinned: true` without `resolved` is a validation error.
- An unknown label is a warning, not an error, checked against `KNOWN_LABELS` (cathedral,
  guildhall, lighthouse, shrine, pagoda), which moves into the default rule pack when packs
  exist. `validation::warnings` returns the warnings; `generate` prints them on stderr as
  `warning:` lines, and they never change the exit code (REQUIREMENTS.md F20). A file with
  errors shows its warnings after the errors, so a misspelt label shows in the same run
  (Jeffrey, stage 6).
- A road end may name a pinned landmark; a landmark that is not pinned is "pin it first"
  (`RoadEndNotPinned`); a name that is no landmark stays `RoadEndAtPlace`. S0 does not yet
  lay out a road to a landmark, so `generate` prints a notice naming the road instead of
  leaving it out silently (Claude, from Jeffrey's "not knowing is cringe" in the batch 2
  design).
- The top-level fields follow REQUIREMENTS.md F2: `roads` right after `site`, then defences,
  open space, crossings, districts, landmarks, presets. Reading accepts any order; writing
  (`--write-back`, the JSON schema) uses this one, so a file reads in the order the map is
  built (Jeffrey). `example.yaml` follows it.
Rejected by Jeffrey: the unknown-label warning only once rule packs exist; only errors for a
file with errors, its warnings shown once the errors are fixed; whole degrees for
`rotation_degrees`; ARCHITECTURE.md's order with `roads` near the end; the order fix as its
own PR. Rejected by Claude: a turn of 360 accepted next to 0; dropping a road to a pinned
landmark from the map without a notice.
Consequences: validation has a second output, warnings, next to errors. The generator
ignores landmarks until milestone 4, so no snapshot changes.

## ADR-062 Open spaces and crossings in the specification (2026-10-28)

Context: #184, the last issue of milestone 1 batch 2. The proposal (§2) set both lists;
ADR-061 made `Placement` the shared `resolved` of landmarks, open spaces and crossings.
Decision (Jeffrey, 2026-10-28, batch 2 design):
- `open_space[] {identifier, kind, constraints[], resolved?, pinned = false}` with `kind`
  market_square, plaza, green or parade_ground.
- `crossings[] {identifier, river, kind, constraints[], resolved?, pinned = false}` with
  `kind` bridge or ford (`RiverCrossingKind`, the type a road's `river_crossing` has). A
  crossing's `river` that names no river of the file, a missing name or another object's,
  is `CrossingWithoutRiver` (Claude: one error for both, since a crossing only ever needs a
  river).
- Both get the placement checks of ADR-061 and `check_constraints`; their identifiers join
  the file-wide checks.
- A road may end at a pinned open space as at a pinned landmark; one that is not pinned is
  "pin it first". The `generate` notice names "the pinned landmark or open space".
Rejected by Jeffrey: none; the batch 2 design offered this one form. Rejected by Claude:
separate errors for a missing river and for a name of another type (two messages for one
fix).
Consequences: no generator change and no snapshot change; the generator ignores both lists
until milestone 4.

## ADR-063 Walls in the specification: merging outlines and separate rings (2026-10-28)

Context: #185, the first issue of milestone 1 batch 3. The proposal (§2) set
`walls[] {identifier, kind, encloses[], along_water}` with `encloses` as the only source for
what lies inside a wall. In the design Jeffrey asked how a wall inside a wall is drawn,
showing a town wall with a castle on its edge, Carcassonne's double wall and Milan's three
rings.
Decision (Jeffrey, 2026-10-28, batch 3 design, one issue at a time):
- `defences.walls[] {identifier, kind, encloses[], along_water = wall, separate_ring =
  false, gap_metres?}`; `kind` is palisade, stone or razed; `along_water` is wall or open.
  `defences` follows `roads` in the F2 order.
- A wall is the outline of the area its districts cover. Two walls whose areas touch share
  that stretch, drawn once in the stronger style: a castle on the edge of a town wall.
  Rings with districts between them, as in Milan, need no field.
- `separate_ring: true` on the inner wall keeps a gap where the outlines would meet, as in
  Carcassonne's double wall with the lists between. The gap is `gap_metres`, or
  `SEPARATE_RING_GAP_METRES`, 15 m since #207 (below).
- Validation: an `encloses` entry that is no district and no wall; walls that enclose each
  other in a ring, every wall named, and a ring of one (a wall that encloses itself); a
  district or a wall listed under two walls that do not enclose each other, checked only
  when there is no ring (Claude, review: an inner wall under two separate walls puts its
  districts in two areas, which the proposal's "at most one innermost wall" forbids); `gap_metres` without `separate_ring: true`, because the gap would be ignored
  (Claude); a gap of 0 is `ZeroSize`. Wall identifiers join the file-wide checks.
Rejected by Jeffrey: walls that only merge, with no way to keep a gap; always two separate
rings; `gap_metres` alone meaning a separate ring. Rejected by Claude: ignoring a
`gap_metres` without `separate_ring` silently.
Added by Jeffrey after #207 (2026-11-23): `SEPARATE_RING_GAP_METRES` is 15 m. Sources in
`documentation/research/settlement/concentric-walls.md`: Nuremberg's Zwinger 15 m, the low end
of Constantinople's peribolos (15 to 20 m), the median 14.5 m of 8 sourced values from 3 to
26 m. #260 changed the constant and added `Wall::gap()`: `None` for a wall that shares the outer
line, else `gap_metres` or the default, so milestone 3 reads the gap from one place and the
default is tested (Jeffrey at stage 6; rejected by Jeffrey: no test until milestone 3, a test
that repeats the constant). Rejected by Jeffrey:
keeping 20 m with sources (above the median); 10 m (Kraków, narrower than every Byzantine
value); two defaults by wall kind or era (a design change for one number).
Consequences: the generator ignores walls until milestone 3, which draws outlines from the
district shapes. Research #207 (how common concentric walls were, how wide the gap) and
future idea #209 (a citadel with its own gates) belong to milestone 3, pass 2.

## ADR-064 Citadel and gates in the specification (2026-10-29)

Context: #186, milestone 1 batch 3. The proposal (§2) set `defences.citadel {identifier, side,
inside}` and `defences.gates[]` tagged by `kind`, with `side` a compass side. ADR-056 made every
direction on the site a `Bearing`, and ADR-059 read lists with several kinds through a flat
helper struct.
Decision (Jeffrey, 2026-10-28, batch 3 design, one issue at a time):
- `defences.citadel {identifier, bearing_degrees, wall}`, optional, one per city. The citadel
  is part of `wall`, on the side of that wall's area the bearing gives, from the centre of
  that area; its outer side is the wall, as ADR-063 merges touching outlines. The proposal's
  `inside` is `wall`, the key the gates use (Jeffrey, 2026-10-29, stage 6 review: the citadel
  is part of the wall, not inside it). A ward around a castle is a pinned `defence` landmark
  instead, as the proposal says.
- `defences.gates[]`, tagged by `kind`: `road_gate {identifier, road, wall, end?}`, `postern
  {identifier, wall, bearing_degrees}` and `water_gate {identifier, wall, bearing_degrees}`.
  A gate stands wherever a road crosses a wall (F9), listed or not; a listed gate gets a name
  rules can point to, or is a gate without a road. `end` picks, of the points where the road
  crosses the wall, the one closest to that end; a road that crosses the wall more than once
  without `end`, or never, is a generation failure (exit 3) from milestone 3, because only
  the geometry shows it.
- Gates are read through the private `GateAsWritten`, as constraints are, so
  `bearing_degrees: 0x10` stays a reading error. `ConstraintFieldError` becomes `FieldError`,
  shared by rules and gates, with the shared helper `field_not_taken` (Claude: one error type
  for "a field of another kind" and "a missing field", instead of a copy per list).
- Validation: a citadel `wall` that is no wall; a gate `wall` that is no wall; a
  `road_gate` `road` that is no road; a `road_gate` `end` that is not one of that road's two
  ends; a broken citadel or gate bearing (`BearingOutOfRange`, `BearingAtCentre`). Citadel and
  gate identifiers join the file-wide checks. Only a `road_gate` has a `road`: the proposal's
  validation list names a `postern` or `water_gate` `road`, which is a reading error instead.
Rejected by Jeffrey: a `cave_gate` kind now; Bearna's cave mouth is a defensive structure,
not an opening in a wall, and waits for milestone 9 (#208). Rejected by Jeffrey in the stage 6
review: keeping `inside`, a citadel standing within the area on that side; `wall` plus a
`position: on_wall | inside` that keeps a free-standing citadel possible. Rejected by Claude:
`side` as a
four-word compass side, which ADR-056 replaced everywhere else; a tagged enum read directly,
which turns `0x10` into 16 before `Bearing` sees it (ADR-059).
Consequences: the generator ignores the citadel and gates until milestone 3. A citadel with
its own gates is future idea #209 (milestone 3, pass 2). Whether a rule may point to a gate or
the citadel, and in what order they are placed, is #188.

## ADR-065 The remaining presets in the specification (2026-10-29)

Context: #187, milestone 1 batch 3. The proposal (§2) lists `presets.style`, `packs`,
`reuse_positions`, `reuse_within_metres`, `reuse_weight` and `centre_radius_metres` with their
defaults; only `era` was in code. Only the style "ink" exists, and no rule pack exists besides
the default pack.
Decision (Jeffrey, 2026-10-28, batch 3 design, one issue at a time):
- `presets {era, style = "ink", packs = [], reuse_positions = false, reuse_within_metres =
  50, reuse_weight = 1, centre_radius_metres = 150}`. The defaults are the documented
  constants `DEFAULT_STYLE`, `REUSE_WITHIN_METRES` and `CENTRE_RADIUS_METRES`, and
  `Weight::DEFAULT` for `reuse_weight`, which is a `Weight` like a rule's weight.
- Errors: a `reuse_within_metres`, `reuse_weight` or `centre_radius_metres` of 0 is
  `ZeroSize`; a negative one is a reading error, as for every `Length` and `Weight`.
- A `style` not in `KNOWN_STYLES` or a `packs` entry not in `KNOWN_PACKS` is a warning
  (`UnknownStyle`, `UnknownPack`), like an unknown label (ADR-061): the file still generates.
- `Presets::new(era)` builds the presets of a file that gives only `era` (Claude: the test
  fixtures and the reading test share one source for the defaults).
Rejected by Jeffrey: an unknown style or pack as an error with exit code 2; no check until
packs exist. Rejected by Claude: an `Option` per field resolved later, which would spread the
defaults over every reader.
Consequences: the generator reads none of the new fields until the stage that uses each:
`centre_radius_metres` with the compass region rules, `reuse_positions` with placement,
`style` with rendering and `packs` with rule packs. `KNOWN_STYLES` and `KNOWN_PACKS` hold the
compiled-in names. When pack and style files are read, in the lookup order of ARCHITECTURE.md
§6 (the specification's directory, then `packs/` or `styles/`), the shell passes the names it
found to the warning check, so a pack file next to the specification is no warning (Claude,
review).

## ADR-066 Placement order from a dependency graph; rule targets checked (2026-10-29)

Context: #188, the last issue of milestone 1 batch 3. The proposal (§4) had a visibility rule:
a rule, road end or gate points only to something from an earlier stage (S0; S1 in the order
districts, walls, gates, citadel), something earlier in its own stage, or something pinned.
REQUIREMENTS.md F8 fixed the kind order crossings, open spaces, landmarks. Under those a
district `near` the market is an error, although the market can be placed once the districts
it points to exist.
Decision (Jeffrey, 2026-10-28, batch 3 design, one issue at a time):
- An object is placed after everything its rules point to; districts, open spaces, landmarks
  and crossings interleave in that order. This validates: a craft district `near` the market;
  the market `near` the harbour district and `in_district` the merchants district; the
  merchants district `near` the harbour district.
- The objects of the graph are districts, open spaces, landmarks, crossings, walls, gates and
  the citadel. An object waits for every target of its rules, a wall for every district and
  wall in its `encloses`, a gate and the citadel for their `wall`. A pinned landmark, open
  space or crossing is an input, so nothing waits for it. Site features (rivers, lakes, the
  harbour, canals, roads) and `core` are laid out in S0 and are never in a ring.
- Objects that wait for each other in a ring are the validation error `DependencyRing`,
  naming every object, each ring once. A ring of walls only stays `WallRing` (ADR-063)
  and is not reported twice.
- Rings start at the first object that can be pinned, else the first in F2 order, and
  name the rule behind each arrow (Jeffrey, 2026-10-29, stage 6). An object that can be
  pinned is a landmark, open space or crossing; the first is the first in F2 order among
  those. An arrow that is no rule is named by its field: `defences.walls[0].encloses
  old_town`, `defences.gates[0].wall town_wall`, `defences.citadel.wall town_wall`. The
  arrows are the field `arrows` of `DependencyRing`.
- The kind order crossings, open spaces, landmarks, each in file order, stays only as the
  tie-break among objects that are free to go. Milestone 1 only validates; #50 builds the
  order.
- A district rule pointing to a wall, gate or citadel stays an error,
  `DistrictRuleToDefence`, because walls, gates and the citadel are made from the districts;
  `inside_walls` and `outside_walls` on a district stay `DistrictWallRule` (ADR-060). A road
  end names only pinned places, as before (`RoadEndNotPinned`, ADR-061).
- Target checks (proposal §4, F3): a target that names nothing and is not `core` is
  `TargetMissing`; `inside_walls` and `outside_walls` take a wall and `in_district` and
  `not_in_district` a district, otherwise `TargetOfWrongKind`; `near` and `far_from` take
  anything with a position, or `core`.
- File order is the list order of F2: walls, citadel, gates, open space, crossings,
  districts, landmarks (Claude). So Jeffrey's ring "a craft district near the market, the
  market near the craft district" is named `open_space: market -> craft -> market wait
  for each other in a ring (open_space[0].constraints[0] near craft;
  districts[0].constraints[0] near market); remove a rule, or pin a landmark, open space
  or crossing in the ring`.
- A canal is a target with a position, like a river: some industries need to be near a
  canal (Jeffrey, 2026-10-29, stage 6; the proposal's list of positioned identifiers predates
  canals, ADR-057).
- A rule that points to its own object is a ring of one, as a wall that encloses itself is
  (Jeffrey, 2026-10-29, stage 6).
- A rule that is already an error, a district rule to a wall, gate or citadel or a target of
  the wrong kind, adds nothing to the graph, so one mistake gives one error (Jeffrey,
  2026-10-29, stage 6).
- Every object is named in at most one reported ring; once that ring is fixed, the next run
  shows a ring that shared an object with it. This is how Cargo, rustc, Bazel and Python's
  `graphlib` report cycles: one path with the reason for each step (Jeffrey, 2026-10-29,
  stage 6, after an online check of those tools and Terraform). The search does not walk
  through an object of a ring it already reported (Claude, review). The wall ring search of ADR-063 is
  the shared function `rings` for both graphs.
- A file with an identifier used twice gets no target checks and no ring search: the
  duplicate is already `DuplicateIdentifier`, and the two objects would be one object of
  the graph and could give a false ring (Claude, review).
Rejected by Jeffrey: fixed stages in pass 1 with the graph in pass 2; a separate #50 design
session first.
Rejected by Jeffrey: the first object in F2 order; the object written highest in the file
(needs line positions the core does not have); alphabetical order; a ring listed as a set
without direction.
Rejected by Jeffrey: a canal not counting as a target; a rule pointing to its own object as
an error of its own; the arrow kept for a rule that is already an error, which reports one
mistake twice; every ring, whose number can grow exponentially with the objects; every ring
up to a settable limit; one error per tangle (strongly connected component) listing its
members and arrows, as Terraform does; one ring path per tangle plus the rest of the
tangle.
Rejected by Claude: a second ring search beside the wall ring search.
Consequences: issue #50, moved to milestone "3 Macro layout, pass 1", builds the placement
order from this graph. The proposal §4 visibility rule and the fixed kind order of F8 are
superseded. ARCHITECTURE.md §4 still shows districts in S1 before the placement of S2; #50
rewrites those rows with the order.

## ADR-067 Microsoft Pragmatic Rust Guidelines: what we adopt (2026-10-29)

Context: #212, a side lane (ADR-053). On 2026-10-29 Jeffrey asked to check the Microsoft
Pragmatic Rust Guidelines (https://github.com/microsoft/rust-guidelines) against our documents.
A comparison sorted each guideline into four groups: covered by a rule we already have,
conflicting with an earlier ADR, new to us, and not applicable. Jeffrey chose to decide the new
guidelines one at a time, to reopen three conflicts (M-SMALLER-CRATES, M-INTEGRATION-TESTS,
M-CANONICAL-DOCS) and to record the other conflicts as rejected without discussion.
Decision (Jeffrey, 2026-10-29, #212, one guideline at a time):
- M-SMALLER-CRATES: `specification`, `validation` and `units` move out of `citymap-core` into
  a new crate `citymap-specification`, which `citymap-core` depends on. The split is #214,
  after batch 3. `Seed` moves with them, next to the specification's `seed` field; core's
  `random` module imports it, and the three modules keep their names, so the main type is
  `citymap_specification::specification::Specification` (Jeffrey, #214). Rejected by Jeffrey: one crate per stage as each
  stage arrives (the compiler would enforce the stage order, at the cost of eight more crates,
  one per stage module); keeping one core crate; moving all of `random`, with `rand_pcg` and
  `identifier`, into the new crate; a plain `u64` seed in the specification that core wraps;
  the specification types at the crate root through a private module and `pub use
  specification::*` (a hidden re-export, explicit over implied); renaming the module, which
  puts a second word in the code for what the documents call a specification.
  Purity covers every library crate, not only core: only program crates (`citymap-command-line`
  now, a UI later) read or write files, the clock or the environment; render therefore gets its
  label fonts embedded at build time, never loaded from the system (Jeffrey, #214). Rejected by
  Jeffrey: naming core and specification only, which leaves render and future crates undecided;
  leaving the rule on core, with the specification crate's purity stated only in its doc comment.
- M-INTEGRATION-TESTS: tests that use only public items go in one test program per crate,
  `crates/<crate>/tests/<crate_with_underscores>/main.rs`, one module per topic; the folder is
  named after the crate with underscores, so the program's name in `cargo test` output is the
  crate's name in Rust code; tests of private functions stay in `mod tests`. Existing tests move in separate issues, one per file, starting with
  `validation.rs` in #215 after #214. The other files with tests are checked one by one when
  their turn comes: `yaml.rs`, `units.rs`, `geometry.rs`, `identifier.rs`, `random.rs`,
  `site.rs`, `specification.rs`, `town_core.rs`, `arguments.rs`. Until #219 and #220 land, a
  new public-only test in `citymap-command-line` or `citymap-render` goes into that crate's
  existing test file. Rejected by Jeffrey: the rule for new tests only; keeping tests next to
  the code; for new tests before #219/#220, a new module of the single program created early,
  or a new top-level `tests/*.rs` file folded in later; for the folder, one fixed name such as
  `tests/integration/` for every crate, or no naming rule with a name picked per issue.
  Builders shared by a test program's modules live in its `support.rs`, even while one module
  uses them, so a topic module holds only tests (Jeffrey, #215). Rejected by Jeffrey: the
  builders back in `validation.rs` until a second module needs them; only the widely used
  builders in `support.rs` and the rarely used ones next to their tests.
- M-CANONICAL-DOCS and M-MODULE-DOCS: an `# Examples` section with a doctest on the main
  entry points only, on top of the three lines like `# Errors`; a module's `//!` doc may be
  longer to explain how its items work together; every other item keeps the three-line
  target. A main entry point is a public function another crate calls, or the one function
  that runs a stage; Claude names each new one in the PR body and Jeffrey overrules in review.
  Claude names each longer module doc and its reason in the PR body, and Jeffrey decides. The
  doctests are #216. A doctest that needs a whole specification writes it out in hidden `# `
  lines, about 50 per doctest (Jeffrey, #216). Rejected by Jeffrey for that: a public
  constructor of a small valid specification, which is public API only examples need; no
  doctest on those entry points, with an exception in this rule. Rejected by Jeffrey for the
  rule: every canonical section on every public item and
  comprehensive module docs, which drops the three-line target; keeping the three-line target
  unchanged; Jeffrey deciding each main entry point with no written test; every public
  function another crate calls, with no stage rule; longer module docs without being named.
- M-WEASEL-WORDS: no `Manager`, `Service`, `Factory`, `Handler`, `Helper`, `Util` or
  `Processor` in our names; reviewer test: does the name say what it does without that word?
  No code changes; no name has one today. Rejected by Jeffrey: only Microsoft's three words
  `Manager`, `Service` and `Factory`; rejecting the guideline.
- M-PANIC-MESSAGE: every `assert!`, `assert_eq!`, `panic!` and `unreachable!` in production
  code names the broken invariant, like `expect`; `todo!` and `unimplemented!` are forbidden
  in production code; tests are exempt. The clippy restriction lints
  `missing_assert_message`, `todo` and `unimplemented` enforce it, added with the lint list
  of #218. No code changes today. Rejected by Jeffrey: the rule without the ban on `todo!`
  and `unimplemented!`; rejecting the guideline.
- M-TAUTOLOGICAL-TESTS: a test never restates a constant or mirrors the code's branches;
  reviewer test: could this test fail without a bug? The tautological half of
  `presets_take_their_defaults` was dropped in #213. Rejected by Jeffrey: adopting the rule
  and leaving #213 unchanged; rejecting the guideline.
- M-PUBLIC-DEBUG: `missing_debug_implementations = "warn"` in `[workspace.lints.rust]`; with
  `-D warnings` CI fails on a public type without `Debug`. The lint is part of the list of
  #218. No code changes today. Rejected by Jeffrey: a written rule without the lint;
  rejecting the guideline.
- M-SINGLE-ITEM-PATH: a public item has one path; `pub use` only for an item of a private
  module (as `citymap_render::RasterError`); reviewer test: can this item be named two ways?
  No code changes. Rejected by Jeffrey: rejecting the guideline.
- M-CARGO-WORKSPACE: every dependency version in `[workspace.dependencies]`, features per
  crate. The move is #217, before #214. `default-features = false` goes in the workspace
  entry (#217): Cargo lets a crate that writes `workspace = true` add features but not switch
  defaults off. Rejected by Jeffrey: doing it inside #214; rejecting the guideline. Rejected
  by Cargo: `default-features` per crate, as #217 first said.
- M-FIRST-DOC-SENTENCE: the first sentence of a doc comment is one line of at most 15 words;
  every doc comment a PR adds or edits follows it; existing comments change only when
  touched. Rejected by Jeffrey: rewriting all doc comments now; rejecting the guideline.
- M-LOG-STRUCTURED, without OpenTelemetry field names: event names `stage.object.action` in
  full words (`site.river.placed`); values in named fields with full-word names
  (`length_metres`); messages hold no formatted values. The scheme is in ARCHITECTURE.md §4b
  and applies from the first `tracing` event. OpenTelemetry's field-name list is left out:
  nothing but a terminal reads our logs, and its names break the full-words rule (ADR-035);
  adopting it is a new decision if the tool ever runs as a monitored service. Rejected by
  Jeffrey: deferring the scheme until the first event; rejecting the guideline.
- M-STATIC-VERIFICATION: the seven compiler lints, the clippy groups and the guideline's
  restriction list without `too_long_first_doc_paragraph` (it clashes with
  M-FIRST-DOC-SENTENCE, which changes existing comments only when touched), plus the three
  panic lints of M-PANIC-MESSAGE. The guideline's `literal_string_with_formatting_args =
  "allow"` is left out: the lint is in the `nursery` group, which we do not enable (clippy
  0.1.99, tested 2026-10-29), so the line would change nothing; enabling `nursery` is a new
  decision that settles this lint too. The list and the work on its warnings are #218. Two
  lints of the list need an exception there, proposed by Claude and decided by Jeffrey in the
  #218 review: `multiple_crate_versions` stays on and `clippy.toml` names the one duplicate
  among normal dependencies under `allowed-duplicate-crates`: `miniz_oxide` 0.8 and 0.9, both
  inside `png` under `resvg`, out of our reach; a new duplicate fails CI and is decided on
  purpose, and the entry goes when `png` moves to 0.9 (Jeffrey, #218). Rejected by Jeffrey:
  `multiple_crate_versions = "allow"`, which lets new duplicates in unnoticed. `clippy.toml` lists `core::fmt::Display` under
  `allow-renamed-params-for`, so `fmt` keeps the full-word parameter `formatter` (ADR-035)
  instead of the trait's `f`.
  Rejected as tools: cargo-audit (`cargo deny` already reads the RustSec database), cargo-udeps (nightly
  only; CI is stable, ADR-013), cargo-hack (we have no cargo features) and miri
  (`unsafe_code = "forbid"`). Rejected by Jeffrey: the compiler and panic lints only;
  rejecting the guideline; adding the `literal_string_with_formatting_args` allow to match the
  guideline line for line.
CODING_STANDARDS.md keeps each rule, its decider and its ADR number; the rejected alternatives
live only in DECISIONS.md (Jeffrey, 2026-10-29). Three older rules had theirs only in
CODING_STANDARDS.md and are recorded here:
- A GitHub Action pinned to a commit SHA has its version tag as a comment on the same line
  (Jeffrey, 2026-10-19). Rejected: versions only in the commit message, which review found
  unreadable.
- Doc comments on every public item (Jeffrey, 2026-10-19). Rejected: no doc comments at all;
  doc comments on modules only.
- A local build with `target-cpu` set is the user's own deviation (PR #18, 2026-10-19).
  Rejected: a build script that fails when `target-cpu` is present, which would also block
  legitimate local experiments.
Rejected by Jeffrey for this layout: keeping the rejected alternatives in both files; trimming
only the ADR-067 bullets and leaving the three older ones; a separate ADR for the three older
rules.
Rejected by Jeffrey (2026-10-29, #212): M-FROM-ERROR, `#[from]` with a bare `?` where the
conversion adds no context (one case, `crates/citymap-command-line/src/generate.rs`). Every
error conversion stays a visible `map_err` at the call site, one pattern everywhere (explicit
over implied).
Rejected by Jeffrey (2026-10-29, #212, recorded without discussion), because each breaks an
earlier decision:
- M-SHORT-NAMES: breaks names in full words (ADR-035).
- M-APP-ERROR and M-ERRORS-CANONICAL-STRUCTS: break the `thiserror` enums with an exit code
  per variant (ADR-029, ADR-043).
- M-FAST-HASHER: breaks the `HashMap` ban that keeps the output deterministic (ADR-031).
- M-TARGET-CPU: breaks the same output on the same machine and toolchain (ADR-020).
Not applicable, so not decided: the guidelines on `unsafe`, FFI (calling code written in C or
another language), macros, async, builders, cargo features and the ergonomics of a library used outside this workspace.
Consequences: the code changes are #214 to #220; #217 comes before #214, #215 and #216 come
after it, and #219 and #220 fold the existing `tests/*.rs` programs of `citymap-command-line`
and `citymap-render` into one program each. The rules above are in CODING_STANDARDS.md and
ARCHITECTURE.md §4b and apply from this ADR on; a rule that needs one of those issues says from which issue on it applies.

## ADR-068 The validate command (2026-10-29)

Context: #191, REQUIREMENTS.md F18 and F20: `validate <specification>` reads and checks a
specification without generating.
Decision (proposed by Claude while Jeffrey was away; the success line and the population warning decided by
Jeffrey, #191; the rest Jeffrey decides in the #191 review):
`validate` and `generate` read a specification through one function, `validate::read_valid`
(read the file, read the YAML, collect the warnings, check every rule), so both commands
report the same errors with the same exit codes (ADR-043). `validate` prints the warnings of
ADR-061 on stderr like `generate` and never writes a file. On success it prints one line,
`<file> is valid`, on stdout. A population inside `POPULATION` but outside 1,000 to 200,000
(ADR-021) is a warning, `PopulationExtrapolated`, never an error (Jeffrey, #191); field paths
for YAML reading errors stay with #138.
Rejected by Jeffrey: printing nothing on success, which leaves a terminal user without an
answer; the population warning in its own issue, or in #138 next to the field paths. Rejected (provisional until Jeffrey's review): printing the file and the warning count;
a second reading function for `validate`, which could drift from `generate`.
Consequences: `generate`'s reading code moves into `validate.rs`; ARCHITECTURE.md already
names `validate`.

## ADR-069 A specification forbids YAML anchors, aliases, merge keys and tags (2026-10-29)

Context: #189. A specification is plain data: the value the generator reads is the text at
that spot (ARCHITECTURE.md §1, principle 1). YAML anchors, aliases, merge keys and tags break
that, and `serde-saphyr` accepted all four by default.
Decision (Jeffrey, 2026-10-29, #189, one question at a time):
- Every anchor is rejected, also one no alias uses (`max_anchors: 0`); an alias can then only
  name a missing anchor, and that error becomes the alias error. Rejected by Jeffrey:
  rejecting only aliases, which lets an anchor that does nothing pass.
- Merge keys are rejected with their own error (`merge_keys: MergeKeyPolicy::Error`), so the
  error names the `<<:` the writer typed. Rejected by Jeffrey: leaving them to the alias rule.
- Tags other than the YAML core tags are rejected (`reject_unsupported_tags: true`). What
  passes: the core tags (`!!str`, `!!int`, `!!float`, `!!bool`, `!!null`, `!!seq`, `!!map`),
  also written verbatim (`!<tag:yaml.org,2002:str>`) or through a `%TAG` handle that resolves
  to them, and the non-specific tag `!`; a test shows `!!str`. `!!binary` passes but is ignored
  (`ignore_binary_tag_for_string: true`), so the value is the base64 text as written, not the
  decoded bytes; `!!timestamp` fails as a reading error on our fields (Jeffrey, #189, after
  the review found that `!!binary` decoded silently). Rejected by Jeffrey for `!!binary`:
  rejecting it and `!!timestamp` with a second pass over the parser events; leaving it as a
  known gap. Rejected by Jeffrey: a second
  pass over the parser events that rejects every tag (30 to 40 lines, the file parsed twice).
- The `yaml` facade maps the four errors to `YamlError::Forbidden { construct, position }`
  with our own wording and a fix; every other error stays `YamlError::Reading`. Rejected by
  Jeffrey: passing them through `YamlError::Reading` with the YAML crate's message, which
  tests would match as text.
Proposed by Claude while building, after the design; Jeffrey decides in the #189 review:
the options set no alias budget.
Rejected (provisional until that review): `max_aliases: 0` next to `max_anchors: 0`, a setting
that can never trip, because every alias needs an anchor and the anchor fails first.
Consequences: rule pack files read through the same `from_text` and follow the same rules.
The reported position is the YAML crate's: an alias or merge key where it starts, an anchor
or a tag at the value it marks, which for a mapping is its first key on the next line.

## ADR-070 The specification's JSON schema (2026-10-29)

Context: #190, ARCHITECTURE.md §6: `citymap schema` writes the specification's JSON schema,
generated from the Rust types, committed as `documentation/specification.schema.json`.
Decision (Jeffrey, 2026-10-29, #190, one question at a time):
- `schemars = "=1.2.3"` (MIT, published 2026-10-12; builds for wasm32, no I/O): a plain
  `#[derive(JsonSchema)]` on every specification type in `citymap-specification`, always on;
  `serde_json` becomes a normal dependency there for the hand-written schemas. The orphan rule
  allows the derive only in the crate that defines the types. Rejected by Jeffrey: the derive
  behind a cargo feature `schema` (our first feature, about 50 `cfg_attr` lines, an extra CI
  build); a hand-written JSON file that nothing keeps in step with the types.
- `Constraint` and `Gate` build their schema by hand as a `oneOf` with one entry per rule or
  gate kind: the kind's word, its fields and the shared ones, its required fields, no other
  key. The entries come from the same `fields` tables the reading code checks against, plus a
  `required` table per kind. Rejected by Jeffrey: the flat schema the derive gives through
  `try_from`, where every key of every rule is optional.
- Draft 2020-12, `schemars`' default. Rejected by Jeffrey: draft-07 for older tools.
- `Length`, `SignedLength`, `Rotation` and `Bearing` write their schema by hand, with the
  ranges their types and validation enforce (Rotation 0 up to 360, Bearing 0 to 359 or a
  compass word).
- Licence: `MIT-0` joins the `deny.toml` allow list, for `borrow-or-share`, which both JSON
  Schema validators tried (`jsonschema`, `boon`) pull in. MIT-0 is MIT without the notice
  requirement and fits MIT OR Apache-2.0 (ADR-012). Rejected by Jeffrey: no validator, with
  tests that only inspect the schema's JSON; exempting dev-dependencies from the licence check.
- `jsonschema = "=0.58.6"` (MIT, published 2026-10-06; `default-features = false`, so no HTTP
  or file resolving) is a dev-dependency of `citymap-command-line`: tests check that the
  example passes and that a rule with a missing or foreign key, an unknown rule, a bearing of
  400 and an unknown key fail.
Rejected by Claude: `boon` 0.6.1 as the validator, last released 2025-01-07, with the same
MIT-0 dependency.
- Facade: `schemars` and `serde_json` are used in `citymap-specification` without a facade,
  for the derive and the hand-written `JsonSchema` impls (`json_schema!`, `Schema`,
  `SchemaGenerator`, `Map`, `Value`); the orphan rule leaves no other place. The `schema`
  module in `citymap-command-line` is the facade for building the whole document. This is
  the exception CODING_STANDARDS.md "Naming" asks for, following from Jeffrey's first
  answer; Jeffrey confirms it in the #190 review.
Consequences: every key an object does not require also accepts `null` in the schema,
because the YAML reader reads an empty `landmarks:` as the default. Known differences between
the schema and `citymap validate`, all in the editor only:
- The editor underlines a file `validate` accepts: a number or boolean where text is expected
  (`name: 1984`), a quoted number (`population: "6000"`, `bearing_degrees: "90"`), a key a rule
  or gate kind does not take written as `null`, and a turn that rounds up to 0 (`-0.001`).
- The editor accepts a file `validate` rejects: a bearing written `90.0`, `0x10` or `007`
  (ADR-059), `seed: 1.0`, `centre` as a coast or band bearing, `width_degrees` outside 1 to
  360, `schema: 2`, and a required field of a rule written as `null`.
`specifications/example.yaml` starts with the `yaml-language-server` line.

## ADR-071 A pinned object's centre lies inside the site (2026-10-29)

Context: #192, specification proposal §5: a pinned landmark, open space or crossing whose
position or footprint lies outside the site is an error. The issue and the proposal say the
check is in `citymap-command-line`, not in core.
Decision (Jeffrey, 2026-10-29, #192):
- The check is part of `validation::validate` in `citymap-specification`, with the other
  rules, so a UI gets it without repeating it (ADR-046). `citymap-specification` is not core,
  so the check is still outside core as the proposal asks.
- Only the centre of a pinned object's `resolved` placement must lie inside: `x` and `y` at
  most `extent_metres`; the edge counts as inside, and `Length` is never negative. A footprint
  may stick out over the edge, so no sine or cosine and no `libm` is needed.
- An unpinned `resolved` placement is a hint for `reuse_positions` and is not checked.
Rejected by Jeffrey for the place: a separate check in core through the `geometry` facade,
called after validation (two error lists in two crates); the check in `citymap-command-line`
as the issue says, which ADR-046 rejected.
Rejected by Jeffrey for the strictness: every corner of the turned footprint inside (needs
`libm` in this crate); the centre inside with a warning for a footprint that sticks out.
Consequences: `ValidationError::PinnedOutsideSite` names the placement's field, the centre and
the extent.

## ADR-072 CI runs on every pull request (2026-11-09)

Context: #244. The PRs of a stack target the branch below (stacked PRs), and CI ran only on
pull requests to `main`, so a stacked PR got no CI until the PR below it was merged.
Decision (Jeffrey, 2026-11-09): the `pull_request` trigger in `.github/workflows/ci.yml` has
no branch filter, so CI runs on every pull request whatever its base; pushes still run CI on
`main` only. A stacked PR may run CI twice: once against the branch below, once after the
rebase onto `main`.
Rejected by Jeffrey: CI only on pull requests to `main`, where each stacked PR waits for its
first CI run until it targets `main`.

## ADR-073 Picking up an issue: the pick-up-issue skill (2026-11-23)

Context: #261. Jeffrey uses a start-ticket skill at work that runs the same kind of method as
ADR-040, with steps ADR-040 lacks. The milestone 2 preparation notes were lost because they
lived in a temporary folder.
Decision (Jeffrey, 2026-11-23), amending ADR-040; the seven stages and their order stay:
- A1: the procedure is a project skill, `.claude/skills/pick-up-issue/SKILL.md`. It holds the
  order of the steps; the rules stay in CLAUDE.md, this log and CODING_STANDARDS.md.
- B1: a pre-flight check before reading the issue: a clean working tree, not on another
  issue's branch, the worktree in use, an existing branch or PR of the issue, its labels and
  milestone, and open issues it depends on. Claude never stashes without Jeffrey's answer.
- C1: once per issue Claude asks "quick check or full grill?", with a recommendation; the
  answer sets how many questions come before the plan. After the questions, Claude writes an
  expanded plan (files, tests, decision entries); Jeffrey's yes on the expanded plan is the
  yes that ends stage 1.
- D1: the plan lives in `.claude/plans/issue-<number>.md` in the main checkout, ignored by
  git, with a decisions log of every choice made during build, review and cut. The log is a
  working note; a design choice still gets its entry here in the same commit.
- E1: at most 10 changed files per PR, `.snap` files not counted. A larger plan is split into
  slices of one PR each (I1 says how). A plan that cannot be split says so, and Jeffrey
  decides on it with his yes.
- F1: the joint review in the conversation (stage 6) stays before the PR (stage 7), and
  "review again" (stage 5) stays. One slice reaches its PR before the next slice starts
  stage 2.
- G1: stage 6 starts with a fixed hand-back: status; three to six major changes, each with
  `file:line`, the reason, the rejected alternative, the cost and the Rust idioms; where the
  build left the plan; the choice Claude is least sure about; a test guide with numbered
  manual checks, a list of what needs no manual check and why, and every gap named. A short
  version goes into the PR body.
- H1: each PR of a stack opens right after its own stage 6, with `gh pr create` on the
  branch below, never with `gh stack submit`; Jeffrey merges bottom first while the next
  slice is built. After each merge Claude runs `gh stack sync`, and `git rebase --onto` when
  the squash merge leaves the merged commits in the branch above, before the next PR is
  ready.
- I1: a split issue becomes a parent issue with one GitHub sub-issue per slice. The pickup,
  the plan file and Jeffrey's yes happen once, on the parent; each sub-issue goes through
  stages 2 to 7 and gets one PR that closes it; the PR of the last open sub-issue also
  closes the parent. A slice is stacked only when it builds on the slice before it, otherwise
  it starts from `main`; Claude proposes this per slice in the plan, and Jeffrey's yes
  decides.
Rejected by Jeffrey: A2 only amending ADR-040 and CLAUDE.md without a skill; A3 one
start-ticket skill generalised for work and this project; B2 start-ticket's checks without
the branch, label and dependency checks; B3 no pre-flight check; C2 always a full grill; C3
Claude chooses the depth alone; D2 the plan as an edited comment on the public GitHub issue;
D3 a plan file committed on the branch and deleted before the PR; D4 no plan file; E2 one
issue with several stacked PRs, only the last closing it; E3 no file limit; F2 the PR opened
first and reviewed on GitHub, without the joint review; F3 a draft PR opened before the joint
review; G2 the hand-back without a test guide; G3 no fixed hand-back; H2 all PRs of a stack
opened together after the last stage 6; H3 each PR of a stack opened after its stage 5, with
stage 6 before the merge (Jeffrey's rule of 2026-11-09, retired); I2 independent new issues,
each picked up in full; I3 one issue with several stacked PRs (E2).
Consequences: CLAUDE.md "Seven stages per issue" names the skill. CODING_STANDARDS.md
"Review hygiene" holds the file limit. `.gitignore` ignores `.claude/plans/`. LEARNING.md
explains "skill" and "plan file". `analysis/check_documents.py` also checks `.claude/skills/`
for hedge words (Jeffrey, 2026-11-23; rejected by Jeffrey: a separate issue later, no check
for skills). ADR-040 stays in force for everything this entry does not
change.
Amended 2026-11-23 (Jeffrey, during #267), replacing E1: 10 changed files per PR, `.snap`
files not counted, is a target, not a hard limit. A change is split only into vertical
slices: each slice delivers working, presentable behaviour on its own, one feature or use
case per PR with its tests and its visible effect. A slice is never a layer that does
nothing by itself, such as specification fields that no code reads. When no such split
exists, the PR exceeds 10 files, and the hand-back (G1) states the file count. Claude
proposes the slices or the single PR in the expanded plan; Jeffrey's yes decides. Jeffrey's
reason: "there's no reason to make half work"; at his job a new model, controller and UI is
split by use case, each use case built through the whole stack, not by layer. #267 shipped
as one PR of 12 files (#278). Rejected by Jeffrey: splitting by layer to stay under 10 files
(half work, the original E1 as applied); E3 no file limit (stays rejected: the target still
makes Claude look for a vertical split first).

Amended 2026-11-25 (Jeffrey), replacing the merge order in H1: Jeffrey lands a stack on
GitHub by merging its top pull request. GitHub's stacked pull requests then merge every pull
request below it as well, with the same history as merging each one from the bottom up: one
squash commit per pull request on `main`, each closing its own issue. Merging a mid-stack
pull request lands that part and retargets the ones above it. Afterwards Claude fetches
`main` and drops the merged branches from the local stack; no sync between merges is needed.
The local `gh stack` extension can lag behind GitHub's record of the stack; GitHub's record
counts. Rejected by Jeffrey: merging bottom first one pull request at a time (Claude's rule, which
GitHub's documentation and the merge of #283 to #289 showed to be needless); collapsing the
stack into one commit (loses one commit per issue).
Also (Jeffrey, 2026-11-25, after the test audit #293): several PRs from one piece of work go
into one stack, even when they change separate files, so Jeffrey merges them once from the
top. Only work that must land on its own timeline is a separate PR from `main`. Rejected by
Jeffrey: separate PRs from `main` for one piece of work (each merge forces the others to take
`main` and run CI again, as #294 to #297 did).

## ADR-074 A direction facade over libm in the specification crate (2026-11-23)

Context: #270, split from #264 by the 10-file limit (ADR-073, E1). Jeffrey's rule Y4 (ADR-075)
needs validation to check that a cliff, a plateau's edge or a coastline crosses the site. For
a line toward bearing θ at distance d that holds when |d| < half-side × (|sin θ| + |cos θ|),
and a bearing is any whole degree, so the check needs sine and cosine, which go through
`libm` (ADR-020).
Decision (Jeffrey, 2026-11-23, answer AA1): `citymap-specification` depends on `libm`, behind
the module `direction`, the only caller of `libm` in the workspace. `direction::toward(degrees)`
gives a one-metre step along the site's x axis (toward the east) and y axis (toward the
north). S0 reuses it for every bearing from #265 on. This reverses, for this module, the part
of ADR-071 that rejected `libm` in this crate. The step's parts are `x` and `y`, as on a
`Point`, not `east` and `north`: a part can be negative, and an `east` that points west is
wrong by its name (Jeffrey, review of #271).
Rejected by Jeffrey: AA2 a limit of the corner distance in every direction (a cliff toward
north at 1.3 half-sides would pass and not show); AA3 a table of 91 whole-degree sines in our
own code (data to check against a source); AA4 lines checked in S0 instead of validation (two
places for one rule).
Consequences: `libm` is pinned in the workspace dependencies. ARCHITECTURE.md §2 names the
module. This amends ADR-020 and CODING_STANDARDS.md: code no longer calls `libm` directly but
through `direction`, and the `clippy.toml` reasons for the banned std methods point there.

## ADR-075 Terrain placement in the specification: shares or metres (2026-11-23)

Context: #264, sub-issue 1 of #263 (milestone 2, pass 1). The full grill of #263 settled how
S0 reads the terrain words; the specification needs the fields those answers name.
Decision (Jeffrey, 2026-11-23, stage 1 of #263):
- P1: `presets.height_grid_points_per_side`, the number of height points along each side of
  the site, `HEIGHT_GRID_POINTS_PER_SIDE` (4,096) when the file gives none: at least one
  point per pixel of a 4K map (O1). It lives in the specification, so the file shows how its
  map was made.
- R4, T1, U4: every placement is a default the file can override. Hills and hollows take an
  optional `distance_fraction` (a share of the half-side, 0 or more) or `distance_metres`;
  cliffs, plateaus and the coast take a signed `distance_fraction` (negative lies beyond the
  centre) or a signed `distance_metres`. A coast takes `depth_fraction` or `depth_metres`
  (bay only) and `width_fraction` or `width_metres` (bay, strait; an estuary's mouth moved
  to the river by ADR-076 AAA1), a share
  more than 0 up to 2, or metres up to the site's side. Writing both forms of one measure is
  an error. Jeffrey's rule: a placement rule is a default that a description in the
  specification overrides.
- Y4, the window rule: the map is a window, so a feature may extend past the edge, but part
  of it must lie on the site, as a river between two edge stretches and a land-cover band
  already do. A hill's or a hollow's circle must overlap the site: its distance is less than
  the half-side plus its radius straight ahead, or √2 × the half-side plus its radius toward
  a corner, so a hill in the very corner passes. A cliff, a plateau's edge or a coastline
  must cross the site: |distance| is less than half-side × (|sin θ| + |cos θ|), through the
  `direction` facade (ADR-074), rounded to the centimetre. A share is turned into metres
  before the check. The error names the lowest and highest distance that still reach the
  site, both included, in the field's unit and its 0.01 steps (Claude). Rounding the line's
  limit to the centimetre can reject a line that crosses the site by less than 1 cm; that is
  accepted (Claude).
- Z1: a distance on a hill or a hollow `at: centre` is an error, because `centre` has no
  direction to measure along.
- V1: a cliff's ground drops away from the centre, as the field already says; a wall rising
  behind the town is written as a plateau. Amended by ADR-076 FF4: a cliff may name its low
  side.
Decision (Claude, in the plan Jeffrey approved): a share is a `Fraction`, rounded to 0.01
like `Rotation`, because a share describes the look and metres give a hard measure;
`height_grid_points_per_side` is 16 to 16,384 (16,384 is about 1 GB); a coast field its
shape has no use for (`depth_` on a strait, any size on an open coast) is an error, so a
file never carries a value that changes nothing.
Rejected by Jeffrey: P2 the number in the default rule pack; P3 a command-line option; R1
shares only; R3 required metres on every coast; R2 fixed metres from real harbours; T2 a hill
touching the site edge; T3 a hill centred on the edge; T4 a seeded point in the direction's
wedge; Y1 distances up to the half-side straight ahead (a hill in the corner fails); Y3 share
ranges that change with the direction; Y2 no limit on metres; Z2 a distance at the centre
allowed and ignored; Z3 a distance at the centre with a new meaning; U1 distances from 0 to 1 with a coast-facing cliff always on the shoreline; U2 a fixed
0.5; U3 a required `distance_metres`; V3 an optional `drops` field per cliff (Claude's
recommendation); V2 cliffs that rise toward their bearing.
Rejected by Claude: one field that takes either `40%` or `600` (a parser like `Bearing`'s,
for no gain over two named fields); a share rounded to 0.0001 (finer than a described look
needs).
Consequences: ARCHITECTURE.md §3 names the new fields. Files without them read and write
back without them; a written-back file gains `height_grid_points_per_side: 4096` under
`presets`, as it gains the other preset defaults. S0 reads the fields from #265 on.

## ADR-076 S0 terrain in pass 1: one ground, a square grid of centimetres (2026-11-23)

Context: #265, sub-issue 2 of #263 (milestone 2, pass 1; plan approved by Jeffrey on
2026-11-23 after a full grill). Research: `documentation/research/several-grounds-2026-11.md`
(#196), `terrain-shapes-and-drawing-2026-11.md`, `height-field-drain-2026-11.md` (#167).
Pass 1 decides only the questions that shape its code (Jeffrey, option 1); the rest are
pass 1 placeholders, listed in the deepen issue of #263.
Decision (Jeffrey, 2026-11-23):
- K1: S0 builds one ground with a stable identifier from the fixed word `surface`, of the new
  identifier kind `ground`. Everything S0 outputs about terrain belongs to a ground, and the
  model JSON names it; other stages read heights through `height_at(ground, point)`.
- L1: a ground's heights lie on the corners of a square grid and are blended inside each
  square (bilinear). A cliff is one square wide in the heights and keeps its own named line
  (Q10), from which it is drawn.
- M1: every S0 random-stream key includes the ground: `("site", ground, cell)`. Pass 1 draws
  no random numbers in S0; the key matters from pass 2 on, and a second ground later leaves
  the surface's numbers unchanged.
- N1: a height is a whole number of centimetres in an `i32`. Each feature rounds its own
  contribution once, and contributions are added as integers, so the order of the features
  cannot change a height. The model JSON gives heights in metres with two decimals.
- O1, P1: the grid has `presets.height_grid_points_per_side` points per side, 4,096 by
  default, at least one point per pixel of a 4K map at any site size (ADR-075). Export size
  never changes the grid (Claude: the model would otherwise depend on a rendering choice).
- Q4: the coast's shape word draws the sea as an area; sea is never "below 0 m", so a polder
  below sea level stays land (Jeffrey: Amsterdam). Land within a shore distance runs down to
  the shoreline's height: 0 m, or a cliff's height when a cliff faces within 45 degrees of
  the coast and gives no distance of its own (Dover), as a default only.
- S5: a hill or a hollow is a footprint that turns a point into u (0 at the top, 1 at the
  foot), then the profile (1 - u^p)^q; pass 1 builds a circle with p = q = 2.
- T1, its default: a hill or a hollow without a distance lies at 0.5 of the half-side
  toward `at` (`POINT_DISTANCE_FRACTION`); `at: centre` puts it on the centre.
- W1: S0 does not drain the height field in pass 1. The first stage that needs to know where
  water flows adds a drainage query in its own PR and decides then how pits are treated, so
  polders and hollows stay as written. This answers #167.
- BB5: a slope is at most 5,671 metres per kilometre, tan 80 degrees, nearly vertical
  (`STEEPEST_SLOPE_METRES_PER_KILOMETRE`); validation reports a steeper one with its field.
  Jeffrey: a magical world may be steep, but a whole site tilted toward 90 degrees is a stack
  of levels, written as cliffs and plateaus. The limit keeps the slope's share of a height
  far inside the `i32` of centimetres.
- CC2: a hill's height, a hollow's depth, a cliff's height and a plateau's height are each at
  most 100,000 metres (`TALLEST_FEATURE_METRES`), and a site has at most 64 hills, at most
  64 hollows and at most 64 cliffs (`MAXIMUM_TERRAIN_FEATURES`; the cliffs from #267, proposed by
  Claude for the same reason and confirmed by Jeffrey); validation reports a value or a list above the limit with
  its field. Jeffrey chose room for a very magical world. With these limits every sum of
  heights stays far inside the `i32` of centimetres, so no valid file stops S0.
- DD1: a hill or a hollow whose radius is smaller than one square of the height grid is
  accepted, and `warnings` names its radius field and the square's side: such a feature may
  fall between the grid points and vanish, or show as one spike. A warning, because the
  square's side depends on `presets.height_grid_points_per_side`, so the same hill fits one
  grid and not another.
- FF4 (#267): a cliff takes an optional `drops_toward_degrees`, a `Bearing` that names its low
  side as an absolute direction: the side of the line that direction points to drops.
  Without it the ground drops toward `bearing_degrees`: a cliff at a distance of 0 or more
  keeps V1's behaviour, and a cliff at a negative distance without the field now has the
  centre on its low side. JJ1 (Jeffrey): that default holds for every distance, so it never
  flips with the sign of the distance. A direction at right angles to `bearing_degrees` runs along the line and is an
  error. A cliff can now stand anywhere and face either way, as in a canyon whose walls
  face the town. This amends ADR-075 V1. A later polyline cliff keeps the low side on the
  right when walked from its first point to its last, as OpenStreetMap draws cliffs.
- GG2 (#267): a cliff takes an optional `identifier`, checked with the file's other
  identifiers. Without one, its identifier is made from its bearing, its distance as written
  and its low side; two such cliffs with the same three are an error (`RepeatedCliff`).
- II2 (#267): a cliff line in the output states its low side twice: by the order of its
  points (low side on the right) and as `low_side_degrees`, so the snapshot shows the rule
  without working it out. A property test checks that the two agree. Jeffrey: the golden
  snapshot is a crowded scenario with as many edge cases as possible, so a change on the
  edges shows.
- The coast (#268), Jeffrey's answers:
  - KK1: a coast's distance places the town's shore for every shape. A strait's sea runs
    from that shore outward for its width, with other land beyond (Constantinople:
    `distance_fraction: 0.2, width_fraction: 0.3`).
  - The beach rule: a cliff without a distance that faces within 45 degrees of the coast
    stands on the shore nearest the centre; its line crosses the shore on the coast's
    bearing. UU1: for a bay that shore is the straight line across its headlands, so the
    cliff also crosses the bay's mouth under water (PP1), and the back of the bay is a pocket
    beach (Étretat, Cala Macarella). VV1: only the tallest such cliff, the first in the file
    on a tie, stands on the shore; any other facing cliff keeps the usual default (the Seven
    Sisters are one cliff line, not several on one shore).
  - LL1 and MM4: an estuary is an exponential trumpet along its river, a convergent estuary
    (Savenije); it is split off as #280 (RR1).
  - NN5: heights work the same under the sea. Sea level is 0 m; seaward of the shore the
    ground falls 5 m per 100 m, at most 30 m (`SEA_FLOOR_FALL`, `SEA_FLOOR_DEEPEST_METRES`);
    a point of the sea that would still lie at or above sea level is lowered to 1 m below it
    (`SEA_FLOOR_SHALLOWEST_METRES`). Jeffrey's aim is Amsterdam without exceptions: the
    deepen issue's water fill with dikes replaces the shape-drawn sea and the 1 m rule.
  - OO1: along a cliff that stands on the shore the land keeps its height; inside a bay's
    curve, away from that cliff, the land runs down to sea level (Lulworth Cove).
  - PP1: a cliff in the sea is an underwater cliff; the 1 m rule keeps its top under water
    until the water fill.
  - QQ4, Jeffrey's idea: `site.terrain.base_height_metres`, signed, is how high the centre
    stands above sea level before any feature; without it, the height of the tallest cliff
    standing on the shore, or else 0. Dover is a base of 80 m with an 80 m cliff on the shore;
    Amsterdam is a base of -2 m, still land.
- X1: the renderer traces contour lines on the model's own grid; contours stop within one
  square of a cliff line, which is drawn as its stroke. #269 measures this against 1,024
  render samples on Truro. Measured on 2026-11-24 (`--example contour_timing`, release, this
  machine): the model grid of 4,096 points per side gives 532 joined lines in 0.22 s; 1,024 ×
  1,024 samples of `height_at` give 19,097 unjoined segments in 0.03 s. The two are not like
  for like: the grid has 16 times as many squares, and the sampled path skips the joining,
  the simplifying and the cut at cliffs; the samples come from the same grid, blended. The
  two PNGs (`output/truro-model-grid.png`, `output/truro-samples.png`) look the same at 2,048
  pixels. X1 stays: it costs 0.22 s per map at the default grid, and its lines are joined.
- The terrain drawing (#269), Jeffrey's answers:
  - CCC1: `Terrain::contours(ground, interval)` traces the contour lines on request, in one
    sweep over the grid for every level, and nothing stores them in the model.
  - DDD1: `Terrain::sea_areas(ground)` closes each open shoreline piece by walking the site's
    edge with the sea on its right; a closed piece that runs clockwise holds sea.
  - HHH1: a margin computed around the site is its own issue (#285).
  - EEE1: the A/B timing is an example program, kept compiling by CI's clippy.
  - GGG1: a cliff line is drawn with short ticks on its low side, every
    `cliff_tick_spacing` (20 m), `cliff_tick_length` (10 m) long; hachures wait for the
    drawing styles (#286).
Decision (Claude, in the approved plan): the height at the site's centre is 0 before any
feature; `height_at` gives `None` for a point off the site or a ground the site does not
have; the pass 1 stand-ins are a shore distance of 100 m, a plateau ramp of 50 m and the
coast fractions (shoreline 0.6 of the half-side, bay depth 0.5 at a depth-to-width ratio of
0.7, strait width 0.3, estuary mouth 0.4), each a named constant that a specification
overrides per object (ADR-075).
Decision (Claude, #267): a cliff and a plateau without a distance lie at 0.5 of the half-side
(`LINE_DISTANCE_FRACTION`, U4); a cliff lowers every grid point beyond its line, so the drop
spans one square; a plateau's 50 m ramp (`PLATEAU_RAMP_METRES`) is centred on its line; each
ground lists its `cliff_lines` in identifier order, each from edge to edge with the low side
on the right. Jeffrey (#267): the ten-file limit of ADR-073 is a target; a change splits
only into slices that each work on their own, so #267 is one pull request of 11 files.
Decision (Claude, #268): the coast lives in `terrain/coast.rs`. Each coast shape has a level,
the distance into the land in metres (a smooth stand-in around a bay's curve), negative at
sea; the sea is where it is negative, `is_sea(ground, point)` blends it like a height, and the
shoreline is traced on it square by square (marching squares) into pieces with the land on
the left, as OpenStreetMap draws coastlines, without points that lie within a centimetre of a
straight line. The shore ramp and the sea floor measure their distance by the same level, so
the ground reaches sea level exactly on the traced shoreline. The ramp is linear. A piece's
identifier is made from its first point, so it changes with the grid's size. Between grid
points `is_sea` follows the blended level and `height_at` the blended heights, so near a
steep shore the two can disagree within one grid square until the water fill; Jeffrey
accepted that for pass 1 (WW1). The test audit (#293) measured it: next to a cliff on the
shore, a point within that square can count as sea while its height is up to half the cliff's
height above sea level, for example 14.75 m beside a 30 m cliff; the square is about 1.2 m
wide at the default grid. VVV1 (Jeffrey, 2026-11-25): accepted until the water fill (rejected
VVV2 forcing -1 m wherever `is_sea` holds, VVV3 moving a shore cliff half a square seaward). A square with sea on two opposite corners is decided by the
mean of its corners. A base height lies within 100 km of sea level.
The estuary (#280), Jeffrey's answers:
- AAA1: an estuary is a quality of a river's mouth, not of the coast. A river takes an
  optional `mouth`; without it the river meets the sea at its own width, a plain mouth. The
  coast's `estuary` shape is gone (reopens ADR-056), and every river with an estuary mouth
  gets its own, so one coast holds several (Plymouth: Tamar and Plym).
- BBB1: `mouth: { shape: estuary }` is a shape word that sets the profile of the widening and
  its default sizes; `width_fraction` or `width_metres` and `reach_fraction` or
  `reach_metres` override them. Ria, fjord, delta and barrier mouths are on the deepen list.
- XX1: validation reports a mouth whose river does not reach the sea (`MouthWithoutSea`):
  there is no coast, the river's `to` lies more than 45 degrees from the coast's bearing, or
  its straight course does not cross the town's shore from land to sea.
- YY1: validation reports a mouth narrower than its river (`MouthNarrowerThanRiver`).
Decision (Claude, #280): an estuary runs from where its river's straight course crosses the
shore toward the river's `from`. Its half-width is mouth × (river ÷ mouth)^(inland ÷ reach)
over the reach and ends there, so the river beyond is river, not sea. The mouth is 0.4 of the
half-side and the reach 0.5 when the file gives neither (`ESTUARY_MOUTH_FRACTION`,
`ESTUARY_REACH_FRACTION`). The shore's default share of 0.6 lives in the specification crate
(`SHORE_DISTANCE_FRACTION`), `reaches_the_sea` is shared by validation and S0, and
`CompassRegion::edge_middle` gives an edge stretch's middle to both. The `direction` facade
gains `power` over `libm::pow`, amending ADR-074's list of functions.
Decision (Claude, #269): a contour line keeps the higher ground on its left; it is cut where
it comes within one grid square of a cliff line before its straight runs are simplified, so
a cut never removes a long run. The `terrain` group draws land, sea areas, contour lines,
cliff lines with their ticks, and the shoreline, in that order. III1 (Jeffrey): a contour line
whose middle point lies in the sea is a depth line, drawn in `depth_contour_colour`, a
fainter blue, as charts draw depth contours (rejected III2 no lines in the sea, III3 brown
lines in the sea, III4 brown depth lines every 10 m). Every colour and width is a `Style` setting with a default.
Rejected by Jeffrey: K2 hiding the grid without an identifier; K3 the raw grid in
`SiteOutput`; L2 triangles (a triangulated irregular network); L3 irregular points with
Voronoi cells; L4 formulas only, no stored grid; M2 the surface keeping `("site", cell)`;
M3 deciding the key in pass 2; N2 `f64` metres rounded after every step; N3 whole
decimetres; O2 a fixed 1 m square; O3 a fixed 5 m square; Q5 a cliff's distance from the
shore as a new field now; Q2 the ground always running down to 0 m at the shore; Q1 the
heights left untouched by the coast; Q3 sea where the height is below 0 m (makes land below
sea level impossible); S1 the dome without the family; S2 a profile word per hill now; S3 a
cone; S4 a Gaussian; W2 Priority-Flood in pass 1; W3 no drainage in version 1 at all; BB1 at most 1,000 metres
per kilometre (45 degrees, Claude's recommendation); BB4 at most 1,732 (60 degrees); BB2 a
limit only where the heights overflow; BB3 no limit, heights saturated silently; CC1 at
most 10,000 metres with 64 per list (Claude's recommendation); CC3 at most 10,000 metres with
no cap on the lists; DD2 an error for a radius below one square (a grid change could
break a valid file); DD3 no check; FF1 `drops: inward | outward`, relative to the centre;
FF2 the bearing as the direction of the drop, with a negative distance for a wall that faces
the town; FF3 V1 unchanged; GG1 an identifier only from the cliff's values; GG3 a required
`identifier`; a sub-issue for the cliff fields alone (half work); II1 the point order alone; JJ2 a default low side away from the centre,
flipping with the sign of the distance; KK2 a strait's distance as the middle of the water,
KK3 two distances, one per shore, KK4 a strait through the centre by default; LL2 an estuary
straight along the bearing; MM1 a straight-sided estuary with the depth field, MM2 twice the
mouth width, MM3 a fixed taper; NN4 features ignored under the sea, NN2 a flat sea at 0 m, NN1
the summed heights rising above the water, NN3 no height at sea, NN6 the water fill and dikes
now; OO2 the whole shore at the cliff's height; PP2 a warning for a cliff in the sea, PP3 an
error; QQ1 a shore cliff lifting its land side, QQ2 a sea level per coast at the cliff's
foot, QQ3 a raised rim, QQ5 a base of always 0 m, QQ6 a base of 5 m; UU2 the cliff at the back of a bay, a cliff-backed beach (Navagio), UU3 no beach rule in a bay; VV2 every facing cliff on the shore, VV3 an error for two; WW2 `height_at` forced to -1 m wherever `is_sea` holds; XX2 a warning for an estuary whose river misses the shore, XX3 drawing it as an open coast without a word; YY2 a mouth narrower than the river widening inland, YY3 the mouth widened to the river without a word; ZZ a rule for which river an estuary follows (made moot by AAA1); AAA2 the estuary on the coast with a `river` field, AAA3 its own `estuaries` list; BBB2 a mouth of numbers without a shape word, BBB3 a free width profile; CCC2 the grid exposed to the renderer, CCC3 contours stored in the model, CCC4 a separate module with crate access; DDD2 the renderer closing the pieces, DDD3 filled bands (isobands), DDD4 a bitmap sea; HHH2 the margin on the deepen list, HHH3 the margin in #269; EEE2 a `criterion` benchmark, EEE3 a `generate` option, EEE4 an ignored test; GGG2 triangles, GGG3 a plain stroke, GGG4 hachures now; RR2 one pull request of
14 files with the estuary;
X2
1,024 render samples; X3 the export's pixel size.
Consequences: `citymap-core::terrain` holds the ground and its grid; ARCHITECTURE.md §0
defines ground and height grid, §3 names `SiteOutput.terrain`, §4 gives S0's new key. Test
specifications use small grids (#274). #167 closes with this entry. #265 builds the
ground, the grid, `height_at` and the slope; #266 builds S5 and T1 (a hill or a hollow changes
only the grid points within its radius); #267 builds the cliffs, the plateau and the cliff
lines; #268 builds the coast (open, bay, strait), the base height, the shore ramp, the sea
floor and the shorelines; #280 the estuary; X1 by #269.

## ADR-078 Golden snapshots come with pictures (2026-11-24)

Context: #287. Jeffrey could not judge the SVG golden snapshot of #269 by reading its
polylines in `cargo insta review`.
Decision (Jeffrey, 2026-11-24): every golden test also writes its map as a PNG to
`output/golden/` on every run (JJJ1: the SVG golden test and both S0 golden tests). The SVG
golden test also draws the committed snapshot as `<name>-before.png`, so a change is seen
before and after (KKK2). `output/` is ignored by git, so no picture is committed.
`citymap-render` gains `png_from_svg` for that. Numbered ADR-078 because ADR-077 is taken by
#282.
Rejected by Jeffrey: JJJ2 only the SVG golden test; KKK1 the after picture only; KKK3 only
with an environment variable; KKK4 only when the snapshot changed.
Consequences: `cargo test` renders three PNGs, about 1 to 2 s; ARCHITECTURE.md §8 names the
folder.

## ADR-077 Unknown design choices are grounded in real and fantasy references (2026-11-24)

Context: #268, open point 1, where a cliff stands in a bay. Claude offered Lulworth Cove as the
example of cliffs on the headlands only; the photos Jeffrey asked for showed cliffs at the back
of the cove as well, so the example did not show its option.
Decision (Jeffrey, 2026-11-24): when a design question has no sure answer, such as a shape, a
proportion or how a feature looks, Claude first looks for the established name of the case in
geography, architecture, fantasy or science fiction, and the criteria that define it (a cliff
over a small bay with a beach at its back is a pocket beach), and proposes rules from those
criteria. The name is a starting point, not a mold: a specification may describe more than the
named cases. Claude names two or three real places or fantasy media per option, links
pictures of them (Wikipedia, Wikimedia Commons or free stock photos), and checks that each
example shows its option before Jeffrey decides. A fact from such an example that a
decision relies on goes into `data/research/` or a research report (ADR-025). The rule lives
in CLAUDE.md "Working agreement"; the pick-up-issue skill's step 4 points to it.
Rejected (Claude, the practices this rule replaces): options argued from reasoning alone; examples
named without pictures.
Consequences: grill questions about terrain and city form carry picture links per option.

## ADR-079 Proptest's failure cases are kept (2026-11-25)

Context: #292. CI found a property test failure on Linux that no local run had drawn; the
regression file of `citymap-core` had been committed by accident in #288, while in #267 one
was dropped as untracked.
Decision (Jeffrey, 2026-11-25, RRR3): proptest's regression files are committed, so every
failing case found replays first on every machine and in CI. A case that revealed a bug in
the code also gets a named unit test with its input and expected result; a case that
revealed a bug in the test itself needs only the test's fix. CODING_STANDARDS.md holds the
rule.
Rejected by Jeffrey: RRR1 the files without named tests; RRR2 never committing them, named
tests only.
Consequences: #292 keeps the CI case in `crates/citymap-core/proptest-regressions/terrain.txt`;
it was a bug in the test, so no named test is added.

## ADR-080 Jeffrey's wants of 2026-11-27 and the least-friction goal (2026-11-27)

Context: Jeffrey restated what he wants from the tool. Overarching goal: as little friction as
possible between his ideas and a functional map of a city, and later more than a city, for any
campaign or genre. His wants, with where each stands:
- W1 any level of detail, the rest filled in sensibly: G1, milestones 3 to 6.
- W2 sketch-like input (a castle in the north, a road from it, the market, the temple, a river
  drawn as a course): a river course #305; a sketch as input #306 (future idea).
- W3 a dungeon under a named building: several grounds (F2b, #196), Bearna in milestone 9.
- W4 regenerate while keeping parts he likes, such as the walls: pins; a wall shape #41.
- W5 world rules plus genre defaults (fantasy, science fiction, noir) for everything unstated:
  rule packs (milestone 8) and templates (#30).
- W6 a short brief is enough ("a small town troubled by goblins, with a wall"): below.
- W7 small places (a wizard's tower with a village of 500): #309.
- W8 part of a mega-city (its slums): #308.
- W9 street names, corners and where the gangs are: below.
- W10 outlandish cities (a spaceship, a flying whale, floating castles with teleporters): below.
- W11 regions and nations: below.

Decision (Jeffrey, one question each, 2026-11-27):
- G0 in REQUIREMENTS.md §3: least friction from idea to map.
- W9 option 3: the generator writes numbered placeholders; a naming command (#307) proposes
  names from an AI or from name lists; Jeffrey accepts or edits each; accepted names are written
  back into the specification like pins. This amends ADR-009: the generator still names nothing,
  and nothing gets a name without his yes. Rejected by Jeffrey: option 1, ADR-009 unchanged with
  names only from outside the tool; option 2, name lists in the rule pack drawn by the generator.
- W10 option 1: outlandish cities are reserved in F2b and built after milestone 10 as
  milestone 12 (#311); every milestone design checks that it blocks none of them, starting with
  S1 (#303), which assumes no single connected land. Rejected by Jeffrey: option 2, building it
  in milestone 2, pass 2; option 3, its own milestone between pass 1 and pass 2.
- W11 option 2: regions and nations become milestone 11, a region generator behind the same
  pipeline reusing S0's terrain and water, after research #310. Rejected by Jeffrey: option 1, a
  non-goal with the door open; option 3, leaving regions to Azgaar for good.
- W6 options 1 and 3: Claude writes a specification from a brief in conversation, and rule-pack
  templates (#30) come with milestone 8. Reason (Jeffrey): when the specification lacks an option
  or Claude misreads the brief, there must be an easy way to talk about it. So every
  specification written from a brief comes with an interpretation report (read as, assumed,
  can't express; #304), given in the conversation and kept next to the specification, and the
  generator explains each placement and each rule's result, built into milestones 3 and 4.
  Rejected by Jeffrey: option 2, a `brief` command that calls the Claude API.
Rejected by Jeffrey: the options named under each want above.
Milestone numbers 11 for regions and 12 for outlandish cities are Claude's order; Jeffrey may
swap them.
Consequences: REQUIREMENTS.md §3 gains G0, §4 changes the naming and regional non-goals, F2b
gains outlandish cities; ARCHITECTURE.md §9 gains milestones 11 and 12 and the blocks-nothing
check.

## ADR-081 S1 in pass 1: wards, districts, walls and gates (2026-11-27)

Context: milestone 3, pass 1 (#303), picked up with a full grill; slices #315 (wards), #316
(town and districts) and #317 (walls and gates) in one stack. Jeffrey answered one question at
a time; each answer below names the options he rejected.
Decision (Jeffrey):
- A1 `presets.cell_size_metres`, default 100 m (about one ward of one hectare), allowed 10 to
  1,000 m (Claude's range, accepted with the plan); the grid never moves when another field
  changes, and run time can be tried by changing it. Rejected: A2 derived from the
  population (every cell moves when it changes), A3 derived from the site's size.
- B1 ward shapes by `geo`'s Voronoi behind the facade, which turns on `geo`'s `spade` feature
  (an ADR-020 change, approved with the plan). Rejected: B2 our own per-cell Voronoi.
- R (during the build): the locality test showed that `geo`'s Voronoi over the whole site
  moves wards far from a new pin by up to 1 cm (rounding noise of one global computation),
  and that a ward's border depends on sites two cells away. Jeffrey kept B1 (R3): the test
  allows 1 cm outside the changed patch, and REQUIREMENTS.md G4 says so; reason: it sits behind
  the facade and can be swapped; a swap moves every ward once. Rejected: R1 our own per-ward
  Voronoi from the sites of the two rings around it (exact locality, identical on every
  platform), R2 `geo` per ward from those sites. And R2-1: the changed patch of S1 is the cell
  and two rings around it (5 by 5 cells). Rejected: R2-2 keeping one ring by halving the
  default cell to 50 m.
- C4 (Jeffrey's own option) a ward is cut along the shoreline and both parts are kept, a land
  ward and a sea ward. Rejected: C1 whole wards marked by their site, C2 the sea part removed,
  C3 sea wards dropped. Districts take land wards only in pass 1; amphibious districts are
  #314.
- D2 wards are cut along both banks of a river, with river wards between; the river is its
  course widened to its width. Rejected: D1 rivers ignored, D3 a cut along the centre line.
- E1 town area in hectares = 0.1194 x population^0.714 (density research), a pass 1
  placeholder. Rejected: E2 a fixed area per person, E3 from the districts' weights.
- F1 the town is the land wards whose sites lie nearest the core. Rejected for pass 1: F2
  growth outward by cost (deepen list), F3 districts claiming wards directly.
- G2 each district seeds at its best free ward and districts grow in turns into neighbouring
  wards. Rejected: G1 one district at a time, G3 all ward and district pairs at once.
- H3 every wall is the outline of its wards, shared stretches drawn once; `separate_ring`
  warns until pass 2. Rejected: H1 every wall with its gap, H2 only the outermost wall.
- I1 wall areas first, as successive rings around the core (research #207: 8 of 21 towns grew
  in successive rings; Paris, Cologne, Moscow), then districts grow inside their wall's area;
  walls larger than the town and towns mostly outside their wall go on the deepen list.
  Rejected: I2 districts first and walls from the result, I3 wall-mates growing as a block.
- J1 an unlisted gate is `<road>.<wall>`, `.<n>` along the road. Rejected: J2 by compass
  word, J3 a hash only.
- K1 road gates only in pass 1; posterns, water gates and the citadel warn. Rejected: K2 also
  posterns and water gates, K3 everything.
- L3 the explanation of each district (seed, share, each rule's result) is model data now,
  and an `explain` command comes in milestone 4. Rejected: L1 data only, L2 the command now.
- M2 a pinned object's centre replaces its cell's site; several pins in one cell give one
  ward each. Rejected: M1 the pin added next to the site, M3 the site pushed away.
- N3 `Style.district_shading`, default on. Rejected: N1 always shaded, N2 never shaded.
- O1 districts are ordered by their rules that point at other districts; a rule at an unpinned
  landmark, open space or crossing is skipped with a warning; #50 moves to milestone 4.
  Rejected: O2 the full #50 order now, O3 file order.
- P1 the cell's random stream is keyed `("macro", ground, cell)`, like ADR-076 M1. Rejected:
  P2 `("macro", cell)`.
- Q1 three slices in one stack. Rejected: Q2 two slices, Q3 one PR.
Rejected by Jeffrey: the options named under each answer above.
Build details (Claude): a cell's own site lands in the middle 70 % of the cell
(`layout::SITE_SPREAD`), so the sites of two full neighbouring cells stay 30 % of a cell apart
(ADR-020's minimum spacing; less next to a short last cell, and a pin may lie anywhere); the
grid is counted in whole centimetres, so an exact multiple never gains a phantom cell; a ward
or cut piece under 1 m² is dropped as a sliver (`SMALLEST_PIECE_SQUARE_METRES`); a pin whose
centre equals an earlier pin's shares its ward, and S2 reports the overlap (F7); sites on one
line get strips of the square by our own arithmetic, because `geo` gives no cells for
collinear sites.
Stage 6 of #315 (Jeffrey): ward borders are drawn in neutral grey (`#9a9a9a`) so they differ
from the brown contours. Rejected by Jeffrey: dashed ward lines; fainter contours. An
interactive viewer that turns layers on and off is future idea #318. A land ward smaller
than a quarter of a cell (`layout::SMALL_WARD_SHARE`; 19 in Truro) is a sliver of the shore
or a bank and joins the land ward it shares the longest border with; a ward holding its own
pin stays. Rejected by Jeffrey: leaving slivers; dropping them (land without a ward). The
join grows both shapes by 1 cm and shrinks them back, because cuts made ward by ward round
differently, so the locality tolerance is 2 cm. Land wards are also cut along every cliff
line, so no ward, district or wall straddles a cliff, and a sliver never joins across one
(Jeffrey at stage 6; rejected by Jeffrey: leaving cliffs to the deepen list). A sliver a cliff
cuts off joins its neighbour on the same side, which makes wards along a cliff bigger and less
regular; Jeffrey kept that for pass 1 (rejected: a lower threshold; moving points off the cliff
now). Moving points off cliffs, and wards that follow roads and terrain, go on milestone 3's
deepen list.
Slice b, #316 (Claude, building E1, F1, G2, I1, L3, N3, O1): the town is the land wards nearest
the core until their area reaches 0.1194 x population^0.714 ha (`TOWN_AREA_FACTOR_HECTARES`,
`TOWN_AREA_EXPONENT`); walls take successive rings of that list by the weight of their own
districts, walls side by side in file order, a district listed under nested walls belonging to
the innermost, and the outermost wall's ring taking the rest when every district is walled; in
each ring the districts seed at their best free ward in dependency order, then the district
with the smallest filled share takes its best free neighbouring ward (a land ward across one
river ward counts as neighbouring, as a town grows over its bridges), or its best free ward
elsewhere in the ring (boxed in, a warning); a ward a hard rule rejects is never taken, not
even as a seed, so a ring can keep wards without a district and a district can get none. Rules are
judged met or unmet on a ward (#49 decides grading): compass regions from the core, with the
slice compared by cosine; `near` and `far_from` from the ward's site to a district's ward
sites, a road's or river's course, a pinned centre or the core; `on_water` when the ward
borders a sea or river ward; high and low ground as the top and bottom quarter of the
land's height range (the land wards' sites, so the sea floor does not count;
`rules::HIGH_OR_LOW_GROUND_SHARE`). `inside_walls`, `in_district` and `min_spacing` are judged
from milestone 4, and a rule pointing at an unpinned object, or at a district in a ring
farther out, is skipped with a warning. Each district's explanation gives every rule's result
on its seed ward at the moment the seed was taken, and the share of its final wards that meet
it. Rules are a `match` over the closed `Rule` enum (`rules::judge`); the evaluator trait and
registry of ARCHITECTURE.md §6 arrive with rule packs in milestone 8. The command line prints unmet soft rules, skipped rules and boxed-in districts
as warnings, and an unmet hard rule or a district without a ward as an error with exit code 3,
after writing the map. District locality (Jeffrey, during the build): a pin in Truro's town
moved 6 wards' districts farther than 250 m from it, because rings and growth are town-wide;
G4 covers ward shapes, and districts become keepable by writing them back (#320). Rejected by
Jeffrey: writing districts back now; assigning wards to the nearest weighted seed (a power
diagram).
District colours (Jeffrey, stage 6: every district a unique colour): district `i` of `n` gets
hue i x 360 / n at `Style.district_saturation_percent` and `district_lightness_percent`.
Rejected by Claude: a fixed palette, which repeats past its length and had near-equal tans and
greens.
Whole districts (Jeffrey, stage 6, option 1): after growth, every piece of a district cut off
from its seed's piece goes to the district of the same ring it shares the longest border with,
ties to the earlier district in the file, when that district's hard rules allow every ward of
the piece; a river crossing counts as connected, and a piece no district may take stays.
Districts drift from their share, shown as area against share. Rejected by Jeffrey: stopping
growth when boxed in (Watabou's districts vary in size this way), falling back to the nearest
free ward, and leaving it for the deepen list. Redistricting's recombination (GerryChain's
ReCom), which keeps districts whole and balances sizes, is the reference for exact shares.
Slice c, #317 (Claude, building H3, J1, K1): each wall is the outer ring of the land wards of
its own ring and the rings of the walls it encloses, holes counted as inside; the land grows by
half the widest river plus 1 cm, joins and shrinks back (a morphological closing), so the wall
crosses a river that runs through its area. `along_water: open` leaves out every stretch within
2 cm of a sea or river ward, the river crossings included. A gate stands at every crossing of a
road course and a wall line; a listed road gate takes the crossing nearest its `end`, or the
only one; it fails with exit code 3 when the road never crosses the wall, or crosses it more
than once without `end` (ADR-064). Unlisted gates are `<road>.<wall>`, with `.<n>` from 1 along
the road when there are several. `separate_ring`, posterns, water gates and the citadel print a
warning. The renderer draws razed walls, then palisades, then stone walls, so the stronger kind
covers a shared stretch, and a gate as a ring filled with the land colour.
Rivers through walls (Jeffrey, slice c): option 1, a wall crosses a river that runs through its
area, as at York (Lendal and Barker towers with a chain), Florence (the Arno) and Philip II's
Paris (the Seine). Rejected by Jeffrey: 2 a wall along each bank (Frankfurt's Main front, later
a choice per wall), 3 crossing or bank walls by river width. Rejected by Claude while building:
adding the whole river wards between two banks, because a river ward runs to the next cell
border and drew the wall up the river to the map edge.
Walls across water (Jeffrey, slice c stage 6): option 1, straight across; every run of the
closed outline farther than 2 cm from the wall's own wards becomes one straight segment, so a
river crossing and a river mouth on the shore are crossed in a straight line, as the chain
between York's Lendal and Barker towers. Rejected by Jeffrey: 2 leave the rounded cap the
closing leaves at a river mouth; 3 a wider closing, which fills every other notch too. Open for
later in a deepen issue: how a wall meets water in more detail (towers, chains, water gates).
River mouths (Jeffrey, slice c stage 6): option 1, corner to corner. Points on a river band's
edge and away from other water are dropped while the straight segment between their neighbours
stays over land and water and cuts no more than `GRAZE_METRES` (0.5 m, the rounding of the
closing) into the wall's wards, so the wall crosses a river mouth from the shore corner of one
bank to the shore corner of the other. Rejected by Jeffrey: 2 an opening at the mouth; 3 moving
the peak the first straight segment left to #322.
Gates on a shared stretch (Jeffrey, slice c): option 1, one gate. Where a road crosses a stretch
that a wall shares with a wall it encloses, the enclosing wall owns the gate and the inner wall
has none there, as ADR-063 treats a shared stretch as one wall. Rejected by Jeffrey: 2 a gate
per wall, two names for one opening.
Gates in razed walls (Jeffrey, slice c): option 1, a razed wall has no gates; the road runs
through the ruin. Rejected by Jeffrey: 2 gates in razed walls, marking where the old gates
stood, because they look the same as working gates. A listed gate on a razed wall is a
failure, exit code 3, like the other listed-gate failures of ADR-064. Rejected by Jeffrey: a
warning that leaves the gate out.
Roads along a jagged wall (Jeffrey, slice c): option 1, left to the milestone 3 deepen item
"wards follow roads and terrain"; until then a road that runs along the cell-shaped edge of a
wall's area crosses it several times and gets a gate at each crossing. Rejected by Jeffrey:
2 merging gates closer than a set distance along the road, which hides the zigzag and changes
the gate count; 3 smoothing the wall line, which puts wards outside their own wall.
A lone district outside the walls (Jeffrey, slice c): it takes the leftover ring of town wards
around the wall and can fall apart into pieces, because `merge_strays` has no other district
in that ring to give them to. Left to the deepen issue, where a district outside the walls
grows from its seed. Rejected by Jeffrey for now: keeping only the seed's piece, which leaves
the town short of wards; growing from the seed in slice c, which brings deepen work forward.
Consequences: REQUIREMENTS.md G4 and ARCHITECTURE.md §5 name two rings and 1 cm for S1;
ARCHITECTURE.md §4 keys S1 by `("macro", ground, cell)`.

## Open decisions

- Font metrics crate (`ttf-parser` versus `fontdue`) and the bundled fonts: settled at
  milestone 7, pass 1 (ADR-052); Jeffrey decides.
- Parcel subdivision method (straight skeleton versus recursive split): settled at
  milestone 6, pass 2, by trying both on Truro; Jeffrey decides at tier T5.
- Label placement algorithm (greedy eight-position with R-tree, with or without simulated
  annealing): settled at milestone 7, pass 2; Jeffrey decides at tier T6.
- Whether `sweep` metrics are compared against real town plans by hand or with a scripted
  corpus: Jeffrey decides at milestone 5, pass 2.
- Cost function for least-cost roads (#159): settled at milestone 5, pass 2; Jeffrey decides.
