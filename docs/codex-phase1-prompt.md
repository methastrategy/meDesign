You are executing **Phase 1: Engine & WASM Bootstrap** for `meInter` inside `d:\METHA\meRepos\MeAppsProject\meDesign`.

## 1. Read First
Read `docs/meInter-architecture-blueprint.md` in full before making any edits. Also inspect `package.json`, `index.html`, `src/main.ts`, and `src-tauri/tauri.conf.json` to preserve existing workspace conventions and keep `src-tauri` building cleanly.

## 2. Scope of Work (Phase 1 Only)

1. **Rebrand `meDesign` → `meInter` (User-Facing Identity Only — Keep Repo Folder):**
   - Update `package.json` (`"name": "@mecraft/meinter"`), `index.html` (`<title>meInter — ...</title>`), `src-tauri/tauri.conf.json` (`productName: "meInter"`, window title `"meInter"`, identifier if appropriate without breaking capabilities), and user-facing `meDesign` strings in `src/` to `meInter` (`/meinter/`, `.meinter`).
   - Do **not** break `npm run typecheck` or `npm run build`, and do **not** break `src-tauri` compilation.

2. **Root Cargo Workspace (`Cargo.toml`):**
   - Create `Cargo.toml` at repo root with:
     ```toml
     [workspace]
     resolver = "2"
     members = ["crates/meinter-core", "crates/meinter-wasm"]
     exclude = ["src-tauri"]
     ```
   - Keeping `src-tauri` excluded ensures `tauri build` and `cargo test` in the workspace don't conflict.

3. **Implement `crates/meinter-core` (Deep Module, Pure Rust):**
   - Dependencies: `serde`, `serde_json`, `taffy` (latest 0.7/0.6 compatible), `indexmap` (or `BTreeMap` for deterministic ordering), `thiserror`.
   - Implement clean, well-tested modules:
     - `model.rs`: `Document` (`schemaVersion: "1.0"`, `root_id`, `nodes`, `tokens`), `NodeId` (string/UUID or deterministic ID), `NodeKind` (`Frame`, `Rect`, `Ellipse`, `Text`, `Image`), `Node`, `LayoutMode` (`Free`, `FlexRow`, `FlexCol`), `SizingMode` (`Fixed`, `Hug`, `Fill`), `Padding`, `AlignItems`, `JustifyContent`, `Fill` / `Stroke` / `Radius` supporting literal values or `{ "$token": "key" }` token references, `TextProps` (`content`, `font_family`, `font_size`, `font_weight`, `line_height`).
     - `tokens.rs`: `TokenRegistry` (`color`, `spacing`, `radius`, `fontSize`) with live token resolution helpers.
     - `layout.rs`: `taffy`-backed layout solver (`compute_layout(&Document) -> HashMap<NodeId, ComputedRect>`) supporting `Free` (x/y/w/h) and `FlexRow` / `FlexCol` (`gap`, `padding`, `align_items`, `justify_content`, `Fixed`/`Hug`/`Fill`) recursively across nested frames.
     - `command.rs`: Typed `Command` enum (`CreateNode`, `UpdateProps`, `MoveNodes`, `ReparentNode`, `DeleteNodes`, `SetToken`, `Undo`, `Redo`) and deterministic `Engine` with `UndoStack` / `RedoStack`.
     - `codec.rs`: `.meinter` JSON v1 serializer/deserializer (`to_json`, `from_json`) validating `schemaVersion` and structural invariants.
   - Write thorough unit tests (`cargo test -p meinter-core`) covering: node creation, `taffy` flex-row & flex-col layout math (gap + padding + fill sizing), token resolution, multi-step undo/redo, reparenting/deletion, and `.meinter` JSON round-trip.

4. **Implement `crates/meinter-wasm` + TS Bridge:**
   - Thin `wasm-bindgen` crate (`crate-type = ["cdylib", "rlib"]`) exposing `MeInterEngine`:
     - `new()`
     - `dispatch_command(command_json: &str) -> Result<String, JsValue>`
     - `get_state_json() -> String`
     - `compute_layout_json() -> Result<String, JsValue>`
     - `export_meinter_json() -> Result<String, JsValue>`
     - `load_meinter_json(json: &str) -> Result<(), JsValue>`
   - Check if `wasm32-unknown-unknown` target and `wasm-pack` are available (or can be installed via `rustup target add wasm32-unknown-unknown` / `cargo install wasm-pack` if needed and network allows).
     - If `wasm-pack` builds cleanly, output into `src/wasm/` and add a typed TypeScript wrapper `src/engine/wasm-bridge.ts` (keeping `npm run typecheck` and `npm run build` green).
     - If `wasm-pack` cannot be installed or fails due to sandbox/network limits, verify `cargo check -p meinter-wasm` (and `cargo check --target wasm32-unknown-unknown -p meinter-wasm` if target is available), add the typed `src/engine/meinter-types.ts` contract matching the Rust `Command` / `Document` schema, and record the exact blocker under `## BLOCKERS`.

## 3. Verification Requirements (Run All Before Finishing)
Run and record exact output for:
1. `cargo test -p meinter-core`
2. `cargo check -p meinter-wasm` (and `wasm-pack build` / `wasm32` check if available)
3. `npm run typecheck`
4. `npm run build`
5. `git status -s`

Do NOT fabricate any passing output. Do NOT modify any repo outside `d:\METHA\meRepos\MeAppsProject\meDesign`.

## 4. Mandatory Final Output Format (For AGY Handoff)
Your final response MUST end with these exact Markdown headings so AGY can parse and verify your work immediately:

```markdown
## STATUS
SUCCESS | PARTIAL | BLOCKED

## SUMMARY
Concise bullet points of what was implemented and rebranded.

## FILES_CHANGED
List of created/modified files.

## VERIFICATION_LOG
Exact commands run and verbatim pass/fail counts.

## BLOCKERS
None (or exact error/missing tool details).

## NEXT_STEP_FOR_AGY
Exact recommendation for AGY verification and Phase 2 readiness.
```
