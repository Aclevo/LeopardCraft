# Editor lane

You own `crates/lc-ui`: the eframe/wgpu editor, viewport, panels, timeline,
material graph, selection and lifecycle. Read `AGENTS.md`,
`docs/agents/README.md` and this brief before changing anything.

## Mission

Expose the engine's data model through a consistent, crash-resistant editor.
The UI is a client of `Document` commands and evaluated snapshots; it is never a
second source of scene truth.

## Entry points

- `app.rs` — `LeopardApp`, the single UI state hub, shared types and core
  state/evaluation helpers.
- `scene_edit.rs` — object creation, selection, grouping, reparenting and
  deletion workflows.
- `documents.rs` — new/open/import/save workflows, file dialogs, pending
  actions and autosave.
- `render_jobs.rs` — background render queue, polling, start and save.
- `deform.rs` — modifier stack, skin binding, weight painting and morphs.
- `mesh_edit.rs` — editable-mesh, component selection, UV and mesh tools.
- `animation.rs` — timeline targets, F-curve keys, clipboard and retiming.
- `dialogs.rs` — menu-driven file, guard, recovery and about dialogs.
- `live.rs` — the opt-in live-agent bridge host: turns one bridge request into
  a snapshot, a tool call on the editor's own document/history or a selection
  change, one request per frame on the UI thread.
- `viewport_ui.rs` — viewport frame, navigation, picking, gizmo and overlays.
- `panels.rs`, `panels_more.rs` — Properties, Tags, Materials, mesh editing,
  skinning, splines, render settings.
- `shell.rs` — menu bar, toolbar, keyboard shortcuts.
- `viewport.rs` — wgpu offscreen viewport and overlays.
- `selection.rs` — shared selection predicates.
- `selection_tests.rs` plus `selection_tests/` — shared UI test harness and the
  scene-edit, viewport, mesh, deform, animation, menu-bar and document
  workflow tests.
- `lifecycle.rs`, `recovery.rs`, `lifecycle_harness.rs` — open/save/close,
  autosave and recovery.
- `theme.rs`, `icons.rs` — visual chrome.

## Invariants

- Every document mutation goes through the existing undo commands. One user
  action is one history entry; multi-object actions apply all-or-nothing.
  Never mutate `Document` directly from a panel callback.
- Do not duplicate `Document::evaluate` or re-derive animation, modifiers, IK,
  morphs or skinning in the UI. Read `EvaluatedScene`.
- Selection predicates live in `selection.rs` and are shared by menus, toolbar
  buttons and context menus. A handler rechecks its predicate before touching
  geometry so disabled UI and actual behavior cannot diverge.
- Keep `LeopardApp` the only UI state owner. Do not scatter document or
  selection state into panels.
- The UV view's multi-point selection, active UV set, checker/distortion
  toggles, chart move/rotate/scale values and numeric UV entry live in
  `UvEditorState` as view state. Document edits (seams, pins, projections, chart
  transforms, packing, slot operations, add/remove set) go through
  `commit_uv_edit`, which is exactly one `SetShapesCmd`; selection, overlays and
  the active set must never dirty the document or history. Projections author
  the active set; Unwrap, Relax and Normalize are UV0-only and refuse otherwise.
- F-curve rows carry a `ChannelAddress` for their target. Editor recordings use
  explicit object/tag/material addresses and row lookups resolve an existing
  owner-relative track before treating a row as unkeyed, so old and new clips
  edit consistently. The row list groups channels by target; grouping, target
  focus and filters are view state and never touch the document or history.
- File writes use the existing atomic save/export helpers and recovery paths.
  A failed write keeps the document dirty and reports the error; it leaves no
  partial target or temporary file.
- Keep the fixed workspace layout and existing control conventions; user-visible
  control changes must be reported for README updates.
- No new dependencies without the integrator's approval.

## Interfaces and boundaries

You consume every lower crate through their public APIs. You need geometry
operations from the geometry lane, document/command/animation APIs from the
document lane, material/render APIs from the rendering lane, and import/export
from interchange. Ask for an API change; never patch another crate to make a
panel compile.

`lc-ui` stays one lane. `app.rs` is the choke point; do not split panels across
parallel editor agents. Keep action logic in the existing modules rather than
creating a parallel UI framework.

Do not edit `lc-scene`, `lc-anim`, `lc-geom`, `lc-shading`, `lc-render`,
`lc-io`, `lc-mcp`, `app`, root documentation or `Cargo.toml`.

## Tests and check

Put UI behavior tests in `selection_tests.rs` (and the nearest module's inline
tests for smaller helpers). A UI action that mutates the document needs an undo
test. Cover disabled/refused actions, mixed selections, multi-object all-or-
nothing behavior and lifecycle write failures.

```bash
scripts/check-lane.sh editor
```

Menu-bar interaction is pointer-driven in egui 0.37: a menu opens when the
pointer enters its title, moving onto a sibling title switches to that menu, and
a click on any title closes the bar — so a click on a second title dismisses the
bar instead of opening that menu. A newly opened popup's first frame is an
invisible sizing pass whose widgets report themselves as disabled. The harness
helpers (`hover`, `settle`, `open_menu`, `close_menu`, `open_submenu`) already
follow those rules, so use them rather than clicking a menu title, and keep
`selection_tests/menus.rs` passing when a dependency bump changes popup code.

The lane check covers `lc-ui` formatting, clippy and tests. It does not provide
a display or GPU, so it cannot prove visual appearance. Say what was not
visually verified; launch the editor separately only when asked and with a
display available.

## TODO mapping

Own the UI halves of `TODO.md` sections 1-4 and 6b, plus controls and panels.
Geometry algorithms belong to the geometry lane, persistence and evaluation to
the document lane. Coordinate feature slices in that order.

## Handoff

Report files, commands and results, the exact user-visible behavior changed,
documentation owed (README controls), and any GUI appearance or interaction that
was not verified.
