# Requirements — CityMapMaker

Last reviewed: 2026-10-19; goals updated 2026-11-27 (ADR-080). Written from a discussion with Jeffrey and a read of the *Peace and War*
vault. Items marked **GM?** need an answer from Jeffrey before they can be built.

## 1. Purpose

Generate good-looking, annotated **overview maps of fantasy cities** from a written specification,
so the GM gets usable handouts for cities he has described in prose but cannot draw. The map must be
logical for the city's environment (coast, cliffs, river, hills), honour the named landmarks and
districts the GM has already written, and be regenerable later with additions without losing what
was already approved.

## 2. Primary user and use

- One user: Jeffrey, GM of *Peace and War*, backend engineer, reviewing code while learning Rust.
- Use: write or dictate a specification, run the CLI, open the PNG, iterate on the specification,
  pin what is good, add landmarks as the campaign grows. An AI assistant may write or edit
  specifications; it does not drive a GUI.
- Output consumers, in priority order: the GM's screen and Foundry VTT (sessions run online
  as of 2026-10-19), then printed A4 handouts, with A3 as a nice-to-have.

## 3. Goals

- G0 **Least friction from idea to map.** Between Jeffrey's ideas and a functional map of a
  city, and later more than a city, there is as little friction as possible (Jeffrey,
  2026-11-27, ADR-080). A city is described with as much or as little detail as he likes; the
  generator fills in the rest so it makes sense. When a want cannot be expressed, that is said
  plainly and becomes an issue. The tool serves any campaign and genre, not only *Peace and
  War*. His wants of that day, W1 to W11, are listed in ADR-080 with their issues.
- G1 **Specification in, map out.** A declarative specification file is the only input. No GUI
  required.
- G2 **Environment-aware layout.** Coast, harbour, cliffs, hills, rivers and walls shape the
  street network and district placement. "Plausible" is decided by Jeffrey at review
  tiers T1 to T4 (§9); the hard rules are: no street crosses water without a bridge or ford,
  no building stands in water or on a cliff face, every district constraint is satisfied.
- G3 **Named landmarks and districts honoured.** Every named item in the specification appears,
  placed according to its constraints, and is numbered in a legend.
