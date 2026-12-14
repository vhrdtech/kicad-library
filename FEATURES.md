# Features

Status: ✅ done · 🚧 in progress · 📋 planned · 💡 idea · 🐛 bug

## LIB: library

- ✅ LIB-1 symbols-footprints: VHRD symbols and footprints (`symbols/`, `footprints/`); their 3D models live outside
  the repo (LIB-8)
- ✅ LIB-2 drawing-sheets: the VHRD A4 and A3 sheets (vhrd_brand KICAD-2), embedded in each kept template by
  `vhrd-kicad adopt`; the repo keeps no copy of its own
- ✅ LIB-3 power-symbols: `VHRD_power` supplies orange, grounds grey (vhrd_brand KICAD-4)
- ✅ LIB-4 project-template: "Vhrd Default" with the embedded A3 sheet, net class colours, text variables and a
  note legend sheet (one box per note kind, better_erc reads its colours)
- ✅ LIB-5 kind-first-layout: symbols in KiCad 10 `.kicad_symdir` libraries and footprints in `.pretty` libraries,
  named `VHRD_` plus the KiCad library they would belong to (`VHRD_Connector_Molex`, `VHRD_Package_DFN_QFN`);
  third-party parts sorted the same way (the private `VHRD_Vendor` library folded in, 7 Nov 2026); `migrate/2026-11.toml`
  maps every old symbol, footprint and 3D model to its new home; the templates are Vhrd Default, IO30 and
  Hammond-1455C801
