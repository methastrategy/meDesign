import type { StudioShell } from '@mecraft/studio-shell';
import {
  MeInterCamera,
  MeInterWasmBridge,
  type MeInterRenderer,
} from '../engine/wasm-bridge.js';
import type {
  CanvasTheme,
  Command,
  ComputedLayout,
  ComputedRect,
  Document as SceneDocument,
  NodeId,
  NodeKind,
  NodeSpec,
  ResizeHandle,
  SnapGuide,
} from '../engine/meinter-types.js';
import { seedStarter, textProps } from './starter.js';
import { TextLayer } from './text-layer.js';
import './canvas.css';

export type CanvasTool = 'select' | 'frame' | 'rect' | 'ellipse' | 'text';

export interface CanvasSnapshot {
  doc: SceneDocument;
  layout: ComputedLayout;
  selection: NodeId[];
  dirty: boolean;
  fileName: string | null;
}

const EMPTY_MEINTER_DOC = JSON.stringify({
  schemaVersion: '1.0',
  rootId: 'root',
  nodes: {
    root: {
      id: 'root',
      kind: 'Frame',
      name: 'Canvas',
      x: 0,
      y: 0,
      width: 1440,
      height: 900,
      layoutMode: 'free',
      gap: 0,
      padding: { top: 0, right: 0, bottom: 0, left: 0 },
      alignItems: 'start',
      justifyContent: 'start',
      sizing: { widthMode: 'fixed', heightMode: 'fixed' },
      fill: null,
      stroke: null,
      radius: null,
      text: null,
      children: [],
    },
  },
  tokens: {
    color: { brass: '#d6aa62', surface: '#20201f', cream: '#faf2df' },
    spacing: { sm: 8, md: 16, lg: 24 },
    radius: { sm: 8, md: 14 },
    fontSize: { body: 16, heading: 36 },
  },
});

type DragInteraction =
  | { kind: 'pan'; startX: number; startY: number; lastX: number; lastY: number }
  | { kind: 'marquee'; startWorldX: number; startWorldY: number; rect: ComputedRect }
  | {
      kind: 'move';
      ids: NodeId[];
      startWorldX: number;
      startWorldY: number;
      baseRect: ComputedRect;
      dx: number;
      dy: number;
      moved: boolean;
    }
  | {
      kind: 'resize';
      id: NodeId;
      handle: ResizeHandle;
      startWorldX: number;
      startWorldY: number;
      rect: ComputedRect;
      moved: boolean;
    }
  | {
      kind: 'create';
      tool: Exclude<CanvasTool, 'select'>;
      startWorldX: number;
      startWorldY: number;
      rect: ComputedRect;
    };

const TOOL_HINTS: Record<CanvasTool, string> = {
  select: 'Click or drag to select · Space+Drag to pan · Ctrl+Wheel to zoom · Double-click text to edit',
  frame: 'Click or drag on canvas to create a Frame',
  rect: 'Click or drag on canvas to create a Rectangle',
  ellipse: 'Click or drag on canvas to create an Ellipse',
  text: 'Click on canvas to place Thai/Latin Text',
};

const HANDLE_CURSORS: Record<ResizeHandle, string> = {
  NW: 'nwse-resize',
  SE: 'nwse-resize',
  NE: 'nesw-resize',
  SW: 'nesw-resize',
  N: 'ns-resize',
  S: 'ns-resize',
  E: 'ew-resize',
  W: 'ew-resize',
};

export class CanvasController {
  readonly element = document.createElement('div');
  readonly #viewport = document.createElement('div');
  readonly #canvas = document.createElement('canvas');
  readonly #textLayer = new TextLayer();
  readonly #messageEl = document.createElement('p');
  readonly #hintEl = document.createElement('span');
  readonly #themeBtn = document.createElement('button');
  readonly #zoomBtn = document.createElement('button');

  #shell?: StudioShell;
  #bridge?: MeInterWasmBridge;
  #camera?: MeInterCamera;
  #renderer?: MeInterRenderer;
  #doc?: SceneDocument;
  #layout?: ComputedLayout;
  #previewLayout?: ComputedLayout;

