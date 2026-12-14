# `meInter` Architecture Blueprint (v1.0)

> **Status:** Approved  
> **Repository:** `d:\METHA\meRepos\MeAppsProject\meDesign` (`origin: methastrategy/meDesign`)  
> **Brand / Route / File Extension:** **`meInter`** / `/meinter/` / `.meinter`  
> **Stack:** Hybrid Rust (`meinter-core` + `taffy` + `wgpu` + `wasm-bindgen`) + TypeScript / Vite / Tauri v2 / Web PWA

---

## 1. Executive Topology & Data Flow

`meInter` uses a **Command-First, Engine-First** architecture inspired by clean-room Rust design engines (`storytold/figcraft`, `MIT OR Apache-2.0`), tailored for Thai–Latin typography, Obsidian Brass UI, and HTML/CSS/Tailwind export:

```mermaid
flowchart LR
  UI["TypeScript UI Shell (Obsidian Brass)<br/>Layers · Inspector · Tokens · Toolbar"] -->|Typed JSON Command| BUS["Command Bus & History<br/>(Undo / Redo / MCP-Ready)"]
  BUS --> CORE["Rust: meinter-core<br/>Scene Graph · Taffy Auto Layout · Tokens · Codegen"]
  CORE -->|Dirty Rect / Render List| RENDER["Rust: meinter-render (wgpu)<br/>WebGPU / WebGL2 / DX12 / Metal"]
  CORE <-->|".meinter JSON/ZIP"| IO["Storage Seam<br/>Tauri FS (Desktop) / File System Access API (Web PWA)"]
  CORE --> EXPORT["Export Pipeline<br/>SVG · PNG · HTML+CSS · Tailwind"]
```

- **Zero-Drift Dual Target:** The exact same Rust crates (`meinter-core`, `meinter-render`) compile to **WASM (`wasm32-unknown-unknown`)** for both the Web PWA (`meapps.vercel.app/meinter/`) and the Tauri v2 WebView, while `src-tauri` provides native OS file dialogs, hardware file watching, and zero-overhead local saves on Desktop.
- **MCP-Ready from Day 1:** Every user gesture (create, move, resize, set Auto Layout, bind token) dispatches a deterministic `Command` enum serialized as JSON, enabling a Phase 2 `stdio` MCP server without refactoring the engine.

---

## 2. Repository & Cargo Workspace Layout

| Path | Responsibility | Target |
| :--- | :--- | :--- |
| `crates/meinter-core/` | Deep module: `Document`, `Node` arena (`IndexMap`/stable IDs), `taffy` Flexbox layout solver, `TokenRegistry`, `Command` + `UndoStack`, `.meinter` serializer, SVG & HTML/CSS/Tailwind codegen | Native Rust + `wasm32` (`cargo test` pure Rust) |
| `crates/meinter-render/` | `wgpu` 2D scene renderer: SDF rounded rects/ellipses/strokes, instanced quads, grid/snap guides, selection handles, hybrid DOM text overlay for Thai–Latin shaping | `wgpu` (`WebGPU` + `WebGL2` fallback) |
| `crates/meinter-wasm/` | Thin `wasm-bindgen` FFI boundary exposing `dispatch_command(json)`, `get_state_json()`, `compute_layout_json()`, `export_meinter_json()`, `load_meinter_json(json)` | `wasm-pack` → `src/wasm/` |
| `src/` | TypeScript + Vite UI shell (Obsidian Brass chrome, Layers tree, Properties Inspector, Tokens panel, Export drawer, light/dark canvas toggle, keyboard shortcuts, PWA `sw.js`) | Web PWA + Tauri WebView |
| `src-tauri/` | Tauri v2 native shell (kept as independent crate outside root `[workspace]` or excluded cleanly so `tauri build` stays isolated) | Windows / macOS / Linux |

---

## 3. Core Domain Contracts & Seams

