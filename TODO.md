# Nanite Swarm TODO

## UI Simplification

Use Carriage Run’s Routes screen as a composition reference. Give the current
choice room, show one selection in depth and leave the artwork exposed.
On dense views aim to cut roughly half the default facts and seven in ten
ornaments. Make lighter cuts on sparse views. Preserve the art, palette,
type, atmosphere, focus cues, danger signals and control sizes.

These are design findings from source and selected snapshots in
`docs/verification/`. Treat fit and input risks as checks pending live
reproduction. For each task compare before and after at desktop and minimum
size, including the embedded browser canvas. Try long translated labels and
enlarged text. Verify selection, disclosure, dismissal and recovery by touch
without hover. Reflow before shrinking anything. Leave options alone.

### P1

- [ ] **Surface and bootstrap** (`src/screens/planetary_view.rs`, `src/screens/planetary_view/hud.rs`, `src/screens/planetary_view/hud/top_bar.rs`, `src/screens/planetary_view/hud/top_bar/resource_cards.rs`, `src/screens/planetary_view/hud/build_palette.rs`).
  Implement the active-world and touch-control requirements together. Replace twin
  permanent rails and resource plates with a bottleneck strip and one open
  palette. Defer stable rates to INFO. Keep selected terrain, food or power
  deficit, cost and Build or Cancel clear. Verify compact arrival and map taps
  after closing.

- [ ] **Factory decks** (`src/screens/planetary_view/factory_deck.rs`, `src/screens/planetary_view/hud/inspector_panel.rs`, `src/screens/planetary_view/hud/power_ops_panel.rs`, `src/screens/planetary_view/hud/inspector_panel/recipe_flow.rs`).
  Drop repeated deck banners and graph frames. Keep depth and interrupted flow on
  the factory. Expand recipe math only for the selected building beside power
  controls. Check congestion, collapse and hostile-world recovery.

- [ ] **Research and Seed Ship** (`src/screens/research_view.rs`, `src/screens/research_view/compact/node_info.rs`, `src/screens/seed_ship_view.rs`).
  Use the existing progression task as acceptance criteria. Remove duplicate
  sidebar boxes and defer completed node prose. Pair the next cost and
  prerequisites or missing components with research or departure. Test locked
  branch and ready ship.

- [ ] **Solar map and shipping** (`src/screens/interplanetary_view/solar_map.rs`, `src/screens/interplanetary_view/planet_panel.rs`, `src/screens/interplanetary_view/shipping_panel.rs`, `src/screens/interplanetary_view/shipping_panel/order_editor.rs`, `src/screens/launch_view.rs`).
  Keep Worlds and Shipping separate. Strip idle telemetry borders and close
  freight history during launch. Place destination, hazards, cargo limits and
  total departure cost by confirmation. Check compact route edit and blocked
  launch.

### P2

- [ ] **Menu, guidance and completion** (`src/screens/main_menu.rs`, `src/screens/campaign_complete_view.rs`, `src/screens/records_view.rs`, `src/screens/planetary_view/hud/bottom_bar/help.rs`, `src/screens/toasts.rs`).
  Remove layered notices and ledger surrounds. Move routine milestones to Records.
  Keep New or Continue, active instruction or final colony choice prominent in its
  phase. Test backup recovery and campaign completion.

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Give the active world and bootstrap decision usable space.** Rework
  `src/screens/planetary_view.rs` and its HUD around the selected building/terrain, food or power
  bottleneck, next required action, and explicit Build/Cancel state. Reserve map input space only
  for overlays actually drawn.

- [ ] **P1 — Restore legible resource and touch controls.** Reflow compact top/bottom rails and INFO
  instead of uniformly shrinking them. Keep costs, production deficits, return routes, and visible
  control labels complete with matching hit bounds.

- [ ] **P1 — Focus research and Seed Ship progression.** Keep the next node's prerequisites/cost and
  the active ship's missing components visible, bound long explanations, and hand completed ships
  into the travel flow. Preserve the existing hostile-world power routes and arrival guidance.

- [ ] **P1 — Separate travel decisions from freight editing.** Recompose Solar System world/launch
  views so destination, departure cost, cargo constraints, and confirmation can be inspected
  together; retain the existing compact Worlds/Shipping separation.

- [ ] **P1 — Finish save/settings and completion recovery.** Keep New/Continue primary, isolate save
  deletion behind confirmation, reflow settings labels and directional speed steppers, and
  distinguish Continue Colony from Return to Menu on completion.

- [ ] **P2 — Bound notifications and reopen completed guidance.** Make routine results temporary,
  retain consequential events/history, and avoid repeating the opening lesson on worlds whose rules
  cannot satisfy it.

- [ ] **P2 — Externalize remaining player text.** Extend `PlayerStrings` to cover settings,
  HUD, and feedback. Definition and player-string JSON now load as typed data with source-labelled
  errors; offer a recoverable startup error instead of a panic if an asset cannot be loaded.

- [ ] **P2 — Finish data/engine and renderer/action boundaries.** Move research-node construction
  out of data schemas, and have planetary/settings renderers return intents to the dispatcher rather
  than changing simulation or persistence during drawing.

- [ ] **P2 — Migrate retained suites and remove dead scaffolding.** Add an intentional library seam,
  move policy-eligible tests/helpers out of `src/`, remove unused UI helpers and unjustified
  allowances, and document remaining module responsibilities.

- [ ] **P2 — Verify a complete multi-world campaign locally.** Use agent-driven input for bootstrap,
  research, ship construction, departure, freight, hostile arrival, completion, and save/reload.
  Check dense/large-number states, overlay cancellation, and picking at 1920x1080; fix
  reproduced defects and replace matching captures.

## Desktop resolution and shared Settings

Verified 2026-12-12:

- [x] `window_conf` requests a 1920x1080 window. Toolkit defaults to windowed
  mode and this game exposes its persisted Fullscreen toggle; capture-only
  setup does not change the saved preference.
- [x] The Settings page is the toolkit full-window page. Native fullscreen
  captures at 1920x1080 reviewed the title, Settings, pause menu, and gameplay.
- [x] Compact desktop captures exercised title, Settings, and gameplay with a
  Win32-reported 1280x720 client. The gameplay PNG measured 1280x720; the title
  compact title and Settings PNGs measured 1264x681. Keep that capture caveat.
- [x] Pointer/layout source review: map layout uses `screen_width()` and
  `screen_height()`, while mouse picking reads `mouse_position()` and passes
  those same screen-space coordinates through the matching `HudMetrics` /
  `screen_to_grid` transform. No live pointer-click test was performed.
- [x] The shared toolkit state/tests preserve the title or pause return context
  when Settings is closed; Nanite Swarm uses the shared page on both routes.

Host limitation: a hidden windowed request for a 1920x1080 client was clamped by
Windows to 1904x1022 after three frames (the available 1920x1032 work area cannot
fit the decorated window). The game's default request is correct, but an actual
windowed 1920x1080 client could not be verified here. Do not force fullscreen,
oversize the window, or change desktop settings to work around this; recheck
where a larger work area is available.