- G4 **Deterministic and stable.** Same specification and seed give the identical map. Pinned
  landmarks never move when the seed changes or when new landmarks are added. Detail inside the
  edited cell and its one-ring of neighbour cells is allowed to change; everything outside that ring
  must be byte-identical (ARCHITECTURE.md §5). For the wards of S1 the ring is two cells wide and a
  ward outside it may move by at most 2 cm, because Voronoi borders reach two cells, `geo`
  computes them in one pass, and joining a sliver closes a 1 cm gap (Jeffrey, ADR-081, R). Which
  district a ward belongs to is decided town-wide, so a new pin may move district borders anywhere
  in the town until districts can be written back (#320; Jeffrey, ADR-081).
- G5 **Setting rules are pluggable as data.** Rule packs are YAML loaded by name; the evaluators
  they reference are compiled into the one binary (F4). World-specific rules (compass-locked
  seasonal districts, stable boulevards versus uncertain alleys) are rule packs loaded with the
  specification, not core code.
- G6 **Hand-drawn look.** Ink-and-parchment line art with a legible legend, exported as SVG and
  print-resolution PNG.
- G7 **Extensible to dungeons and a UI** without rewriting core: same command path for specification
  edits whether they come from a file, a CLI flag, an AI, or a future tool.
- G8 **Diverse output.** The generator must not collapse into one kind of city. Measured, not
  assumed (see §7).

## 4. Non-goals (for now)

- Battlemaps at 5-foot grid scale. Not a goal now; a possible future generator behind the
  same pipeline, like dungeon maps. Nothing in the core may assume overview scale is the only
  scale.
- A website or multi-user product. This is a personal tool.
- Painted, textured, Inkarnate-like rendering. Line art only.
- Simulation of history, economy or population growth. Layout is a design problem, not a sim.
- City evolution over time ("they built a new quarter in the last ten years", "after the
  riots"). Version 1 describes a city as it is now; a specification says what exists, not how it got
  there. Evolution, events and history layers are version 2 or later, and the specification format
  must not make them impossible (see F2b).
- Inventing lore. The generator never names a landmark, district or street on its own. Names
  come from Jeffrey: a naming command proposes names for the generator's numbered placeholders,
  and only the names he accepts are written into the specification (#307, ADR-080).
- World or regional maps, until milestone 11. City scale only: between 500 m and 5 km across.
  Outside that range the generator is not required to work. A regional map is a different
  problem (climate, rivers, borders); milestone 11 builds a region generator behind the same
  pipeline after research #310 (Jeffrey, 2026-11-27, ADR-080). The overlap is the city's
  **site**. The specification's site section must therefore be importable: hand-authored
  now, derived later from an Azgaar export, a height-map image or a future generator of our
  own. Core only sees a site and never knows its origin (see ARCHITECTURE.md §4, S0).

## 5. Functional requirements

### 5.1 Specification
- F1 Specification is a YAML or JSON file validated against a published schema; errors name the
  field. Field-naming errors come from `serde_path_to_error`; every specification struct uses
  `deny_unknown_fields`; enums with fields are internally tagged, enums without fields are plain
  strings, except a bearing, which is a number or a word (ADR-056); each error message has a unit test. The first key of every specification is `schema: 1`.
  A missing or unknown schema version is rejected with exit code 2. No migration tooling exists
  until a version 2 schema exists. `--write-back` never changes the schema version. Specification
  and pack files are untrusted input: YAML anchors, aliases and custom tags are rejected; at most
  1000 landmarks and 100 districts per specification; a pack is data and cannot run code.
- F2 Specification, version 1, contains:
  - identity: name, seed (`u64`), free-text notes (ignored by the generator, context for
    whoever writes the specification);
  - settlement block: population (ADR-021: no game-system level, no size class);
  - site: terrain (coast with direction, cliffs, hills, slope, plateau), water (river with
    course and width, lake, harbour, tidal flag, canals), land cover around and inside the
    city (forest, marsh, farmland, orchards, heath, rock, parks, gardens, groves);
  - roads: identifier, `ends` (two endpoints without direction: compass regions, the town core, or a
    pinned landmark or open space), importance, `river_crossing` (bridge or ford, default bridge); site
    features laid out before the town, like rivers;
  - defences: walls (type, `encloses` listing districts and walls, `along_water`), citadel,
    gates (a gate stands wherever a road crosses a wall; posterns and water gates are listed
    explicitly);
  - open space: plazas, market squares, greens, parade grounds, with constraints, optional
    resolved placement and `pinned`;
  - crossings: bridges and fords, since they fix street topology, with constraints, optional
    resolved placement and `pinned`; where a road crosses a river a crossing exists without
    being listed;
  - districts: name, function (closed list), wealth, group, enclosure, jurisdiction,
    `weight` (relative size), constraints, notes;
  - landmarks: identifier, name, function (closed list), optional label, importance (minor or
    major, default minor), optional footprint
    (`class`, `width_metres`, `depth_metres`; defaults from the function and a known label; resolved
    to one width and depth before core), constraints, optional resolved placement,
    `pinned`, notes;
  - presets: style, era, rule packs to load, `reuse_positions`, `reuse_within_metres` (default
    50), `reuse_weight` (default 1), `centre_radius_metres` (default 150). Version 1 has no
    culture field; culture-specific behaviour comes from rule packs (ADR-006).
- F2b Reserved for version 2, schema must leave room: history layers (old wall rings, a razed
  wall's line turned into a ring road, ruined quarters), infrastructure networks (aqueducts,
  canals as generated features), climate and roof style, hazard and lore zones (flood plain,
  uncertain streets); several walkable grounds above the same point (underground holds, tree
  cities, platforms; Jeffrey, 2026-10-28, research #196); outlandish cities: a ground with any
  outline and void around it, several separate grounds, links that are not roads (a spaceship,
  a city on a flying whale, castles on floating rocks joined by teleporters; Jeffrey,
  2026-11-27, milestone 12, #311). Version 1 has one ground and must not make a second one
  impossible. Version 1 already has the wall kind `razed`, the district function
  `cemetery`, and wells and mills as `utility` landmarks.
- F3 Constraints vocabulary, first version: `compass_region`, `not_in_compass_region`, `near`,
  `far_from`, `on_water`, `away_from_water`, `on_high_ground`, `on_low_ground`, `inside_walls`,
  `outside_walls`, `in_district`, `not_in_district`, `min_spacing` (ADR-059). Each hard or soft
  with a weight. A constraint target (`near: market`) is always the specification identifier of
  something with a position (landmark, district, open space, crossing, river, lake, harbour, road,
  wall, gate, citadel, or the keyword `core`), never a generated identifier. Exact placement is done
  only by pinning (F7), not by a constraint. The generator adds one rule of its own, `near_point`,
  for `presets.reuse_positions`; a specification file cannot write it. Distances are measured edge
  to edge: from the candidate's footprint to the closest point of the target. A rule, road end or
  gate points only to something laid out earlier or pinned (the visibility rule,
  `documentation/proposals/specification-version-1.md` §4; superseded by ADR-066: an object is
  placed after what its rules point to, and objects that wait for each other in a ring are an
  error).
- F4 Unknown rule types from a rule pack the specification names are an error, not silently ignored.
- F5 Withdrawn (ADR-021). The specification does not embed game-system fields such as the Pathfinder
  2e settlement block. A translator from a game system to explicit specification fields is a future
  idea (issue #30).

### 5.2 Generation
- F6 Pipeline stages: site (with roads and the town core) → macro layout (walls, districts) →
  placement (crossings, open spaces, landmarks) → streets → blocks and
  parcels → buildings → labels → decorators. Each stage is a pure function with its own RNG
  streams; see ARCHITECTURE.md.
- F7 A landmark, open space or crossing with `pinned: true` and a resolved placement is reproduced
  exactly: position, rotation and size. One without a pin is placed by constraints and its placement
  written back to the specification on request (`--write-back`), so the user can then pin it. An
  unpinned `resolved` is ignored unless `presets.reuse_positions` is on, which adds a soft
  `near_point` rule at that centre with `within_metres` from `presets.reuse_within_metres` (default
  50) and weight from `presets.reuse_weight` (default 1). `--write-back` edits only the `resolved`,
  `pinned` and `seed` keys in place and preserves every comment, key order and formatting; it never
  re-serialises the whole file. A pinned placement that violates a hard site rule (a building in
  water after the site changed) is a constraint failure (F8); pins never move silently.
- F8 Placement order is stable: pinned first; then every object is placed after all objects its
  rules target; among objects that are free to go, crossings before open spaces before landmarks,
  each in specification order. Two objects whose rules target each other, directly or in a ring, are
  a validation error naming them. Adding an object never moves objects of its own kind or of an
  earlier kind: a new landmark moves nothing, a new open space can move landmarks, a new crossing
  can move open spaces and landmarks; pinned objects never move. The fixed kind order is
  superseded by ADR-066: districts, open spaces, landmarks and crossings interleave in the
  order of a dependency graph, and the kind order is only the tie-break. On collision the generator searches
  outward in a deterministic spiral of at most `MAX_PLACEMENT_RINGS` (a core constant, 12, changed
  only by ADR). If no candidate satisfies every hard constraint, generation stops: exit code 3, no
  output files written, `--write-back` does not run, and stderr lists the object identifier, the
  failed rule and the candidates tried. A soft rule the generator could not meet is a warning on
  stderr naming the object and the rule; it never changes the exit code (Jeffrey, ADR-059).
- F9 Walls derive from the districts and walls their `encloses` lists, nesting
  transitively; separate walls stand side by side; a wall's boundary follows coast, river or
  lake where its districts touch water. Gates sit where roads cross the wall. Palisade,
  stone and razed (the line of a torn-down wall) are distinct wall types.
- F10 Streets: primary roads are the specification roads' courses (through roads run on; ending
  roads end at the core or at their pinned landmark or open space; local roads run between
  their two ends) plus links from the core to every market square and to every landmark with
  `importance: major`, secondary streets
  per district following a direction field (radial around plazas, boundary-following along
  walls and water, noise for organic wards), tertiary alleys per block.
- F11 Districts can be locked to a compass sector and to adjacency with water; whether a
  district lies inside a wall is set by that wall's `encloses` (F12).
- F12 A district lies inside a wall only when that wall's `encloses` lists it, directly or
  through a nested wall; every other district, farmland and suburbs included, lies outside.

### 5.3 Output
- F13 SVG with layers as groups: terrain, water, roads, crossings, core, walls, streets,
  buildings, landmarks, labels, legend, optional paper layer, and the frame on top (ADR-042,
  ADR-047). PNG at a chosen DPI: screen resolution and A4 at 300 DPI
  must work; A3 at 300 DPI is a nice-to-have.
- F14 Numbered landmark markers with a legend; labels placed without overlap; leader lines only
  as a last resort.
- F15 A machine-readable model export (JSON) with all identifiers, so later tools and Foundry export
  can reference objects. It carries `schema` (the model schema version, starting at 1) and
  `generator` (the git commit hash of the build).
- F16 Foundry VTT, two steps. Minimal, right after the first handout: a label-free PNG plus
  scene JSON with correct dimensions and grid so the map is usable in a session. Full, later:
  city wall as walls, gates as doors, landmark notes linked to journal entries, Universal VTT.
  The Foundry target version is v13 until an ADR changes it.

### 5.4 CLI
- F17 `generate <specification> [--seed N] [--output DIR] [--png] [--dpi N] [--scale 1:N]
  [--write-back] [--reuse-positions | --no-reuse-positions]`. `--seed` overrides the specification's
  seed for that run only; the seed used is part of every output file name; `--write-back` writes the
  seed used into the specification. `--reuse-positions` and `--no-reuse-positions` override
  `presets.reuse_positions` for that run only; giving both is an error.
- F18 `validate <specification>`.
- F19 `sweep <specification> --seeds A..B` writes a contact sheet and metrics CSV (see §7).
- F20 Exit codes: 0 success; 1 I/O or internal error; 2 invalid input (specification, pack or style
  file fails validation, including a duplicate rule identifier across packs or an unknown
  evaluator); 3 constraint failure. Warnings never change the exit code.

## 6. Quality requirements

- Q1 Determinism verified in CI on Windows and Linux: generating twice gives byte-identical
  model JSON and SVG; a change of seed leaves pinned placements byte-identical; adding one
  landmark leaves all objects outside its cell and one-ring byte-identical. PNG bytes are not
  compared.
- Q2 In a release build on Jeffrey's machine: a city of 10,000 people generates in
  under 5 seconds and renders to an A3 PNG in under 15 seconds. `sweep` has no budget.
  No optimisation work is done while these limits hold. When a limit is exceeded, Jeffrey
  decides whether to raise the limit or optimise.
- Q3 Core has no I/O and no platform dependencies; it compiles to WASM without changes (not a
  release target, a purity check).
- Q4 Labels at 300 DPI are at least 8 pt equivalent; landmark numbers readable on A4.
- Q5 Scale: the model is in metres; the renderer fits the city to the page by default and
  always draws a scale bar and north arrow. `--scale 1:N` locks a ratio for comparable series.
  If fit-to-page makes the median building smaller than 2 px at the chosen DPI, the
  renderer warns and suggests a larger paper size or a district inset.

## 7. Diversity requirement (the "only cloudy days" problem)

Calibrating on Truro alone would bias every parameter towards one timber port. Mitigation:
- Three calibration cities with deliberately different geometry (below), in order: Truro
  (simple), Arcachon (hard constraints), Bearna (vertical terrain).
- An **expressive range harness**, built at milestone 5 (the first milestone with streets; a skeleton in pass 1, complete in pass 2,
  ARCHITECTURE.md §9):
  run many
  seeds, compute cheap metrics (enclosed fraction, street density gradient from centre, block
  size distribution, share of water-adjacent blocks, landmark-to-market graph distance, wall
  perimeter to area), plot them, and compare against a handful of real medieval town plans.
  Presets must be tuned per era or culture, never from one sample.

## 8. Calibration city briefs

These are extracted from the vault, not invented. Every landmark named here exists as a vault
note or is stated in the city's note. Where the vault is silent the item is listed under GM?.

### 8.1 Truro (calibration city 1: simple port)

Source: `Lore/Shards/Isle of Green/Cities/Truro/Truro.md` and `Truro at Festival.md`.

- Settlement level 9, city, population 10,000. South-eastern coast of the Isle of Green, warm
  water port, gateway between Ys Ywain and the other shards.
- **Look:** early-medieval Viking-meets-Irish fishing town. Mostly timber: longhouses,
  workshops, net-sheds, halls. A few squat stone buildings for the things that matter.
  Plank walkways, fish-drying racks, upturned boats, shipyards. Everything tips toward the
  harbour.
- **Defences:** palisade walls on the landward side only. Sea side open.
- **Terrain:** sea to the east and south-east; the city sits in a bay or inlet. Mental
  model: Dublin. A river runs through the city to the sea (GM 2026-10-19, not yet shown to
  players; course and which bank the Lodge is on are free). Hills nearby with shifting ore
  veins (ironworking), interior behind the hills with goblinoid raiders.
- **Economy to show:** artisan shipyards (bespoke longboats and galleys), pearl diving and
  fishing, iron smithing supplied from the hills.
- **Landmarks (vault + GM 2026-10-19):** The Truro Lodge (oldest Pathfinder lodge, stone;
  central, adjacent to the harbour and warehouse district), the Council's Hall (a longhall
  holding the Council of Two), The Raised Anchor, The Debtor's Shrine, shrines (plural,
  stone; one in the residential district north-west of the Lodge), the harbour, the ship
  manufactories south and south-west of the harbour, a festival market space (the
  Pathfinder Festival spreads market stands citywide).
- **Districts (GM 2026-10-19):** harbour and warehouses (adjacent to the Lodge); residential
  with a shrine, north-west of the Lodge; craftsmen (blacksmiths, craftsmen and the like)
  north-east of the Lodge; ship manufactories south and south-west of the harbour; wealthy
  halls (vault: stone, placement open); farms or fisher villages outside the palisade. There
  is **no Jotunnborn quarter**: the newer parts of the city, western and more inland but
  still inside the palisade, have many buildings built to Jotun scale. Model that as a
  district attribute (building scale), not a district; replaced on 2026-11-09 by the New Town
  district below, until #229 adds building scale. The palisade was expanded to enclose
  the newer parts; that is a Truro fact, not a general generator rule.
- **Rule hooks:** "uncertain alleys" layer from Physical Reality (busy boulevards stable, dark
  alleys fluid). Festival state could be a decorator (banners, stands), not geometry.
- **Specification answers (GM 2026-10-29, #193):** population 10,000 (the vault figure; the
  Traveler's Curse explains a port twice the size of a real one of its era); seed 1;
  `extent_metres` 2400; the river is written into `Truro.md`; the default rule pack only, a
  Truro or Norse-Irish pack is a later issue.
  Coast and water: the sea lies south-east of the centre, the coast is a bay with a beach
  shore (Viking-age Dublin Bay had sand, not yet the later salt marsh); the river has no name
  (identifier `river`), enters from the north-west and reaches the bay, 40 m wide so ships
  can pass up it without it splitting the town; the harbour lies along the coast with 500 m
  of waterfront; the water is tidal.
  Hills and land: the Ironworking Hills behind the town and the Iron Hills, days of
  travel to the north-east, are one range; three low hills (30 m high, 300 m across) at
  north, north-east and the centre; a gentle slope toward the sea (10 m per km); no cliffs, hollows or plateau.
  Outside covers farmland, forest and heath, with a forest band 300 m deep from the west
  toward the fey woods; no covers inside the town.
  Roads: the King's Way enters from the west through the forest and ends at the town core;
  a minor ore road comes from the north-east hills to the core; no coast road; roads cross
  the river by bridge; the King's Way is major.
  Defences: the current palisade, open along the bay and the river, plus a razed line where
  the old palisade stood before the expansion; two named gates, the King's Gate (King's Way,
  west) and the Miner's Gate (ore road, north-east); no citadel.
  Lodge and council: the council hall is named the Council's Hall (a long hall), function
  `civic`, near the town core inside a mercantile district near the harbour; the Lodge stands
  at the town core (hard `near: core`), so "north-west of the Lodge" is written as
  `compass_region` from the core (#228 designs a direction measured from a landmark). The
  Lodge's function is `civic`; it is not pinned until a generated map shows a place worth
  keeping. Gates keep identifiers `kings_gate` and `miners_gate` until #227 adds names.
  Districts (GM 2026-11-09): a `harbour` district (quays and warehouses, on the water) and a
  `commerce` mercantile district with the Council's Hall, next to each other near the core;
  ship manufactories as a separate `works` district on the water to the south-west; the
  vault's artisan quarter is the `craft` district to the north-east; the homes to the
  north-west are `poor` and hold the Debtor's Shrine; the wealthy halls are a `rich`
  district of homes on the north or north-east hills; the old palisade (the razed line)
  enclosed only the Harbour, the Mercantile Quarter and the Lodge; a
  `residential` district of fisher homes lies outside the walls along the bay, close to the
  palisade, because the Traveler's Curse makes everything out of sight more dangerous;
  farms are land cover only. The newer western parts are a district of homes with
  `group: jotun`, until #229 adds a building-scale field.
  Landmarks and squares (GM 2026-11-09): The Raised Anchor near the shipyards; shrines to
  Imgrin and Attar (unnamed, `imgrin_shrine` and `attar_shrine`) besides the Debtor's
  Shrine to Bearna; the Lodge holds its own shrine to Bearna; at least one temple to
  Tyranos; all five shops; the contest square is a `plaza` near the core and the Lodge, at
  the steps of the Council's Hall (the vault's "low hall at the edge of the square"), used
  as a market during the festival; a separate market square; one more bridge in town,
  between the mercantile district and the rich district.
  Placement rules (GM 2026-11-09): the Tyranos temple is `religious` (it also serves as
  barracks; a landmark has one function until #232 allows several) and stands near the
  King's Gate; the shrines to Imgrin and Attar are placed by the generator; Gerard's Forge,
  Rhys and Arcatus's workshop in the craft district, Helge's by the harbour, Fizzwick &
  Brisa in the mercantile district; the market square in the mercantile district near the
  harbour; district weights: each district of homes 2 (poor, rich, Jotun, fisher), harbour
  1.5, mercantile, craft and works 1; must-hold facts are hard (on the water, inside or
  outside the walls, the Lodge at the core), compass directions and `near` are soft.
  Map names (GM 2026-11-09): Harbour, Mercantile Quarter, Artisan Quarter, Shipyards, Poor
  Quarter, Wealthy Halls, New Town (the Jotun-scale west), Fisher Homes, Shrine of Imgrin,
  Shrine of Attar, Temple of Tyranos; the other landmarks keep their vault names.
  The current palisade encloses every district except the Fisher Homes; the razed old line
  encloses the Harbour, the Mercantile Quarter and the Lodge (GM 2026-11-09).
  The Shipyards touch the water (hard: ships are built there), lie near the harbour and to
  the south-west (soft) (GM 2026-11-09).
  Stage 6 answers (GM 2026-11-09): the Fisher Homes use `near: harbour` until a district rule
  can point at a wall (#231); `in_district` and `on_high_ground` are soft; the Lodge and the
  Council's Hall are `major`; the contest square lies within 30 m of the Council's Hall; the
  shop functions are `production` (Gerard's Forge, Rhys, Arcatus's Workshop) and `commerce`
  (Helge's, Fizzwick & Brisa).
- Answered 2026-11-09: the wealthy halls are the Wealthy Halls district on the north and
  north-east hills (above). The riots branch is out of scope: version 1 describes the city as
  it is now. City evolution over time is a later version, see §4.

### 8.2 Arcachon (calibration city 2: hard constraints)

Source: `Lore/Shards/Valleys of Flowers/Cities/Arcachon/Arcachon.md` and linked notes.

- Capital of Arcataine, City of Four Seasons, patron city of Catuchon. Level **GM?**,
  population **GM?** (the note has no settlement block).
- **Site:** peninsula on the western coast of the Valleys of Flowers, water on three sides,
  wrapped around an inlet of the Sea of Wine. Visitors arrive by ship on the north side.
  Landward exit is to the south.
- **Look:** Byzantine court splendour filtered through High Medieval southern France. Thick
  walls, modest windows, all-weather architecture because each district has real seasonal
  weather. Walls never breached; strong stone fortifications.
- **Districts, fixed to the compass; the season each holds rotates on a king's death:**
  - North, currently Spring: commercial and maritime hub, taverns, shops, warehouses, nearest
    the inlet.
  - East, currently Winter: apothecaries, doctors, butchers, tanners, mortuaries.
  - South, currently Autumn: seat of government, landward exit, otherwise undeveloped.
  - West, currently Summer: cultural and residential heart, noble quarter, theatre, pleasure
    houses.
- **Landmarks (vault):**
  - Castle Polignac, fixed, always South.
  - The Grand Academy of Arcachon, fixed, North.
  - Temple of Resplendent Healing, fixed, East, cross-shaped, with a market square outside.
  - Midsummer's Eve theatre, moves with the season, currently West, in the former naval academy
    building (French Gothic).
  - The Purple Dragon tavern, moves with the season, currently North tavern row.
  - Grand Arsenal, fixed, location to confirm (**GM?**), Purple Navy shipyard, needs water.
  - Noble quarter, currently West.
  - A blood-spewing fountain somewhere in the city (Act One hook; a decorator, not a landmark).
- **Rule hooks this city forces:** `compass_region` as a hard district constraint; a "season"
  attribute per district with a rotation rule; `fixed` versus `moves_with_season` landmarks,
  where a season rotation re-places the moving ones but never the fixed ones. This is the
  stress test for rule packs and for pinning.
- **GM?** Settlement level and population. Compass direction of the inlet mouth. Whether the
  Grand Arsenal is North (maritime) or West. Number and placement of gates on the south wall.
  Is the peninsula flat or does it rise toward the castle?

### 8.3 Bearna (calibration city 3: vertical terrain)

Source: `Lore/Shards/Isle of Green/Cities/Bearna/Bearna.md`, `The Adventurer's Rest.md`,
`Isle of Green.md`.

- Level 12 city, elf trait, capital of Ys Ywain, population 10,000 (6,500 humans, 1,500 wood
  elves, 1,000 leshies, 800 Jotunn, 200 other). Patron city of the goddess Bearna.
- **Site:** dramatic cliffs at the convergence of three bodies of water: the Ocean of Bearna,
  the Ocean of Ygir, and the underground sea of Dis reached through an entrance carved into the
  cliff face. Westernmost major settlement on the Isle.
- **Look:** magical metropolis, elven influence, state-sponsored adventuring. Exact
  architecture **GM?**.
- **Landmarks (vault):** the Gateway to Dis (cliff-face entrance, trade and danger), the
  temple of Bearna (High Priestess Durina Copperbeard), the seat of High King Niall
  (name **GM?**), The Adventurer's Rest inn (the Gang of Five), the start of the Standing
  Stones path leading east toward the Fey Woods.
- **Rule hooks:** multi-level terrain (cliff top, cliff face, water level), a harbour on which
  water (**GM?**), a non-standard "gate" that is a cave mouth, an elven quarter and a leshy
  presence. Open question, Jeffrey decides at milestone 9: does Bearna need green-space
  rules?
- **GM?** Which parts of the city sit on top of the cliffs and which at water level? Is there a
  wall at all, given cliffs? Where do the three waters meet relative to the city? Name of the
  royal seat. Are the Seelie and Unseelie courts present as districts or only as politics?

## 9. Review tiers (what we look at, in what order)

The build order in ARCHITECTURE.md says what gets built. This table says what Jeffrey looks at
and judges at each checkpoint, and what is deliberately ignored so early reviews stay honest.
Districts (T2) are judged before landmarks (T3) because landmarks are placed inside
districts by stage S2, which runs after stage S1 produces the districts; judging landmarks
first would mean judging them against districts that do not exist yet.
The "judge" column lists yes-or-no questions. A tier passes when Jeffrey answers yes to
every question. Only Jeffrey passes a tier. Pretty is not a criterion before T6.

| Tier | What is on the page | Judge | Ignore |
|---|---|---|---|
| T0 Site | Coastline, water, hills, cliffs, land cover; no city | Does it read as the place in the brief? Is the sea on the compass side the brief states? | Style, labels |
| T1 A city | A blob of anonymous buildings inside a wall on that site | Does it read as a city at all? Is the built area within 30% of population times the preset's area per person? Is every building on land and off cliff faces? | Streets, districts, landmarks |
| T2 Districts | T1 plus districts shaded or hatched differently | Are districts where the constraints say? Is each district's area within 20% of its specification weight, and is every adjacency constraint satisfied (docks on water, farms outside)? | Street quality, landmarks, building detail |
| T3 Landmarks | T2 plus numbered landmark markers and a legend | Is every named landmark present, where the brief says, with a footprint of the class the specification names? Does pinning hold across seeds? | Street quality, building detail |
| T4 Streets | T3 plus primary, secondary and tertiary streets | Do the specification roads run their courses to their ends (the core, a pinned landmark or open space, or between two such places), through a gate wherever they cross a wall? Does a main street link the core to every market square and to every landmark with `importance: major`? Do districts have the right texture (radial, grid, organic)? Dead ends and absurd blocks? | Building detail, labels |
| T5 Buildings | T4 plus footprints per parcel, landmark footprints | Density gradient, block shapes, landmark footprints readable | Final style |
| T6 Handout | T5 with labels, legend, style preset, screen PNG and A4 print PNG | Can you hand this to players? Readable in print? | Nothing |
| T7 Rules | Arcachon with seasonal districts and moving landmarks | Does the pack change attributes only and no geometry (pack isolation test passes)? Does a season rotation move the theatre and never the castle? | Visual polish |
| T8 Terrain | Bearna with cliffs, levels, cave gate | Does vertical terrain work without special cases in core? | Visual polish |
| T9 Range | Contact sheets across many seeds for all three cities | Do the cities look different from each other and from themselves across seeds? Any collapse to one shape? | Individual map quality |

Every tier ends with a PNG in `output/` that was looked at, and notes in `documentation/DECISIONS.md` if
the look changed a decision. A later tier can fail an earlier tier's output; then the earlier tier is
reworked and re-passed before the later tier continues.

## 10. Open questions for the GM (collected)

All **GM?** items in §8. Everything else raised during the 2026-10-19 review is resolved; see
DECISIONS.md ADR-010 to ADR-012.