### A. Scene Node & `.meinter` Document Schema (`v1`)
- **Format:** `.meinter` (UTF-8 JSON with `"schemaVersion": "1.0"`).
- **Node Types (MVP v1.0):** `Frame`, `Rect`, `Ellipse`, `Text`, `Image`.
- **Layout Model (`taffy`):** Every `Frame` supports `layoutMode: 'free' | 'flex-row' | 'flex-col'`, `gap`, `padding` (`top`, `right`, `bottom`, `left`), `alignItems`, `justifyContent`, `sizing` (`widthMode` / `heightMode`: `'fixed' | 'hug' | 'fill'`).
- **Design Tokens:** Typed variables (`color`, `spacing`, `radius`, `fontSize`) stored in `document.tokens` and referenced via `{ "$token": "color.accent" }`, resolved live by `meinter-core` and emitted as CSS custom properties or Tailwind utilities on export.

### B. Typed Command Bus (`Command` Enum — MCP-Ready)
```rust
#[serde(tag = "type")]
pub enum Command {
    CreateNode { parent_id: Option<NodeId>, node: NodeSpec, index: Option<usize> },
    UpdateProps { node_id: NodeId, patch: NodePatch },
    MoveNodes { node_ids: Vec<NodeId>, dx: f32, dy: f32 },
    ReparentNode { node_id: NodeId, new_parent_id: NodeId, index: Option<usize> },
    DeleteNodes { node_ids: Vec<NodeId> },
    SetToken { key: String, value: TokenValue },
    Undo,
    Redo,
}
```

### C. Thai–Latin Typography Seam
- `wgpu` renders all vector geometry, frames, shadows, selection handles, and images at 60fps.
- **Text Editing & Complex Thai Shaping:** Use a **hybrid text layer** (`IBM Plex Sans Thai` + `Plus Jakarta Sans`, `letter-spacing: 0` for Thai text, synchronized DOM/SVG text overlay at canvas transform) so Thai tone marks, IME input, and copy-paste work 100% natively.

---

## 4. Architecture Decision Records (ADRs)

| ADR | Decision | Rationale |
| :--- | :--- | :--- |
| **ADR-001** | Keep repo `meDesign`, brand as `meInter` (`/meinter/`, `.meinter`) | Zero GitHub migration friction; preserves existing Tauri/CI wiring while cleanly updating user-facing identity |
| **ADR-002** | Clean-room Rust `meinter-core` + `taffy` + `wgpu` over forking `storytold/figcraft` | Full control over Thai typography, Tailwind/HTML export, and TypeScript UI shell integration |
| **ADR-003** | Hybrid `wgpu` Canvas + TypeScript Obsidian Brass Chrome | Matches `meApps` design language, keeps PWA bundle lean, delivers 60fps pan/zoom + native Thai IME |
| **ADR-004** | Command-First JSON Bus (MCP in Phase 2) | Deterministic undo/redo + headless `cargo test` verification today; drop-in MCP server tomorrow |

---

## 5. Phased Implementation Roadmap (MVP v1.0)

1. **Phase 1: Engine & WASM Bootstrap** — Create Cargo workspace (`crates/meinter-core`, `crates/meinter-wasm`), implement `Document`, `Node`, `taffy` Flexbox layout solver, `TokenRegistry`, `Command` + `UndoStack`, `.meinter` JSON v1 round-trip, WASM FFI bridge, and rebrand `meDesign` → `meInter`.
2. **Phase 2: `wgpu` Infinite Canvas & Manipulation** — Build `crates/meinter-render` (`wgpu` SDF shapes, pan/zoom camera, hit-testing, marquee select, resize handles, snap guides, light/dark canvas toggle) + hybrid Thai–Latin text layer.
3. **Phase 3: Obsidian Brass Studio Shell & Tokens** — Layers tree, Properties Inspector, Design Tokens panel, keyboard shortcuts, `.meinter` local Save/Open (Tauri FS + Web File System Access API).
4. **Phase 4: Export Pipeline & `meApps` Launch** — SVG, PNG, HTML+CSS/Tailwind export, register `meInter` (`active`) in `meApps` catalog (`/meinter/` Web PWA + Windows Desktop).