  #theme: CanvasTheme = 'dark';
  #tool: CanvasTool = 'select';
  #selection: NodeId[] = [];
  #guides: SnapGuide[] = [];
  #marquee: ComputedRect | null = null;
  #drag?: DragInteraction;
  #spaceHeld = false;
  #rafId = 0;
  #dirty = false;
  #dirtyDoc = false;
  #fileName: string | null = null;
  #listeners = new Set<(snapshot: CanvasSnapshot) => void>();
  #resizeObserver?: ResizeObserver;
  #nextIdCounter = 1;

  constructor() {
    this.element.className = 'meinter-canvas';
    this.element.dataset.theme = this.#theme;

    this.#viewport.className = 'meinter-viewport';
    this.#viewport.tabIndex = 0;
    this.#viewport.append(this.#canvas, this.#textLayer.element);

    this.#messageEl.className = 'meinter-canvas-message';
    this.#messageEl.hidden = true;

    const toolbar = document.createElement('div');
    toolbar.className = 'meinter-canvas-toolbar';

    this.#hintEl.className = 'meinter-tool-hint';
    this.#hintEl.textContent = TOOL_HINTS.select;

    this.#themeBtn.type = 'button';
    this.#themeBtn.textContent = 'Dark';
    this.#themeBtn.setAttribute('aria-label', 'Toggle canvas background theme');
    this.#themeBtn.setAttribute('aria-pressed', 'false');
    this.#themeBtn.addEventListener('click', () => this.toggleTheme());

    this.#zoomBtn.type = 'button';
    this.#zoomBtn.textContent = '100%';
    this.#zoomBtn.setAttribute('aria-label', 'Reset canvas zoom');
    this.#zoomBtn.addEventListener('click', () => this.resetView());

    toolbar.append(this.#hintEl, this.#themeBtn, this.#zoomBtn);
    this.element.append(this.#viewport, this.#messageEl, toolbar);

    this.bindEvents();
  }

  async connect(shell: StudioShell): Promise<void> {
    this.#shell = shell;
    try {
      const bridge = await MeInterWasmBridge.create();
      this.#bridge = bridge;
      seedStarter(bridge);
      this.#doc = bridge.getState();
      this.#layout = bridge.computeLayout();
      this.#camera = bridge.createCamera();
      this.centerOnStarter();

      try {
        this.#renderer = await bridge.createRenderer(this.#canvas);
        this.element.dataset.renderer = this.#renderer.backend;
        this.#messageEl.hidden = true;
      } catch (renderError) {
        this.element.dataset.renderer = 'offline';
        const reason = renderError instanceof Error ? renderError.message : String(renderError);
        this.showMessage(`Canvas GPU renderer unavailable (${reason}). Hybrid text layer & engine remain active.`);
      }

      this.syncCanvasSize();
      this.#resizeObserver = new ResizeObserver(() => this.syncCanvasSize());
      this.#resizeObserver.observe(this.#viewport);

      this.updateShellState();
      this.scheduleRender();
      this.notifyListeners();
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      this.showMessage(`Failed to initialize meInter WASM engine: ${message}`);
    }
  }

  subscribe(listener: (snapshot: CanvasSnapshot) => void): () => void {
    this.#listeners.add(listener);
    const snapshot = this.getSnapshot();
    if (snapshot) listener(snapshot);
    return () => {
      this.#listeners.delete(listener);
    };
  }

  getSnapshot(): CanvasSnapshot | undefined {
    if (!this.#doc || !this.#layout) return undefined;
    return {
      doc: this.#doc,
      layout: this.#layout,
      selection: [...this.#selection],
      dirty: this.#dirtyDoc,
      fileName: this.#fileName,
    };
  }

  dispatch(command: Command): void {
    this.commitCommand(command);
  }

  selectNodes(ids: NodeId[]): void {
    if (!this.#doc) return;
    const valid = ids.filter((id) => id !== this.#doc!.rootId && Boolean(this.#doc!.nodes[id]));
    this.#selection = valid;
    this.updateShellState();
    this.scheduleRender();
    this.notifyListeners();
  }

  exportDocumentJson(): string {
    if (!this.#bridge) throw new Error('Canvas engine is not initialized yet.');
    return this.#bridge.exportMeInter();
  }

  exportSvg(): string {
    if (!this.#bridge) throw new Error('Canvas engine is not initialized yet.');
    return this.#bridge.exportSvg();
  }

  exportHtmlCss(): string {
    if (!this.#bridge) throw new Error('Canvas engine is not initialized yet.');
    return this.#bridge.exportHtmlCss();
  }

  exportTailwind(): string {
    if (!this.#bridge) throw new Error('Canvas engine is not initialized yet.');
    return this.#bridge.exportTailwind();
  }

  loadDocumentJson(json: string, fileName?: string | null): void {
    if (!this.#bridge) throw new Error('Canvas engine is not initialized yet.');
    this.#bridge.loadMeInter(json);
    this.#bridge.clearPreview();
    this.#previewLayout = undefined;
    this.#doc = this.#bridge.getState();
    this.#layout = this.#bridge.computeLayout();
    this.#selection = [];
    this.#guides = [];
    this.#marquee = null;
    this.#dirtyDoc = false;
    this.#fileName = fileName ?? null;
    this.#camera?.reset();
    this.centerOnDocument();
    this.updateShellState();
    this.scheduleRender();
    this.notifyListeners();
  }

  newDocument(): void {
    this.loadDocumentJson(EMPTY_MEINTER_DOC, null);
  }

  markSaved(fileName?: string | null): void {
    this.#dirtyDoc = false;
    if (fileName !== undefined) this.#fileName = fileName;
    this.updateShellState();
    this.notifyListeners();
  }

  chooseTool(tool: CanvasTool): void {
    this.#tool = tool;
    this.#hintEl.textContent = TOOL_HINTS[tool];
    this.#viewport.style.cursor = tool === 'select' ? 'default' : 'crosshair';
    this.syncToolButtons();
  }

  toggleTheme(): void {
    this.#theme = this.#theme === 'dark' ? 'light' : 'dark';
    this.element.dataset.theme = this.#theme;
    this.#themeBtn.textContent = this.#theme === 'dark' ? 'Dark' : 'Light';
    this.#themeBtn.setAttribute('aria-pressed', String(this.#theme === 'light'));
    this.scheduleRender();
  }

  resetView(): void {
    if (!this.#camera) return;
    this.#camera.reset();
    this.centerOnStarter();
    this.updateZoomLabel();
    this.scheduleRender();
  }

  toggleAutoLayout(): void {
    if (!this.#bridge || !this.#doc || this.#selection.length !== 1) return;
    const node = this.#doc.nodes[this.#selection[0]];
    if (!node || node.kind !== 'Frame') return;
    const nextMode = node.layoutMode === 'free' ? 'flex-row' : 'free';
    this.commitCommand({
      type: 'UpdateProps',
      node_id: node.id,
      patch: { layoutMode: nextMode, gap: 16 },
    });
  }

  dispose(): void {
    if (this.#rafId) cancelAnimationFrame(this.#rafId);
    this.#resizeObserver?.disconnect();
    this.#renderer?.dispose();
    this.#bridge?.dispose();
  }

  private centerOnStarter(): void {
    this.centerOnDocument();
  }

  private centerOnDocument(): void {
    if (!this.#camera || !this.#layout || !this.#doc) return;
    const rect = this.#viewport.getBoundingClientRect();
    const width = rect.width || 960;
    const height = rect.height || 640;
    const targetId = this.#layout['specimen']
      ? 'specimen'
      : this.#doc.nodes[this.#doc.rootId]?.children[0];
    const targetRect = targetId ? this.#layout[targetId] : undefined;
    if (targetRect) {
      const panX = Math.round((width - targetRect.width) / 2 - targetRect.x);
      const panY = Math.round((height - targetRect.height) / 2 - targetRect.y);
      this.#camera.pan(panX - this.#camera.state.panX, panY - this.#camera.state.panY);
    }
    this.updateZoomLabel();
  }

  private syncCanvasSize(): void {
    const rect = this.#viewport.getBoundingClientRect();
    const dpr = window.devicePixelRatio || 1;
    const width = Math.max(1, Math.floor(rect.width));
    const height = Math.max(1, Math.floor(rect.height));
    this.#canvas.width = Math.max(1, Math.floor(width * dpr));
    this.#canvas.height = Math.max(1, Math.floor(height * dpr));
    this.#renderer?.resize(width, height, dpr);
    this.scheduleRender();
  }

  private scheduleRender(): void {
    this.#dirty = true;
    if (this.#rafId) return;
    this.#rafId = requestAnimationFrame(() => {
      this.#rafId = 0;
      if (!this.#dirty) return;
      this.#dirty = false;
      this.renderFrame();
    });
  }

  private renderFrame(): void {
    if (!this.#camera || !this.#doc || !this.#layout) return;
    const activeLayout = this.#previewLayout ?? this.#layout;
    this.#renderer?.render({
      camera: this.#camera.state,
      theme: this.#theme,
      selection: this.#selection,
      showHandles: this.#selection.length === 1 && this.#drag?.kind !== 'pan' && !this.#spaceHeld,
      marquee: this.#marquee,
      guides: this.#guides,
    });
    this.#textLayer.frame(this.#doc, activeLayout, this.#camera.state);
  }

  private commitCommand(command: Command): void {
    if (!this.#bridge) return;
    this.#bridge.clearPreview();
    this.#previewLayout = undefined;
    this.#doc = this.#bridge.dispatch(command);
    this.#layout = this.#bridge.computeLayout();
    this.#selection = this.#selection.filter((id) => Boolean(this.#doc?.nodes[id]));
    this.#dirtyDoc = true;
    this.updateShellState();
    this.scheduleRender();
    this.notifyListeners();
  }

  private notifyListeners(): void {
    const snapshot = this.getSnapshot();
    if (!snapshot) return;
    for (const listener of this.#listeners) {
      listener(snapshot);
    }
  }

  private updateShellState(): void {
    if (!this.#shell || !this.#doc) return;
    const backendLabel =
      this.#renderer?.backend === 'webgpu'
        ? 'WebGPU'
        : this.#renderer?.backend === 'webgl2'
          ? 'WebGL2'
          : 'Offline';
    const zoomPct = Math.round((this.#camera?.state.zoom ?? 1) * 100);
    const selCount = this.#selection.length;
    const statusText = selCount
      ? `${backendLabel} · ${zoomPct}% · ${selCount} selected`
      : `${backendLabel} · ${zoomPct}%`;
    this.#shell.updateStatus('status-msg', statusText);
    const docLabel = this.#fileName ?? 'Untitled.meinter';
    this.#shell.setDocumentTitle(`meInter — ${docLabel}${this.#dirtyDoc ? ' *' : ''}`);
    this.updateAutoLayoutButton();
  }

  private updateZoomLabel(): void {
    if (!this.#camera) return;
    this.#zoomBtn.textContent = `${Math.round(this.#camera.state.zoom * 100)}%`;
    this.updateShellState();
  }

  private updateAutoLayoutButton(): void {
    const canToggle =
      this.#selection.length === 1 &&
      this.#doc?.nodes[this.#selection[0]]?.kind === 'Frame';
    this.#shell?.setToolDisabled('autolayout', !canToggle);
  }

  private syncToolButtons(): void {
    const toolIds: CanvasTool[] = ['select', 'frame', 'rect', 'ellipse', 'text'];
    for (const id of toolIds) {
      this.#shell?.setToolActive(id, this.#tool === id);
    }
  }

  private showMessage(text: string): void {
    this.#messageEl.textContent = text;
    this.#messageEl.hidden = false;
  }

  private bindEvents(): void {
    this.#viewport.addEventListener('wheel', (event) => this.onWheel(event), { passive: false });
    this.#viewport.addEventListener('pointerdown', (event) => this.onPointerDown(event));
    window.addEventListener('pointermove', (event) => this.onPointerMove(event));
    window.addEventListener('pointerup', (event) => this.onPointerUp(event));
    this.#viewport.addEventListener('dblclick', (event) => this.onDoubleClick(event));
    window.addEventListener('keydown', (event) => this.onKeyDown(event));
    window.addEventListener('keyup', (event) => this.onKeyUp(event));
  }

  private localPoint(event: MouseEvent | PointerEvent | WheelEvent): [number, number] {
    const rect = this.#viewport.getBoundingClientRect();
    return [event.clientX - rect.left, event.clientY - rect.top];
  }

  private onWheel(event: WheelEvent): void {
    if (!this.#camera) return;
    event.preventDefault();
    const [sx, sy] = this.localPoint(event);
    if (event.ctrlKey || event.metaKey) {
      const factor = Math.exp(-event.deltaY * 0.0025);
      this.#camera.zoomAt(sx, sy, factor);
      this.updateZoomLabel();
    } else {
      this.#camera.pan(-event.deltaX, -event.deltaY);
    }
    this.scheduleRender();
  }

  private onPointerDown(event: PointerEvent): void {
    if (!this.#bridge || !this.#camera || !this.#doc || !this.#layout) return;
    this.#textLayer.finish();
    this.#viewport.focus({ preventScroll: true });

    const [sx, sy] = this.localPoint(event);
    const [wx, wy] = this.#camera.screenToWorld(sx, sy);

    if (event.button === 1 || (event.button === 0 && this.#spaceHeld)) {
      this.#drag = { kind: 'pan', startX: sx, startY: sy, lastX: sx, lastY: sy };
      this.#viewport.style.cursor = 'grabbing';
      this.#viewport.setPointerCapture(event.pointerId);
      return;
    }
    if (event.button !== 0) return;

    if (this.#tool !== 'select') {
      this.#drag = {
        kind: 'create',
        tool: this.#tool,
        startWorldX: wx,
        startWorldY: wy,
        rect: { x: wx, y: wy, width: 0, height: 0 },
      };
      this.#marquee = { x: wx, y: wy, width: 0, height: 0 };
      this.#viewport.setPointerCapture(event.pointerId);
      this.scheduleRender();
      return;
    }

    if (this.#selection.length === 1) {
      const selectedId = this.#selection[0];
      const handle = this.#bridge.hitResizeHandle(selectedId, this.#camera, sx, sy);
      const currentRect = this.#layout[selectedId];
      if (handle && currentRect) {
        this.#drag = {
          kind: 'resize',
          id: selectedId,
          handle,
          startWorldX: wx,
          startWorldY: wy,
          rect: { ...currentRect },
          moved: false,
        };
        this.#viewport.style.cursor = HANDLE_CURSORS[handle];
        this.#viewport.setPointerCapture(event.pointerId);
        return;
      }
    }

    const hitId = this.#bridge.hitTest(wx, wy);
    if (hitId) {
      if (event.shiftKey) {
        this.#selection = this.#selection.includes(hitId)
          ? this.#selection.filter((id) => id !== hitId)
          : [...this.#selection, hitId];
      } else if (!this.#selection.includes(hitId)) {
        this.#selection = [hitId];
      }

      const baseRect = this.selectionBounds(this.#selection);
      if (baseRect) {
        this.#drag = {
          kind: 'move',
          ids: [...this.#selection],
          startWorldX: wx,
          startWorldY: wy,
          baseRect,
          dx: 0,
          dy: 0,
          moved: false,
        };
      }
      this.updateShellState();
      this.#viewport.setPointerCapture(event.pointerId);
      this.scheduleRender();
      this.notifyListeners();
      return;
    }

    if (!event.shiftKey) this.#selection = [];
    this.#drag = {
      kind: 'marquee',
      startWorldX: wx,
      startWorldY: wy,
      rect: { x: wx, y: wy, width: 0, height: 0 },
    };
    this.#marquee = { x: wx, y: wy, width: 0, height: 0 };
    this.updateShellState();
    this.#viewport.setPointerCapture(event.pointerId);
    this.scheduleRender();
    this.notifyListeners();
  }

  private onPointerMove(event: PointerEvent): void {
    if (!this.#bridge || !this.#camera) return;
    const [sx, sy] = this.localPoint(event);
    const [wx, wy] = this.#camera.screenToWorld(sx, sy);

    if (!this.#drag) {
      if (this.#tool === 'select' && !this.#spaceHeld && this.#selection.length === 1) {
        const handle = this.#bridge.hitResizeHandle(this.#selection[0], this.#camera, sx, sy);
        this.#viewport.style.cursor = handle ? HANDLE_CURSORS[handle] : 'default';
      }
      return;
    }

    const threshold = 6 / this.#camera.state.zoom;
    switch (this.#drag.kind) {
      case 'pan': {
        this.#camera.pan(sx - this.#drag.lastX, sy - this.#drag.lastY);
        this.#drag.lastX = sx;
        this.#drag.lastY = sy;
        this.scheduleRender();
        break;
      }
      case 'marquee':
      case 'create': {
        const x = Math.min(this.#drag.startWorldX, wx);
        const y = Math.min(this.#drag.startWorldY, wy);
        const width = Math.abs(wx - this.#drag.startWorldX);
        const height = Math.abs(wy - this.#drag.startWorldY);
        this.#drag.rect = { x, y, width, height };
        this.#marquee = this.#drag.rect;
        if (this.#drag.kind === 'marquee') {
          this.#selection = this.#bridge.marqueeSelect(this.#drag.rect);
          this.updateShellState();
          this.notifyListeners();
        }
        this.scheduleRender();
        break;
      }
      case 'move': {
        const rawDx = wx - this.#drag.startWorldX;
        const rawDy = wy - this.#drag.startWorldY;
        const proposed: ComputedRect = {
          x: this.#drag.baseRect.x + rawDx,
          y: this.#drag.baseRect.y + rawDy,
          width: this.#drag.baseRect.width,
          height: this.#drag.baseRect.height,
        };
        const snap = this.#bridge.computeSnap(this.#drag.ids, proposed, threshold);
        this.#drag.dx = rawDx + snap.dx;
        this.#drag.dy = rawDy + snap.dy;
        this.#drag.moved = this.#drag.moved || Math.hypot(rawDx, rawDy) > 0.5;
        this.#guides = snap.guides;
        this.#previewLayout = this.#bridge.previewLayout({
          type: 'MoveNodes',
          node_ids: this.#drag.ids,
          dx: this.#drag.dx,
          dy: this.#drag.dy,
        });
        this.scheduleRender();
        break;
      }
      case 'resize': {
        const dx = wx - this.#drag.startWorldX;
        const dy = wy - this.#drag.startWorldY;
        const resized = this.#bridge.computeResize(
          this.#drag.id,
          this.#drag.handle,
          dx,
          dy,
          threshold,
        );
        this.#drag.rect = resized.rect;
        this.#drag.moved = this.#drag.moved || Math.hypot(dx, dy) > 0.5;
        this.#guides = resized.guides;
        this.#previewLayout = this.#bridge.previewLayout({
          type: 'UpdateProps',
          node_id: this.#drag.id,
          patch: resized.rect,
        });
        this.scheduleRender();
        break;
      }
    }
  }

  private onPointerUp(event: PointerEvent): void {
    if (!this.#drag || !this.#bridge) return;
    const drag = this.#drag;
    this.#drag = undefined;
    this.#marquee = null;
    this.#guides = [];
    this.#bridge.clearPreview();
    this.#previewLayout = undefined;
    this.#viewport.style.cursor = this.#spaceHeld
      ? 'grab'
      : this.#tool === 'select'
        ? 'default'
        : 'crosshair';

    if (this.#viewport.hasPointerCapture(event.pointerId)) {
      this.#viewport.releasePointerCapture(event.pointerId);
    }

    if (drag.kind === 'move' && drag.moved && (drag.dx !== 0 || drag.dy !== 0)) {
      this.commitCommand({
        type: 'MoveNodes',
        node_ids: drag.ids,
        dx: drag.dx,
        dy: drag.dy,
      });
    } else if (drag.kind === 'resize' && drag.moved) {
      this.commitCommand({
        type: 'UpdateProps',
        node_id: drag.id,
        patch: drag.rect,
      });
    } else if (drag.kind === 'create') {
      this.createNodeFromTool(drag.tool, drag.rect);
    } else {
      this.scheduleRender();
    }
  }

  private createNodeFromTool(tool: Exclude<CanvasTool, 'select'>, rect: ComputedRect): void {
    const kindMap: Record<Exclude<CanvasTool, 'select'>, NodeKind> = {
      frame: 'Frame',
      rect: 'Rect',
      ellipse: 'Ellipse',
      text: 'Text',
    };
    const defaultSize: Record<Exclude<CanvasTool, 'select'>, [number, number]> = {
      frame: [360, 240],
      rect: [160, 100],
      ellipse: [100, 100],
      text: [240, 44],
    };
    const [dw, dh] = defaultSize[tool];
    const width = Math.round(rect.width > 8 ? rect.width : dw);
    const height = Math.round(rect.height > 8 ? rect.height : dh);
    const id = `${tool}-${Date.now().toString(36)}-${this.#nextIdCounter++}`;

    const spec: NodeSpec = {
      id,
      kind: kindMap[tool],
      name: `${kindMap[tool]} ${this.#nextIdCounter - 1}`,
      x: Math.round(rect.x),
      y: Math.round(rect.y),
      width,
      height,
      fill:
        tool === 'frame'
          ? '#20201f'
          : tool === 'text'
            ? (this.#theme === 'dark' ? '#faf2df' : '#292218')
            : tool === 'ellipse'
              ? '#d6aa62'
              : '#36322c',
      radius: tool === 'frame' ? 14 : tool === 'rect' ? 10 : null,
      stroke: tool === 'frame' ? '#746046' : null,
      text: tool === 'text' ? textProps('พิมพ์ข้อความ / Type here', 22, 500, 1.45) : null,
    };

    this.commitCommand({ type: 'CreateNode', node: spec });
    this.#selection = [id];
    this.chooseTool('select');
    this.updateShellState();
    this.scheduleRender();

    if (tool === 'text' && this.#doc && this.#layout) {
      const node = this.#doc.nodes[id];
      const bounds = this.#layout[id];
      if (node && bounds) {
        this.#textLayer.edit(node, bounds, this.#doc, (content) => {
          this.commitCommand({
            type: 'UpdateProps',
            node_id: id,
            patch: { text: { ...textProps(content), content } },
          });
        });
      }
    }
  }

  private onDoubleClick(event: MouseEvent): void {
    if (!this.#bridge || !this.#camera || !this.#doc || !this.#layout) return;
    const [sx, sy] = this.localPoint(event);
    const [wx, wy] = this.#camera.screenToWorld(sx, sy);
    const hitId = this.#bridge.hitTest(wx, wy);
    if (!hitId) return;
    const node = this.#doc.nodes[hitId];
    const bounds = this.#layout[hitId];
    if (node?.kind === 'Text' && bounds) {
      this.#selection = [hitId];
      this.scheduleRender();
      this.#textLayer.edit(node, bounds, this.#doc, (content) => {
        if (!node.text) return;
        this.commitCommand({
          type: 'UpdateProps',
          node_id: hitId,
          patch: { text: { ...node.text, content } },
        });
      });
    }
  }

  private onKeyDown(event: KeyboardEvent): void {
    const target = event.target as HTMLElement | null;
    if (target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable)) {
      return;
    }

    if (event.code === 'Space') {
      if (!this.#spaceHeld) {
        this.#spaceHeld = true;
        this.#viewport.style.cursor = 'grab';
        this.scheduleRender();
      }
      return;
    }

    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'z') {
      event.preventDefault();
      this.commitCommand({ type: event.shiftKey ? 'Redo' : 'Undo' });
      return;
    }
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'y') {
      event.preventDefault();
      this.commitCommand({ type: 'Redo' });
      return;
    }

    if (event.key === 'Delete' || event.key === 'Backspace') {
      if (this.#selection.length) {
        event.preventDefault();
        this.commitCommand({ type: 'DeleteNodes', node_ids: [...this.#selection] });
        this.#selection = [];
      }
      return;
    }

    switch (event.key.toLowerCase()) {
      case 'v': this.chooseTool('select'); break;
      case 'f': this.chooseTool('frame'); break;
      case 'r': this.chooseTool('rect'); break;
      case 'o': this.chooseTool('ellipse'); break;
      case 't': this.chooseTool('text'); break;
      case 'a': this.toggleAutoLayout(); break;
      case 'escape':
        this.#selection = [];
        this.chooseTool('select');
        this.updateShellState();
        this.scheduleRender();
        this.notifyListeners();
        break;
    }
  }

  private onKeyUp(event: KeyboardEvent): void {
    if (event.code === 'Space' && this.#spaceHeld) {
      this.#spaceHeld = false;
      this.#viewport.style.cursor = this.#tool === 'select' ? 'default' : 'crosshair';
      this.scheduleRender();
    }
  }

  private selectionBounds(ids: NodeId[]): ComputedRect | undefined {
    if (!this.#layout) return undefined;
    let minX = Infinity;
    let minY = Infinity;
    let maxX = -Infinity;
    let maxY = -Infinity;
    for (const id of ids) {
      const r = this.#layout[id];
      if (!r) continue;
      minX = Math.min(minX, r.x);
      minY = Math.min(minY, r.y);
      maxX = Math.max(maxX, r.x + r.width);
      maxY = Math.max(maxY, r.y + r.height);
    }
    if (!Number.isFinite(minX)) return undefined;
    return { x: minX, y: minY, width: maxX - minX, height: maxY - minY };
  }
}
