# Nanite Swarm TODO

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

## Desktop resolution

- [ ] **P2 - Verify and fix the actual 1920x1080 client area.** Check the default
  window with a fresh profile and no size overrides. The reference is 1280x720. Check for a capture override before changing startup behavior.
  Correct any mismatch while preserving saved choices and smaller viewports.
  Repeat the hidden capture for `settings` at 1920x1080, confirm the PNG
  dimensions and check Settings, gameplay layout and pointer alignment.