- 🚧 LIB-6 kilib-check: `tools/kilib`, a Rust CLI: `kilib check` (every symbol, Footprint field, footprint and 3D model
  of the boards resolves through the library tables and path variables) and `kilib setup` (library rows through
  `${VHRD_LIBRARY_DIR}` / `${VHRD_VENDOR_LIBRARY_DIR}` from a rename map or the folders found, and the path variables,
  in this PC's KiCad config; `--dry-run`); `just check-boards`. Next: `just install` calling `kilib setup`
- ✅ LIB-7 kilib-migrate: `kilib migrate --map FILE PATH...` rewrites boards to a new library layout, only the strings
  the map matches (symbol ids and the `lib_symbols` cache, `Footprint` fields, `ki_fp_filters`, footprint ids,
  `${VHRD_3DMODEL_DIR}` model paths, old rows of project library tables), as a unified diff or `--write`;
  `kilib restructure --map FILE --vendor-dir DIR` builds the `VHRD_*.kicad_symdir` (one file per symbol) and
  `VHRD_*.pretty` layout from the old libraries (`--dry-run`); tests on synthetic fixtures, an extended set on a copy
  of the boards, and a check that the map covers every symbol, footprint and 3D model
- ✅ LIB-8 models-on-syncthing: no 3D models in the repo; footprints find theirs under `${VHRD_3DMODEL_DIR}`, in
  `own/` (made here) and `vendor/` (the makers', not redistributable), one `<FootprintLib>.3dshapes/` folder per
  footprint library
- ✅ LIB-9 license: `LICENSE.md`, CC-BY-SA 4.0 with KiCad's library exception, the same as KiCad's own libraries;
  `README.md` for outside users, and the repo scrubbed of tpm ids, PC names and people's names
- ✅ LIB-10 fab-designators: every footprint's designator only on its layer (F.Fab, B.Fab for bottom-side parts,
  Ref.Des since LIB-24;
  LIB-13's layers for test points, net ties and mechanical parts), visible and unlocked (mechanical: hidden), never on
  the silkscreen and never twice (the Value: LIB-21); the ink, measured in KiCad's stroke font, centred on the body
  (fab outline, else courtyard), pads ignored, 0.02 mm clear of the other drawing on its layer beyond the strokes;
  sized for the longest designator of the footprint's kind (R1004, C1001, TP526, U1004): smaller (1 to 0.2 mm),
  turned top to bottom, else the largest free spot nearest the centre, else down to 0.15 mm reported as tiny, else centred at
  0.2 mm and reported as no clean fit; strokes 15 % of the size, at least 0.025 mm; every fab line 0.05 mm;
  `kilib fab-designators` lists what breaks these rules with counts and sizes and `--write` fixes it
- ✅ LIB-11 stock-copies: KiCad stock footprints and symbols that boards use are copied into `VHRD_*` libraries of
  the same name (footprints: designator on F.Fab, fab lines 0.05 mm, Value on Value.F, all else as in stock; symbols:
  standalone, `Footprint` at our copy, `Mpn` fields, all pins and graphics as in stock), so KiCad updates never
  change them unannounced;
  `kilib stock import [--symbols]` copies, `kilib stock diff` compares the copies with the current stock library;
  `migrate/2026-11-stock.toml` re-points boards to the copies (21 footprints and 23 symbols of B153:
  `VHRD_Resistor_SMD`, `VHRD_Connector_PinSocket_2.54mm`, `VHRD_Transistor_BJT`, `VHRD_Amplifier_Operational`,
  `VHRD_74xGxx` and existing libraries)
- ✅ LIB-12 board-designators: `kilib fab-designators --board PCB` fits each placed footprint's own designator by the
  LIB-10 rules (a short one gets larger text), writing only the Reference's position, angle (left to right or top to bottom), size and
  thickness, and only where the Reference is already on its layer. A real part's text stays on its body at the
  largest size that fits; only a body with no clean spot at all sends it to its courtyard or free board beside it
  (up to 0.6 mm), plainly nearer it than any other part
- ✅ LIB-13 designator-layers: front/back pairs of user layers, typed so KiCad flips them, User.9/10 Ref.Test,
  User.11/12 Ref.Tie, User.13/14 Ref.Mech, User.15/16 Rooms (per sheet), User.33/34 Blocks (per block), named in
  the three templates; the class of a footprint from its library, name and designator prefix; `kilib layers` names them in an existing board's layer table only
- ✅ LIB-14 pin1-marks: parts with three or more pins and polar two-pin parts mark pin 1 on the fab layer, and on the
  silkscreen where they draw one, so no turn of the part that fits its pads leaves pin 1 in doubt; `kilib lint
  --rule pin1` reports missing, ambiguous and misplaced marks, `--write` chamfers a rectangular fab outline's pin-1
  corner and adds a silkscreen triangle. A three-pin part whose pads tell pin 1 apart (SOT-23 class) and a part that
  works the same turned half round (by the symbols that use it and `generate/connected-pins.toml`: a 4-pad crystal,
  the PTS815 tact switch) have none: `--write` takes the silkscreen and fab marks off and the 3D model's dimple off
  Xray.F/B. So does a keyed connector or switch (no turn fits its pads and body: USB-C, RJ45, D-sub), unless its
  pads form a row of 4 or more that pin 1 helps to count (FFC, board-to-board, pin header)
- ✅ LIB-15 footprint-attributes: test points, net ties, spark gaps, jumpers, logos and mounting holes out of the BOM
  and position files, fiducials in the position files only, parts SMD or through-hole as their pads are (`kilib lint
  --rule attrs`)
- ✅ LIB-16 courtyard-clearance: a closed courtyard 0.25 mm from pads and body, 0.1 mm for 0201 to 0603 passives;
  `kilib lint --rule courtyard` draws missing ones and grows rectangular ones
- ✅ LIB-17 model-paths: every part has a 3D model under `${VHRD_3DMODEL_DIR}` or `${KICAD10_3DMODEL_DIR}` that exists;
  `kilib lint --rule models` moves older KiCad variables to KICAD10 and lists missing models and files. Swept: every
  stock-imported footprint moved off `${KICAD10_3DMODEL_DIR}` onto `${VHRD_3DMODEL_DIR}/vendor/...` (no part depends
  on KiCad's stock 3D package); 4 of the 47 models have no upstream STEP file at all and stay reported missing
- ✅ LIB-18 silk-rules: silkscreen lines 0.12 mm, none onto a pad's mask opening, no text but pin-1 marks; `kilib lint
  --rule silk` sets widths and cuts lines round pads; `just check-footprints`
- ✅ LIB-19 ref-layer-outlines: test points draw their pad outline on Ref.Test, net ties, spark gaps and jumpers a box
  round their pads on Ref.Tie (0.05 mm out, 0.05 mm lines; `kilib lint --rule ref-outline`), and `kilib
  fab-designators` fits the designator to that drawing, beside it where nothing fits inside
- ✅ LIB-20 more-layers: User.17/18 Value.F/B, User.19/20 Pins.F/B, User.21/22 Centroid.F/B (front/back pairs), and
  KiCad's Dwgs.User and Cmts.User named Dimensions and Fab.Notes, in the three templates; `kilib layers` names them
  in an existing board, refuses boards in KiCad 8's layer numbering
- ✅ LIB-21 value-layer: each footprint's Value on Value.F/B (User.17/18), shown and unlocked (mechanical: hidden),
  fitted like the designator for a long value of the kind (100k, 4.7uF, TPS54202DDC) with the designator's ink as an
  obstacle, so both read side by side; just outside the body where it holds only the designator; `kilib
  fab-designators` checks and writes it, `--board` fits each placed footprint's own value (LIB-24: real parts only,
  centred on its own)
- ✅ LIB-22 pin-numbers: pin numbers on Pins.F/B (User.19/20) inside the part, at each pad's inner end: every pin of a
  connector, pin 1 and every 5th (10th past 40) of other parts with three or more pins; inside the fab outline (else
  the courtyard), left to right or top to bottom, 0.1 mm clear of pads and holes, a glyph's height from each other, one
  size per footprint (0.5 to 0.2 mm); a number with no room inside stays beside its pad and is listed (37 footprints);
  `kilib lint --rule pins`. A part with no pin-1 mark (3-pin SOT-23 class, half-turn-symmetric, keyed) gets every
  pad's number centred on the pad where every one fits (SMD only; 16 footprints), else every pin beside its pad (4).
  On a board `kilib designators --board` turns a placed part's numbers to read the same way, and a label on a pad
  shows the pad's `pinfunction` name (G, S, D) where it is at most 4 characters and fits
- ✅ LIB-23 centroid-cross: a 0.5 mm cross of 0.05 mm lines on Centroid.F/B (User.21/22) at the origin of every part
  and fiducial, for checking the position file; `kilib lint --rule centroid`. 163 footprints
- ✅ LIB-24 ref-des-layer: F.Fab/B.Fab carry the drawing alone (no text); real parts' designators on User.23/24
  Ref.Des.F/B, centred and fitted by the LIB-10 rules clear of the fab drawing of the same side; a real part's Value
  on Value.F/B centred the same way (the designator no obstacle, the two layers shown one at a time), sized in the
  library for the longest typical value of its kind (100K, 100nF, 4.7uH, BAS16TW, TPS54202); test points, net ties
  and mechanical parts keep their Value hidden on the fab layer; named in the three templates and by `kilib
  layers`; `kilib designators` (old name `fab-designators`) checks and writes it, `--board` fits each placed
  footprint's own designator and value. 196 footprints
- ✅ LIB-25 stock-decoupled: the library needs none of KiCad's stock libraries: every symbol's `Footprint` field and
  `ki_fp_filters` library is a `VHRD_*` library of the checkout, kept so by `tests/decoupled.rs`; `kilib check
  --only VHRD_` flags anything from another library on a board too (symbols, footprints, Footprint fields, the
  schematic's embedded symbols, filters); the stock map's `[filter_lib]` moves filter libraries. B153a is the first
  board on it. Next: the templates (power symbols and logos still stock, from vhrd_brand), the other boards
- 🚧 LIB-26 per-package-symbols: a generic symbol (`VHRD_Device:R`, `Footprint` empty) gets a symbol per package
  it is placed with (`VHRD_Device:R_0402`), derived from it with `Footprint` and `ki_fp_filters` set, so a
  footprint review or BOM line keyed by the library symbol covers it; `migrate/2026-11-packages.toml`
  (`[per_package]`) names them, `kilib per-package` makes them and lists a board's placed generics by footprint,
  `kilib migrate` moves placed symbols by their footprint (the schematic's cache gets the copies);
  `tests/per_package.rs` keeps the library and the map in step. 22 symbols for b153a's 15 generics. Next: the
  other boards
- ✅ LIB-27 chip-step-models: `kilib model chip` writes STEP models of chip passives and power inductors from the
  tables in `generate/` (one per size and height) into `${VHRD_3DMODEL_DIR}/generated/`; a STEP writer of kilib's
  own (`kilib::step`, AP214, coloured prism solids), no CAD kernel. KiCad's 3D viewer reads them with their colours
- ✅ LIB-28 chip-footprints: chip R, C and L footprints, one per size and body height (`C_0805_2012Metric_H1.25`):
  KiCad's stock IPC-7351 nominal land of the size, the generated model of that height (LIB-27); sizes and heights
  from the makers' tables in `generate/chip-passives.toml` (R 0201-2512, C 0201-1812, L 0201-1210, multilayer and
  wire-wound); `kilib footprint chip` makes them, each with its per-package symbol (`VHRD_Device:C_0805_H1.25`,
  LIB-26) on the generic `R`, `C` or `L`; `tests/chip_tables.rs` keeps tables, footprints and map in step. 34
  footprints
- ✅ LIB-29 power-inductors: shielded (ferrite drum: Sunlord SWPA, Bourns SRN, TDK VLS, Würth LQS) and moulded
  (metal composite: Murata DFE, Coilcraft XAL/XFL, Würth MAPI/XHMI, Cyntec, Bourns SRP, TDK SPM) power inductors,
  one footprint per body and height (`L_Shielded_4.0x4.0mm_H2.0`, `L_Molded_4.0x4.0mm_H3.1`), the land of the maker
  named in the description with the series it fits; bodies, electrodes and lands in `generate/power-inductors.toml`,
  generated models, per-package symbols on `VHRD_Device:L_Iron`. 68 footprints over 17 bodies
- ✅ LIB-30 current-sense-shunts: metal-element current-sense resistors 0603 to 2512 (Vishay WSL/WSLP/WSLT/WSLS,
  Yageo PE, PE_L and PA, Bourns CRF/CRA, TT LRMAP, Rohm GMR100, Isabellenhütte SMS), one footprint per size,
  height and land (`R_Shunt_1206_3216Metric_H0.6_Pad1.85x1.85mm_Gap0.45mm`). The land is IPC-7351B nominal,
  computed from each series' body and termination length per resistance range (`kilib::ipc`, the formula of
  KiCad's stock chip lands, gap at least 0.30 mm), so the long terminations are covered without the extra copper of
  the makers' lands; the maker's land is in the description. Data in `generate/current-sense.toml`,
  `kilib footprint shunts` prints the table; a `shunt` model style (metal element under a black coat, long
  terminations); per-package symbols on `VHRD_Device:R`. 42 footprints
- ✅ LIB-31 chip-led-models: chip LEDs 0402 (H0.2, H0.4, H0.5) and 0603 (H0.2, H0.35, H0.65, H0.8, H0.95) in red,
  orange, yellow, green, blue and white, one footprint per size, height and colour
  (`LED_0603_1608Metric_H0.8_Red`): the stock IPC land with the `_Arrow` silkscreen. The generated model shows the
  LED's colour: a white board with gold ends and a lens tinted in the emission colour, see-through with the die
  inside for a water-clear lens (`SURFACE_STYLE_TRANSPARENT`), the opaque yellow phosphor for white. Heights, board
  and lens from LiteOn, Kingbright, OSRAM and Würth drawings in `generate/chip-leds.toml` (`kilib::chip::led`);
  per-package symbols on `VHRD_Device:LED_<Colour>` (`LED_Red_0603_H0.8`). 48 footprints
- ✅ LIB-32 layout-priority-marks: parts that need care in layout show in the PCB editor on layers of their own.
  Every symbol carries the empty, hidden fields `Layout_Critical` and `Layout_Important` (`kilib layout-fields`,
  also for schematics placed before), every real part's footprint the empty, shown properties of the same names on
  Crit.F/B (User.25/26) and Imp.F/B (User.27/28), each fitted for its note beside the body inside the courtyard, level along a longer edge or turned top to bottom at a shorter
  one, whichever gives larger text (Critical one side, Important the opposite), clear of the designator's own ink, falling back to the centre where the
  footprint draws no courtyard (`kilib lint --rule layout`). A schematic sets a short note (`U101.5 VDD`,
  `FB U301`); Update PCB from Schematic carries it to the footprint, where it shows; empty, nothing shows. `kilib
  designators --board` fits a set note to its text the same way and moves one KiCad left hidden on the fab layer.
  `tests/layout.rs` keeps symbols and footprints in step. Next: better_erc sets the notes.
- ✅ LIB-33 layer-presets: PCB Editor layer presets, `kilib presets` into a project's `board.layer_presets`
  (`generate/layer-presets.toml`, KiCad's `LAYER_PRESET`): `Layout.F`/`B` (F.Cu/B.Cu, F.Fab/B.Fab, Crit, Imp,
  Ref.Des, Courtyard, Edge.Cuts; pads, vias, ratsnest), `Assembly.F`/`B` (Fab, Ref.Des, Value, Centroid, Courtyard,
  Edge.Cuts; no copper), `Pins.F`/`B` (Cu, Fab, Pins, Edge.Cuts) and `Silk.F`/`B` (SilkS, Mask, Paste, Cu,
  Edge.Cuts), each `B` the back counterpart, flipped. A preset of the same name is replaced, the project's own
  kept; a board lacking a named user layer is told to run `kilib layers --write` first. The three templates have
  them; `tests/layer_presets.rs` keeps the table and the templates in step.
- ✅ LIB-34 body-layer: Body.F/B (User.5/6), a front/back pair KiCad flips with the part, carry each part's full top
  view, the outline of its 3D model; in the templates, the Floorplan presets and `kilib layers`, which moves bodies
  a board still draws on User.2 (the old Body.F) to the pair by the footprint's side. Every real part with a model
  has one: `kilib footprint chip` draws the table body, hw `tools/footprint_tools` (`body.py`) projects the STEP
  model of the others; test points, net ties and mechanical footprints have none.
- ✅ LIB-35 xray-layer: Xray.F/B (User.7/8) carry every edge of a part's 3D model seen from above, hidden ones
  included (leads, terminations, bottom electrodes and exposed pads under the body, internal outlines); in the
  templates, the Pins presets and `kilib layers`. `kilib footprint chip` draws it from the model it generates, hw
  `tools/footprint_tools` (`fc_xray.py`, `xray.py`) from the STEP model of the others; test points, net ties and
  mechanical footprints have none.
- ✅ LIB-36 pin1-layer: Pin1.F/B (User.29/30) carry a filled dot (0.3 to 0.8 mm), centred on pin 1's own pad, for a
  part of three or more pins whose pads do not already tell pin 1 apart (an asymmetric SOT-23, SOT-323, SOT-89,
  SOT-223... gets none, and so does a part that works the same turned half round or a keyed connector without a
  counted pad row; a symmetric QFN, QFP, SOIC, SOT-23-6, SOT-363 or connector keeps it); a polar two-pin part
  (diode, LED, battery, polarised capacitor) gets a bar across the cathode or plus pad instead, square to the part's
  axis (`kilib lint --rule pin1-body`; 104 dots, 58 bars). The Assembly presets show Body and Pin1 instead of
  the fab drawing; every preset with Body shows Pin1 of that side.
- ✅ LIB-37 pin-ruler: Ruler.F/B (User.31/32) carry a pin ruler beside the pads of QFP, QFN/DFN, SOIC/TSSOP (8 pins
  or more) and FFC or board-to-board connectors (a counted row, 1 mm pitch or finer), never BGA, LGA or WLCSP: a
  large tick and the number at pin 1, every 10th pin and each side's end pins, a small tick at 5, 15, 25..., on the
  pin's centre line beyond the toe, 0.4 mm clear of every mask opening (`kilib lint --rule ruler`, sizes in
  `generate/ruler.toml`; 47 footprints). The Pins presets show it. The library keeps it off the silkscreen; `kilib
  ruler --board PCB --silk on|off` copies it onto a board's silkscreen with 0.8 mm numbers, or takes the copy off.
- ✅ LIB-38 hole-dims: mounting holes carry a circle as large as the drill and a radial dimension reading the
  diameter (`⌀3.2`) on Dimensions (Dwgs.User), so the Dimensions preset shows each hole's size with no copper layer
  on (`kilib lint --rule hole-dims`). VHRD_MountingHole has the M1.6, M2, M3 and M4 holes; the stock map moves
  boards from KiCad's MountingHole M2, M3 and M4 to them.
- ✅ LIB-39 mx3-datasheet: a part symbol's `Datasheet` field is `mx3:` and a `${MpnN}` for each `Mpn` field the symbol
  has (`mx3:${Mpn1} ${Mpn2}`; a symbol without one gets an empty `Mpn1`), so Show Datasheet (`D`) in the schematic opens
  the library's document of the board's part numbers through mx3 (mx3 LIB-14, `docs/kicad-datasheet.md` there). A symbol
  keeps its vendor URL while it has no `Mpn` value; power symbols and parts not in the BOM keep theirs. A part whose
  document the library lacks gets it first (`mx3 lib fetch`, `mx3 lib cover`), so no link is lost.
- ✅ LIB-40 datasheet-link-lint: `kilib lint --rule datasheet-link` checks each symbol's `mx3:` `Datasheet` against its
  `Mpn` fields (a reference to a field it lacks, an `Mpn` field it misses) and the fix writes `mx3:` and a `${MpnN}`
  for each, in field order; vendor URLs and empty ones are left alone. better_erc's `LIB-30` checks the same on
  boards and `berc fix datasheet-links` fixes them · `tools/kilib/crates/kilib/src/lint/datasheet_link.rs`
- ✅ LIB-41 requirements-field: a generic symbol states in its `Requirements` field what a part must meet, and its
  `Mpn` alternates are parts that meet it; `Requirements_Why` gives the reasons, and a placed part may append its own. No tool reads
  it yet (README "Alternates and Requirements") · `VHRD_Transistor_FET:NMOS_Logic40V_SOT-323`,
  `VHRD_Diode:TVS_Avalanche20V_SOD-123F`
- ✅ LIB-42 fab-text-mono: designators and real parts' Values drawn in IBM Plex Mono, KiCad's outline font (installed
  on the PC, never embedded), fitted by its cell box (advance per character across, its own ink top to bottom) from the
  face's bundled metrics as KiCad 10 lays it out, so texts of one length get one size and spot; layout
  notes and pin numbers keep the stroke font; `kilib designators` checks and writes the face. On a board (`--board`)
  designators are at most 0.6 mm and values 0.4 mm, and a Value its body holds nowhere takes the LIB-12 room
  search beside the part, clear of other values. There a real part's text never crosses another part's Body
  drawing or courtyard, a text of its kind or its own Body drawing; one that fits nowhere stays centred on its body
- ✅ LIB-43 fixture-parts: symbols, footprints and 3D models for a production test fixture (STM32G4 controller, USB to
  JTAG, power metering, analog multiplexing, 24 V supply, FFC, Micro-Fit and XT30 connectors); TI parts on TI's own
  lands, models without a vendor download drawn from the datasheets into `own/`