# Graph Report - mod-helper  (2026-11-29)

## Corpus Check
- 119 files · ~378,713 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 1, .toml 1)

## Summary
- 4837 nodes · 13928 edges · 213 communities (148 shown, 65 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 613 edges (avg confidence: 0.77)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `90cd9a75`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Editor Map Ops
- geo.rs
- Navy Content UI
- Script Shapes
- Id
- ui/army.rs
- Block
- objects_ui.rs
- editor/tests.rs
- tree.rs
- Supply Model
- Editor
- Ship Designs & Modules
- Editor Panels & Bitmaps
- Script Kind Definitions
- Script Definition Store
- Map Editor Core
- raster.rs
- Wizard Field Shapes
- buildings.rs
- App Shell
- welcome.rs
- terrain_ui.rs
- README Concepts
- Crs
- import/mod.rs
- Content Tools Page
- Division Designer
- Wizard Forms UI
- apply_wizard
- 3D Math
- kinds.rs
- Document & Bitmaps
- Mod Build Pipeline
- src/zip.rs
- Supply UI
- Model Catalog
- from_image.rs
- Model Import Window
- River Model
- Map Projection
- bitmaps.rs
- release.yml
- osm.rs
- content/validate.rs
- models/mod.rs
- limits.rs
- btreemap
- Focus Operations
- Game Launcher
- ui/territory.rs
- Content Import
- Project
- layers.rs
- import_ui.rs
- vanilla.rs
- Project & Settings
- Cut Tool
- Map View Drawing
- texture_ui.rs
- img.rs
- FieldType
- code.rs
- Tag Refactoring
- Model Materials
- Sprite Picker
- raster_lazy.rs
- egui
- content/army.rs
- statemap.rs
- docs.rs
- Wizard Roles
- K-Means Clustering
- Sprite Files (gfx)
- hoi4.rs
- DefKey
- ui/mod.rs
- glTF Import
- Stockpile Editor
- paint_export_import_and_save
- Country Colours & Flags
- TreeState
- Straits & Adjacencies
- vector.rs
- provmap.rs
- TerrainTypes
- drawio.rs
- Level
- ui/territory.rs
- Wizard Shape Parts
- Block
- Model
- Cx
- density.rs
- Editor
- newproject/mod.rs
- make
- V3
- Localisation
- pending.rs
- Water
- lasso.rs
- path
- Cover
- MapFacts
- Tool Icon Kinds
- Tool Selector
- editor/validate.rs
- content/build.rs
- app.rs
- bundle.rs
- Progress
- extract
- ops.rs
- util.rs
- editor/mod.rs
- Entry
- Editor
- super
- Index
- editor/render.rs
- Writer<W>
- Loop
- Cargo Package
- Raster
- Pixels
- obj.rs
- Rng
- catalog
- Colormap
- ambient.rs
- Tab
- CLAUDE.md
- Assembler
- main.rs
- Filter
- ModEntry
- Mode
- PixelValue
- .texture_panel
- .resample
- default_game_dir
- Pics
- TileSource
- context_as
- install.sh
- Channel
- .terrain_result
- BitmapAct
- Origin
- result
- rail.rs
- State
- Origin
- water_of

## God Nodes (most connected - your core abstractions)
1. `Cx` - 222 edges
2. `Id` - 218 edges
3. `Editor` - 127 edges
4. `Block` - 126 edges
5. `Store` - 119 edges
6. `MapData` - 68 edges
7. `Act` - 67 edges
8. `App` - 66 edges
9. `Doc` - 62 edges
10. `Crs` - 61 edges

## Surprising Connections (you probably didn't know these)
- `in_stock()` --references--> `UnitDb`  [INFERRED]
  src/content/army.rs → src/content/units.rs
- `Act` --references--> `BitmapAct`  [INFERRED]
  src/editor/mod.rs → src/editor/texture_ui.rs
- `StyleKey` --references--> `DensityParams`  [INFERRED]
  src/editor/mod.rs → src/editor/density.rs
- `Editor` --references--> `BuildJob`  [INFERRED]
  src/editor/mod.rs → src/editor/build.rs
- `Editor` --references--> `DensityParams`  [INFERRED]
  src/editor/mod.rs → src/editor/density.rs

## Import Cycles
- 2-file cycle: `src/editor/content_link.rs -> src/editor/mod.rs -> src/editor/content_link.rs`
- 2-file cycle: `src/content/ui/tree.rs -> src/newproject/hoi4.rs -> src/content/ui/tree.rs`
- 3-file cycle: `src/content/ui/form.rs -> src/newproject/hoi4.rs -> src/content/ui/tree.rs -> src/content/ui/form.rs`
- 3-file cycle: `src/content/refactor.rs -> src/newproject/hoi4.rs -> src/content/ui/tree.rs -> src/content/refactor.rs`
- 3-file cycle: `src/content/ui/mod.rs -> src/newproject/hoi4.rs -> src/content/ui/tree.rs -> src/content/ui/mod.rs`
- 3-file cycle: `src/layers.rs -> src/webtiles.rs -> src/view.rs -> src/layers.rs`
- 4-file cycle: `src/content/ui/form.rs -> src/content/ui/mod.rs -> src/newproject/hoi4.rs -> src/content/ui/tree.rs -> src/content/ui/form.rs`
- 4-file cycle: `src/content/refactor.rs -> src/newproject/hoi4.rs -> src/content/ui/tree.rs -> src/content/ui/form.rs -> src/content/refactor.rs`
- 5-file cycle: `src/content/ui/form.rs -> src/content/ui/picker.rs -> src/content/ui/mod.rs -> src/newproject/hoi4.rs -> src/content/ui/tree.rs -> src/content/ui/form.rs`
- 5-file cycle: `src/content/ui/form.rs -> src/content/ui/statemap.rs -> src/content/ui/mod.rs -> src/newproject/hoi4.rs -> src/content/ui/tree.rs -> src/content/ui/form.rs`

## Hyperedges (group relationships)
- **Save, build, validate, play pipeline** — readme_saving_backups, readme_mod_builder, readme_mod_validation, readme_game_launcher [EXTRACTED 1.00]
- **Nation military content: division designer, army, navy, air, stockpile** — readme_division_designer, readme_army_page, readme_navy_page, readme_air_page, readme_stockpile [EXTRACTED 1.00]
- **DLC-aware checks and fallbacks** — readme_dlc_handling, readme_division_designer, readme_air_page, readme_stockpile, readme_content_check [INFERRED 0.85]

## Communities (213 total, 65 thin omitted)

### Community 0 - "Editor Map Ops"
Cohesion: 0.10
Nodes (4): Id, Doc, roman(), seg_dist2()

### Community 1 - "geo.rs"
Cohesion: 0.05
Nodes (47): A, AuxXml, Crs, crs_from_wkt(), .LAEA_EUROPE, .UNKNOWN, DEGREE, escape_xml() (+39 more)

### Community 2 - "Navy Content UI"
Cohesion: 0.05
Nodes (88): plain(), category_name(), designs(), Fleet, naval_oob(), naval_oobs(), OobLine, read_design() (+80 more)

### Community 3 - "Script Shapes"
Cohesion: 0.05
Nodes (74): a_new_field_starts_filled(), ADMIRAL, ADVISOR, ADVISOR_SLOTS, AI_STRATEGIES, AUTONOMY, broken_fields_are_not_replaced(), CONTINUOUS (+66 more)

### Community 4 - "Id"
Cohesion: 0.06
Nodes (25): ADJ_KINDS, backup(), backup_times(), BACKUPS_KEPT, Bitmaps, compact(), Index, Later (+17 more)

### Community 5 - "ui/army.rs"
Cohesion: 0.07
Nodes (45): Edit, SHARED, a_new_order_of_battle_is_made(), Act, Add, AllMen, Factor, MakeOob (+37 more)

### Community 6 - "Block"
Cohesion: 0.04
Nodes (70): branch_block(), render_fallback(), an_else_inside_the_if(), closest(), edit_distance(), elses_after_an_if_go_inside_it(), guards_follow_if_and_else(), installed() (+62 more)

### Community 7 - "objects_ui.rs"
Cohesion: 0.08
Nodes (24): color_image(), default_play(), Done, Icon, Thumb, Drag, Box, Move (+16 more)

### Community 8 - "editor/tests.rs"
Cohesion: 0.22
Nodes (24): Backup, backups(), copy_map(), crossings(), dirs(), errors(), imported_base_game_builds(), issues() (+16 more)

### Community 9 - "tree.rs"
Cohesion: 0.18
Nodes (20): adds_a_focus_on_a_cell(), CARD_W, CH, CW, deletes_and_forgets_what_named_it(), duplicates_a_branch(), exclusive_goes_both_ways(), Export (+12 more)

### Community 10 - "Supply Model"
Cohesion: 0.08
Nodes (52): auto_links(), auto_vp(), blocked_borders_cut_the_way(), CAPITAL, coastal(), CROSSING_COST, DROP_REDUCTION_AT_MAX_INFRA, each_nation_stays_home_one_country_does_not() (+44 more)

### Community 11 - "Editor"
Cohesion: 0.12
Nodes (10): animation_of(), Editor, Folder, folder_ui(), OnScreen, pick_of(), play_label(), play_of() (+2 more)

### Community 12 - "Ship Designs & Modules"
Cohesion: 0.06
Nodes (48): check_wings(), fmt(), role_text(), UnitDb, ARCHETYPES, check_fleets(), db(), design() (+40 more)

### Community 13 - "Editor Panels & Bitmaps"
Cohesion: 0.05
Nodes (46): Act, Bitmap, Build, Check, DeleteAdjacency, DissolveNations, DissolveProvinces, DissolveRegions (+38 more)

### Community 14 - "Script Kind Definitions"
Cohesion: 0.05
Nodes (36): Kind, AgencyUpgrade, AiStrategy, AiStrategyPlan, Autonomy, Bookmark, Character, CountryHistory (+28 more)

### Community 15 - "Script Definition Store"
Cohesion: 0.10
Nodes (19): Body, Bytes, OnDisk, Text, Change, edits_undo_and_save(), is_text(), list_files() (+11 more)

### Community 16 - "Map Editor Core"
Cohesion: 0.08
Nodes (7): SetMapFrame, Editor, MetaEdit, pct(), version(), RenderStyle, Sources

### Community 17 - "raster.rs"
Cohesion: 0.13
Nodes (20): AUTO_LIMIT, bmp_palette_format(), copy_chunk(), copy_rows(), extract_mask(), le_u16(), le_u32(), load() (+12 more)

### Community 18 - "Wizard Field Shapes"
Cohesion: 0.05
Nodes (57): every_block_field_has_a_wizard(), AMOUNT, append(), BUILDINGS, EFFECTS, FLAG, IDEA, insert_at() (+49 more)

### Community 19 - "buildings.rs"
Cohesion: 0.13
Nodes (16): Building, CACHE, Caps, Category, current(), for_game(), game_caps(), of_files() (+8 more)

### Community 20 - "App Shell"
Cohesion: 0.12
Nodes (3): App, Vector, with_ext()

### Community 21 - "welcome.rs"
Cohesion: 0.07
Nodes (27): check_size(), choice_crs(), CHOICES, crs_choice(), Created, default_file(), Action, Created (+19 more)

### Community 22 - "terrain_ui.rs"
Cohesion: 0.22
Nodes (11): limit(), Counts, five(), from(), rules_preview_the_build_terrain(), swatch(), terrain_colour(), terrain_combo() (+3 more)

### Community 23 - "README Concepts"
Cohesion: 0.06
Nodes (49): Air Page (plane designer and air wings), Ambient Objects (3D models on map), Architecture (module table), Army Page (order of battle), Building Caps and Slots, Content Check, Content Import / Export, Content Packages (+41 more)

### Community 24 - "Crs"
Cohesion: 0.07
Nodes (23): cache_path(), draw_attribution(), Entry, Failed, Pending, Ready, fetch(), IN_FLIGHT (+15 more)

### Community 25 - "import/mod.rs"
Cohesion: 0.07
Nodes (41): pick_picture(), drawn_meshes(), floats(), GlowFrom, File, Model, None, is_collision() (+33 more)

### Community 26 - "Content Tools Page"
Cohesion: 0.11
Nodes (42): chain_has(), chain_ui(), changes_page(), ChangesState, compat_page(), CompatState, diff_lines(), event_graph() (+34 more)

### Community 27 - "Division Designer"
Cohesion: 0.11
Nodes (40): Act, Clear, Fill, Put, Remove, apply(), brief_support(), card() (+32 more)

### Community 28 - "Wizard Forms UI"
Cohesion: 0.09
Nodes (40): a_form_is_read_from_the_definition_and_written_back(), add_button(), add_line(), base_ids(), battalion_page(), CHARS, choose(), country_techs() (+32 more)

### Community 29 - "apply_wizard"
Cohesion: 0.40
Nodes (9): a_value_becomes_a_block_and_lists_are_replaced(), apply_wizard(), field(), key(), store(), target(), the_code_tab_gets_it_at_its_cursor(), with_cx() (+1 more)

### Community 30 - "3D Math"
Cohesion: 0.08
Nodes (13): Affine, .IDENTITY, .ZERO, close(), Quat, .IDENTITY, transforms(), Bone (+5 more)

### Community 31 - "kinds.rs"
Cohesion: 0.13
Nodes (24): Def, default_file(), defs_of(), Entry, Field, File, Keyed, file_skeleton() (+16 more)

### Community 32 - "Document & Bitmaps"
Cohesion: 0.09
Nodes (11): Doc, MAX_UNDO, opt_ptr_eq(), PixelWriter, sealed_per_province(), Step, Txn, compute_stats() (+3 more)

### Community 33 - "Mod Build Pipeline"
Cohesion: 0.07
Nodes (35): f(), ModMeta, ambient_objects(), ambient_without_frame(), auto_category(), auto_manpower(), build_into(), CATEGORY_SLOTS (+27 more)

### Community 34 - "src/zip.rs"
Cohesion: 0.11
Nodes (11): mod_name(), civil_from_days(), CENTRAL, DEFLATED, dos_now(), END, FLAG_UTF8, LOCAL (+3 more)

### Community 35 - "Supply UI"
Cohesion: 0.08
Nodes (16): Railway, at_point(), MAX_PORT_LEVEL, MAX_RAIL_LEVEL, Deferred, Editor, Pick, PICK (+8 more)

### Community 36 - "Model Catalog"
Cohesion: 0.10
Nodes (26): AnimDef, AttachDef, Catalog, definitions_clones_and_files(), dlc_name(), entity_def(), EntityDef, folder_of() (+18 more)

### Community 37 - "from_image.rs"
Cohesion: 0.12
Nodes (18): channel_value(), channels(), Coverage, CovKey, Create, ERR, FromImage, in_shape() (+10 more)

### Community 38 - "Model Import Window"
Cohesion: 0.13
Nodes (10): Done, Editor, ImportUi, options_ui(), PICTURES, preview_ui(), size_label(), entity_name() (+2 more)

### Community 39 - "River Model"
Cohesion: 0.06
Nodes (58): River, RIVER_WIDTHS, RiverPoint, SMALL_RIVER_MAX, a_lake_splits_a_river_into_two_systems(), a_tributary_into_an_inner_bend_stays_valid(), branch_starts_yellow(), check() (+50 more)

### Community 40 - "Map Projection"
Cohesion: 0.16
Nodes (10): apply(), fmt_len(), georef_round_trip(), MAX_PIXELS, Projection, Geo, Plain, transforms_and_sizes() (+2 more)

### Community 41 - "bitmaps.rs"
Cohesion: 0.07
Nodes (38): auto_texture(), BROAD, BROAD_EVERGREEN, COVER_FILE, DEM_FILE, final_texture(), fit_to_sea(), FLAT_M (+30 more)

### Community 42 - "release.yml"
Cohesion: 0.07
Nodes (33): defaults, run, env, CARGO_PROFILE_RELEASE_DEBUG, CARGO_PROFILE_RELEASE_STRIP, CARGO_TERM_COLOR, GH_TOKEN, MACOSX_DEPLOYMENT_TARGET (+25 more)

### Community 43 - "osm.rs"
Cohesion: 0.14
Nodes (18): AdminArea, BoundaryWay, cache_dir(), cache_path(), CACHE_VERSION, CacheFile, CacheFileV1, caches_of_version_1_still_read() (+10 more)

### Community 44 - "content/validate.rs"
Cohesion: 0.07
Nodes (45): Entry, hint_for(), HINTS, log_path(), NOISE, parse(), read(), reads_a_log() (+37 more)

### Community 45 - "models/mod.rs"
Cohesion: 0.12
Nodes (13): ATTACH_DEPTH, Chosen, Loader, Model, picture(), Play, Anim, State (+5 more)

### Community 46 - "limits.rs"
Cohesion: 0.16
Nodes (19): building_level(), CHANGE, COUNT, in_script(), NOT_NEGATIVE, num(), of_field(), of_part() (+11 more)

### Community 47 - "btreemap"
Cohesion: 0.15
Nodes (14): base_files(), Files, Folder, Layers, Memory, idea_tokens(), indexes_memory_sources(), loc_paths() (+6 more)

### Community 48 - "Focus Operations"
Cohesion: 0.13
Nodes (31): add_prereq(), auto_layout(), check(), copy_blocks(), cycles(), f(), find(), find_tree() (+23 more)

### Community 49 - "Game Launcher"
Cohesion: 0.11
Nodes (23): data_home(), descriptors(), ERR, GameInfo, Launcher, launcher_state(), load_order(), mod_folder_and_dlc_load() (+15 more)

### Community 50 - "ui/territory.rs"
Cohesion: 0.13
Nodes (19): effects_move_land(), focus_paths(), mark(), NOT_EFFECTS, path(), REBELS, rewards(), run() (+11 more)

### Community 51 - "Content Import"
Cohesion: 0.14
Nodes (31): apply(), apply_inner(), base_game_ids_get_the_tag_and_history_loses_the_map(), copies_between_nations_and_bundles(), ensure_namespace(), FOLLOW, GER, imports_a_tree_with_what_it_uses() (+23 more)

### Community 52 - "Project"
Cohesion: 0.23
Nodes (11): absolute(), convert(), Meta, meta(), Project, scan(), set_aside(), Stamp (+3 more)

### Community 53 - "layers.rs"
Cohesion: 0.05
Nodes (34): a_hidden_layer_keeps_its_place(), Georef, Known, Raster, Vector, Layer, LayerConfig, LayerData (+26 more)

### Community 54 - "import_ui.rs"
Cohesion: 0.15
Nodes (21): browse(), def_label(), export_page(), import_page(), ImportState, index_of(), IndexRef, Borrowed (+13 more)

### Community 55 - "vanilla.rs"
Cohesion: 0.14
Nodes (24): Checker, ints(), re(), run(), validate(), yml_files(), DDS_FILES, DdsSample (+16 more)

### Community 56 - "Project & Settings"
Cohesion: 0.12
Nodes (19): ago(), bmp_header_size(), bmp_size(), bmp_size_of(), data_dir(), describe(), forget_project(), is_legacy() (+11 more)

### Community 57 - "Cut Tool"
Cohesion: 0.10
Nodes (24): a_wall_cuts_and_blocks(), count(), Cuts, dist(), divide(), Doc, drawing_a_line_cuts(), Editor (+16 more)

### Community 58 - "Map View Drawing"
Cohesion: 0.10
Nodes (11): to_screen(), visible_px(), Placement, TILE, Camera, draw_outline(), draw_raster(), draw_scale_bar() (+3 more)

### Community 59 - "texture_ui.rs"
Cohesion: 0.15
Nodes (14): BuiltHeights, colour_modes_show_the_pixels(), from(), out_dir(), paint_provinces(), paint_stroke(), replace_paint(), save_dialog() (+6 more)

### Community 60 - "img.rs"
Cohesion: 0.12
Nodes (30): heightmap(), bc1_colour(), bc4_alpha(), Bmp, bmp_bytes(), bmp_header(), BmpHeader, dds_info() (+22 more)

### Community 61 - "FieldType"
Cohesion: 0.10
Nodes (29): a(), About, about(), ANY, every_field_is_explained(), every_field_says_what_it_is(), example(), OF_KIND (+21 more)

### Community 62 - "code.rs"
Cohesion: 0.16
Nodes (13): Cache, editor(), highlight(), Highlighter, Lang, Loc, Plain, Script (+5 more)

### Community 63 - "Tag Refactoring"
Cohesion: 0.18
Nodes (25): apply(), apply_tag_rename(), file_plan(), FilePlan, Find, find(), Hit, is_loc() (+17 more)

### Community 64 - "Model Materials"
Cohesion: 0.18
Nodes (24): normal_of(), Texs, textures(), bumps_lean_away_from_the_high_side(), byte(), dds(), dds_has_every_mipmap_and_reads_back(), decode() (+16 more)

### Community 65 - "Sprite Picker"
Cohesion: 0.10
Nodes (24): add_to_tree(), all_sprites(), Cat, All, Decision, Event, Focus, Idea (+16 more)

### Community 66 - "raster_lazy.rs"
Cohesion: 0.16
Nodes (15): blank_like(), blit(), bytes_per_pixel(), Cache, CACHE, Chunk, Decode, Raw8 (+7 more)

### Community 67 - "egui"
Cohesion: 0.13
Nodes (6): Done, max_level(), OPTIONS, Tile, TileKey, TileManager

### Community 68 - "content/army.rs"
Cohesion: 0.09
Nodes (33): army_needs(), army_oob(), army_oobs(), ArmyNeeds, ArmyProblem, check_divisions(), Division, division_names() (+25 more)

### Community 69 - "statemap.rs"
Cohesion: 0.17
Nodes (19): box_of(), button(), colours_of_the_picture(), facts(), fit(), key_of(), map(), MAX_SIDE (+11 more)

### Community 70 - "docs.rs"
Cohesion: 0.18
Nodes (16): body(), Docs, EFFECTS, Entry, example_of(), examples_of_triggers_with_comparisons(), list_after(), Modifier (+8 more)

### Community 71 - "Wizard Roles"
Cohesion: 0.07
Nodes (26): Role, AiWeight, Colour, Effect, EquipmentBonus, Exclusive, Ideas, Modifier (+18 more)

### Community 72 - "K-Means Clustering"
Cohesion: 0.13
Nodes (23): assign(), assign_matches_brute_force(), crookedness(), dist2(), FINE_PX, GRAD, Grid, kmeans() (+15 more)

### Community 73 - "Sprite Files (gfx)"
Cohesion: 0.12
Nodes (14): decode(), find(), find_file(), first_frame(), Found, Gfx, MAX_SIDE, show() (+6 more)

### Community 74 - "hoi4.rs"
Cohesion: 0.18
Nodes (12): colour(), Def, definitions_and_colours(), fix_adjacencies(), Fs, import(), is_date(), localisation() (+4 more)

### Community 75 - "DefKey"
Cohesion: 0.16
Nodes (28): line_of(), DefKey, block_field(), code_tab(), DECISIONS, def_editor(), delete_ui(), duplicate() (+20 more)

### Community 76 - "ui/mod.rs"
Cohesion: 0.05
Nodes (38): BaseJob, contained(), Cx<'a>, defs_in(), ERR, files_page(), FilesState, groups_of() (+30 more)

### Community 77 - "glTF Import"
Cohesion: 0.21
Nodes (17): apply(), base64(), chunks(), col(), Doc, IDENTITY, local(), M4 (+9 more)

### Community 78 - "Stockpile Editor"
Cohesion: 0.14
Nodes (26): Act, Add, Amount, Guard, Remove, add_row(), add_to(), apply() (+18 more)

### Community 79 - "paint_export_import_and_save"
Cohesion: 0.23
Nodes (10): Editor, paint(), paint_export_import_and_save(), water_pixels(), game_palette(), read_grey(), read_texture(), read_bmp() (+2 more)

### Community 80 - "Country Colours & Flags"
Cohesion: 0.13
Nodes (17): ascii_name(), COLOURS, FlagKey, make_tags(), METALS, names(), nation_tags(), PATTERNS (+9 more)

### Community 81 - "TreeState"
Cohesion: 0.18
Nodes (14): canvas(), CanvasRect, copy_shift_ui(), Drag, drawio_ui(), export_step(), minimap(), new_tree_ui() (+6 more)

### Community 82 - "Straits & Adjacencies"
Cohesion: 0.19
Nodes (10): Doc, fix_straits_repairs_any_broken_one(), Heirs, heirs(), map(), recut(), recut_land_keeps_the_strait_on_the_shore(), recut_sea_moves_the_strait_to_the_new_sea() (+2 more)

### Community 83 - "vector.rs"
Cohesion: 0.18
Nodes (11): bbox_of(), LOD_TOL, lods_of(), simplify(), simplify_straight_line(), styles_saved_before_water_still_load(), VArea, VectorData (+3 more)

### Community 85 - "provmap.rs"
Cohesion: 0.14
Nodes (18): colours_of_the_picture(), facts(), key_of(), map(), Marker, MAX_SIDE, MIN_VIEW, Out (+10 more)

### Community 86 - "TerrainTypes"
Cohesion: 0.17
Nodes (7): counting_and_stored_rules(), defaults_are_the_old_rule(), LAND_TERRAIN, LandKind, old(), TerrainRule, TerrainTypes

### Community 87 - "drawio.rs"
Cohesion: 0.19
Nodes (21): attr(), base64(), Box_, clean_label(), cluster(), CLUSTER, columns(), focuses() (+13 more)

### Community 88 - "Level"
Cohesion: 0.04
Nodes (44): Level, Adjacencies, AirZones, .ALL, Inaccessible, Nations, Objects, Provinces (+36 more)

### Community 89 - "ui/territory.rs"
Cohesion: 0.18
Nodes (13): Holdings, CLAIM, CORE, Data, data(), focus_name(), HELD, lists() (+5 more)

### Community 90 - "Wizard Shape Parts"
Cohesion: 0.29
Nodes (17): Words, Lists, add_words(), bonus_page(), Build, colour_page(), kept(), label() (+9 more)

### Community 91 - "Block"
Cohesion: 0.05
Nodes (68): nest_elses(), block_at(), insert_defs(), apply(), Atom, child_indent(), dedent(), edits_touch_only_their_bytes() (+60 more)

### Community 92 - "Model"
Cohesion: 0.31
Nodes (15): add_to_tree(), click(), context_menu(), copy_focuses(), delete(), duplicate(), edit_focuses(), exclusive() (+7 more)

### Community 93 - "Cx"
Cohesion: 0.04
Nodes (130): air_oob(), air_oobs(), Airfield, BBA, bba(), Branch, Bba, Both (+122 more)

### Community 94 - "density.rs"
Cohesion: 0.19
Nodes (11): box_mean(), box_mean_of_constant_is_constant(), box_mean_window(), density(), DensityParams, load_terrain(), rules_first_match_wins(), SEALED (+3 more)

### Community 95 - "Editor"
Cohesion: 0.33
Nodes (3): Editor, freehand_while_held_then_corners(), Screen

### Community 96 - "newproject/mod.rs"
Cohesion: 0.17
Nodes (14): blank_projects(), create(), create_blank(), Fill, Land, Sea, mod_meta(), province() (+6 more)

### Community 97 - "make"
Cohesion: 0.28
Nodes (15): read_dds_bytes(), check_folder(), check_name(), install(), make(), num(), slug(), a_glb_becomes_a_model() (+7 more)

### Community 98 - "V3"
Cohesion: 0.09
Nodes (17): tangents(), V3, v3(), .ZERO, top_icon(), Camera, clip_near(), CVert (+9 more)

### Community 99 - "Localisation"
Cohesion: 0.24
Nodes (14): remove_loc(), Entry, language_of_name(), LANGUAGES, last_quote(), line(), LocFile, names_from_ids() (+6 more)

### Community 100 - "pending.rs"
Cohesion: 0.13
Nodes (20): T, compact_closes_the_gaps(), deleted_ids_stay_taken(), load(), Table<T>, apply_draft(), building_limits_in_the_check(), cores_and_occupation() (+12 more)

### Community 101 - "Water"
Cohesion: 0.23
Nodes (10): Water, .ALL, Canal, Lake, River, RiverArea, default_level_style(), default_water_style() (+2 more)

### Community 102 - "lasso.rs"
Cohesion: 0.16
Nodes (14): CLOSE, count(), Doc, from(), inside(), LINE, loops_hold_the_pixel_centres_inside(), map() (+6 more)

### Community 103 - "path"
Cohesion: 0.18
Nodes (8): BuildJob, BUILDS, FAILED, OK, RUNNING, start(), build(), Dirs

### Community 104 - "Cover"
Cohesion: 0.15
Nodes (11): Cover, .ALL, Any, Bare, BuiltUp, Cropland, Forest, Grassland (+3 more)

### Community 105 - "MapFacts"
Cohesion: 0.31
Nodes (7): AirbaseInfo, GONE, MapFacts, NationInfo, PortInfo, StatePixels, WATER

### Community 106 - "Tool Icon Kinds"
Cohesion: 0.22
Nodes (7): IconKind, Event, Focus, Idea, Portrait, IconState, make_icon()

### Community 107 - "Tool Selector"
Cohesion: 0.17
Nodes (12): Tool, .ALL, Changes, Compat, Events, Find, Gallery, IconMaker (+4 more)

### Community 108 - "editor/validate.rs"
Cohesion: 0.23
Nodes (10): category_of(), crossings(), Issue, on_coast(), parts_per_province(), Severity, Error, Warning (+2 more)

### Community 109 - "content/build.rs"
Cohesion: 0.22
Nodes (16): a_package_for_no_nation_is_an_error(), copies_merges_and_renames(), copy_into(), dirs(), free_name(), history_tag(), history_tags(), ids_follow_the_games_numbering() (+8 more)

### Community 110 - "app.rs"
Cohesion: 0.07
Nodes (28): georef_ui(), JobDone, JobOutput, Raster, layer_properties(), LayerAction, Lower, OneToOne (+20 more)

### Community 111 - "bundle.rs"
Cohesion: 0.14
Nodes (15): blank(), convert_old_projects(), create_open_save(), EXT, LEGACY_FILES, MAP, SETTINGS, SKIP (+7 more)

### Community 112 - "Progress"
Cohesion: 0.36
Nodes (4): decode_parallel(), load_raw8_tiff(), load_tiff(), Raw8Layout

### Community 113 - "extract"
Cohesion: 0.21
Nodes (13): areas_in_square_metres(), assemble_water(), box_m2(), extract(), min_m2(), parts_of(), ring_m2(), rivers_and_lakes_of_the_real_extract() (+5 more)

### Community 115 - "ops.rs"
Cohesion: 0.11
Nodes (21): bad_blocks(), clean_clusters(), clean_clusters_joins_stray_parts(), crossing_between_removed_and_land_is_fixed(), crossings_never_change_sea(), direction(), directions(), GenParams (+13 more)

### Community 116 - "util.rs"
Cohesion: 0.14
Nodes (6): read_blobs(), normalize(), Progress, relative_paths(), relative_to(), release_freed_memory()

### Community 117 - "editor/mod.rs"
Cohesion: 0.05
Nodes (41): AdjacencyPoints, ZoomProvince, adjacency_props(), border_pick_radius(), BorderLines, BorderStroke, BUILDINGS, CATEGORIES (+33 more)

### Community 118 - "Entry"
Cohesion: 0.27
Nodes (7): Entry, Reader, Reader<R>, round_trip(), u16_at(), u32_at(), unpack()

### Community 121 - "super"
Cohesion: 0.09
Nodes (27): Anim, bend_anim(), samples_and_poses(), Track, strs(), two_bone_mesh(), is_cutout(), Node (+19 more)

### Community 122 - "Index"
Cohesion: 0.31
Nodes (4): locate(), source_of(), Index, SDef

### Community 123 - "editor/render.rs"
Cohesion: 0.23
Nodes (8): hsv(), id_colour(), PixelFill, ramp(), render(), shade(), AUTO, TileJob

### Community 124 - "Writer<W>"
Cohesion: 0.28
Nodes (5): W, pack(), Packed, Writer, Writer<W>

### Community 125 - "Loop"
Cohesion: 0.23
Nodes (3): dist(), Loop, strokes_and_corners()

### Community 129 - "Raster"
Cohesion: 0.26
Nodes (5): big_tiff(), conservative_reads_match_full(), load_as(), Raster, tile_downsampling_averages()

### Community 130 - "Pixels"
Cohesion: 0.40
Nodes (9): indexed_or_gray(), load_with_image_crate(), Pixels, Gray16, Gray8, GrayF32, Indexed8, Rgb8 (+1 more)

### Community 131 - "obj.rs"
Cohesion: 0.26
Nodes (11): find_picture(), SrcMat, Corner, faces_materials_and_maps(), floats(), index(), map_file(), map_options() (+3 more)

### Community 132 - "Rng"
Cohesion: 0.31
Nodes (7): colours_differ_from_neighbours(), flag_rgb(), hsv_to_rgb(), nation_colours(), Rng, rng_choose_distinct(), to_lab()

### Community 133 - "catalog"
Cohesion: 0.23
Nodes (11): catalog(), CondFor, If, Modifier, Part, Pick, Doc, Item (+3 more)

### Community 134 - "Colormap"
Cohesion: 0.25
Nodes (6): Colormap, .ALL, colormap_endpoints(), Gray, Rainbow, Terrain

### Community 135 - "ambient.rs"
Cohesion: 0.35
Nodes (11): Ambient, blocks_and_made_entities(), Built, fmt(), game_rotation(), ident(), Key, obj() (+3 more)

### Community 136 - "Tab"
Cohesion: 0.40
Nodes (5): Tab, Code, Form, Loc, Uses

### Community 142 - "Assembler"
Cohesion: 0.29
Nodes (5): Assembler, F32, U16, U8, decode_rle8()

### Community 143 - "main.rs"
Cohesion: 0.30
Nodes (11): cli_build_mod(), cli_convert(), cli_export_geojson(), cli_extract(), cli_import_map(), cli_import_model(), cli_info(), cli_validate_mod() (+3 more)

### Community 144 - "Filter"
Cohesion: 0.24
Nodes (10): box_resize_averages(), clip8(), coeffs(), Filter, Bilinear, Box, Lanczos, fixed() (+2 more)

### Community 145 - "ModEntry"
Cohesion: 0.33
Nodes (5): Origin, Local, ModHelper, Paradox, Steam

### Community 146 - "Mode"
Cohesion: 0.29
Nodes (6): Mode, Add, Exclusive, Link, Pan, Select

### Community 149 - "PixelValue"
Cohesion: 0.25
Nodes (6): PixelValue, Gray, Index, NoData, Rgb, Rgba

### Community 158 - "default_game_dir"
Cohesion: 0.50
Nodes (4): the_catalog_is_in_the_games_documentation(), default_game_dir(), default_mods_dir(), home()

### Community 167 - "Pics"
Cohesion: 0.29
Nodes (7): Pics, All, Event, Focus, Idea, pics_of(), Portrait

### Community 175 - "context_as"
Cohesion: 0.29
Nodes (4): clean(), descriptor_fields(), KNOWN_TAGS, REPLACE_PATHS

### Community 184 - "Channel"
Cohesion: 0.25
Nodes (7): Channel, .ALL, Alpha, Blue, Brightness, Green, Red

### Community 200 - ".terrain_result"
Cohesion: 0.39
Nodes (3): land_counts(), Editor, TerrainResult

### Community 201 - "BitmapAct"
Cohesion: 0.25
Nodes (8): BitmapAct, ClearPaint, DropHeights, ExportHeights, ExportTexture, FillSelection, ImportHeights, ImportTexture

### Community 202 - "Origin"
Cohesion: 0.29
Nodes (5): Whose, All, Dlc, Game, Mod

### Community 203 - "result"
Cohesion: 0.29
Nodes (4): export_bundle(), of_bundle(), read(), write()

### Community 205 - "rail.rs"
Cohesion: 0.47
Nodes (5): chains(), NONE, rail_chains(), spanning_tree(), tree_takes_cheapest()

### Community 206 - "State"
Cohesion: 0.40
Nodes (5): State, Available, Completed, Hidden, Locked

### Community 207 - "Origin"
Cohesion: 0.40
Nodes (5): Origin, Base, Bundle, Folder, Mod

### Community 208 - "water_of"
Cohesion: 0.67
Nodes (3): tags(), water_of(), what_is_water()

## Knowledge Gaps
- **475 isolated node(s):** `Provinces`, `States`, `Nations`, `AirZones`, `SeaZones` (+470 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1110 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **65 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Id` connect `Editor Map Ops` to `Navy Content UI`, `Id`, `ui/army.rs`, `editor/tests.rs`, `Supply Model`, `Editor Panels & Bitmaps`, `Map Editor Core`, `terrain_ui.rs`, `Wizard Forms UI`, `Document & Bitmaps`, `Mod Build Pipeline`, `Supply UI`, `from_image.rs`, `Game Launcher`, `Cut Tool`, `Map View Drawing`, `texture_ui.rs`, `code.rs`, `statemap.rs`, `.terrain_result`, `hoi4.rs`, `DefKey`, `paint_export_import_and_save`, `Country Colours & Flags`, `Straits & Adjacencies`, `provmap.rs`, `Wizard Shape Parts`, `pending.rs`, `lasso.rs`, `MapFacts`, `editor/validate.rs`, `content/build.rs`, `ops.rs`, `editor/mod.rs`?**
  _High betweenness centrality (0.065) - this node is a cross-community bridge._
- **Are the 9 inferred relationships involving `Cx` (e.g. with `Docs` and `bonus_page()`) actually correct?**
  _`Cx` has 9 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Provinces`, `States`, `Nations` to the rest of the system?**
  _475 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Editor Map Ops` be split into smaller, more focused modules?**
  _Cohesion score 0.10064935064935066 - nodes in this community are weakly interconnected._
- **Why does `Cx` connect `Cx` to `Navy Content UI`, `ui/army.rs`, `catalog`, `tree.rs`, `Script Definition Store`, `Content Tools Page`, `Division Designer`, `Wizard Forms UI`, `apply_wizard`, `content/validate.rs`, `Focus Operations`, `Content Import`, `import_ui.rs`, `FieldType`, `Tag Refactoring`, `Sprite Picker`, `statemap.rs`, `docs.rs`, `Sprite Files (gfx)`, `DefKey`, `ui/mod.rs`, `Stockpile Editor`, `TreeState`, `provmap.rs`, `drawio.rs`, `ui/territory.rs`, `Wizard Shape Parts`, `Block`, `Model`, `MapFacts`?**
  _High betweenness centrality (0.053) - this node is a cross-community bridge._
- **Are the 16 inferred relationships involving `Id` (e.g. with `commit_pct()` and `editor()`) actually correct?**
  _`Id` has 16 INFERRED edges - model-reasoned connections that need verification._
- **Should `geo.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.04924102184376157 - nodes in this community are weakly interconnected._