import init, * as wasm from '../wasm/meinter_wasm.js';
import type {
  CameraState, Command, ComputedLayout, ComputedRect, Document, NodeId, OverlayState,
  RendererBackend, ResizeHandle, ResizeResult, SnapResult,
} from './meinter-types.js';

let initialization: ReturnType<typeof init> | undefined;

interface WasmCamera {
  readonly pan_x: number;
  readonly pan_y: number;
  readonly zoom: number;
  pan(dx: number, dy: number): void;
  zoom_at(x: number, y: number, factor: number): void;
  screen_to_world(x: number, y: number): Float32Array;
  reset(): void;
}

interface CanvasEngine extends wasm.MeInterEngine {
  preview_layout_json(command: string): string;
  clear_preview(): void;
  hit_test(x: number, y: number): NodeId | undefined;
  marquee_select(x: number, y: number, width: number, height: number): string;
  hit_resize_handle(id: NodeId, camera: WasmCamera, x: number, y: number): string | undefined;
  compute_snap(ids: string, rect: string, threshold: number): string;
  compute_resize(id: NodeId, handle: string, dx: number, dy: number, threshold: number): string;
  export_svg(): string;
  export_html_css(): string;
  export_tailwind(): string;
}

interface WasmRenderer {
  backend_name(): RendererBackend;
  resize(width: number, height: number, dpr: number): void;
  render(engine: wasm.MeInterEngine, overlay: string): void;
  free(): void;
}

interface CanvasExports {
  CanvasCamera: new () => WasmCamera;
  MeInterRenderer: {
    create(canvas: HTMLCanvasElement): Promise<WasmRenderer>;
    create_webgl(canvas: HTMLCanvasElement): Promise<WasmRenderer>;
  };
}

// Keep the Phase 1 command bridge usable if a cached build predates Phase 2.
const canvasExports = wasm as typeof wasm & Partial<CanvasExports>;

export class MeInterCamera {
  constructor(readonly raw: WasmCamera) {}

  get state(): CameraState {
    return { panX: this.raw.pan_x, panY: this.raw.pan_y, zoom: this.raw.zoom };
  }

  pan(dx: number, dy: number): void { this.raw.pan(dx, dy); }
  zoomAt(x: number, y: number, factor: number): void { this.raw.zoom_at(x, y, factor); }
  reset(): void { this.raw.reset(); }

  screenToWorld(x: number, y: number): [number, number] {
    const point = this.raw.screen_to_world(x, y);
    return [point[0], point[1]];
  }
}

export interface MeInterRenderer {
  readonly backend: RendererBackend;
  resize(width: number, height: number, dpr: number): void;
  render(overlay: OverlayState): void;
  dispose(): void;
}

export class MeInterWasmBridge {
  readonly #engine: CanvasEngine;

  private constructor(engine: wasm.MeInterEngine) {
    this.#engine = engine as CanvasEngine;
  }

  /** Each bridge owns its document and history. The WASM module is initialized once. */
  static async create(module?: wasm.InitInput): Promise<MeInterWasmBridge> {
    initialization ??= init(module === undefined ? undefined : { module_or_path: module }).catch((error) => {
      initialization = undefined;
      throw error;
    });
    await initialization;
    return new MeInterWasmBridge(new wasm.MeInterEngine());
  }

  dispatch(command: Command): Document {
    return JSON.parse(this.#engine.dispatch_command(JSON.stringify(command))) as Document;
  }

  getState(): Document {
    return JSON.parse(this.#engine.get_state_json()) as Document;
  }

  computeLayout(): ComputedLayout {
    return JSON.parse(this.#engine.compute_layout_json()) as ComputedLayout;
  }

  createCamera(): MeInterCamera {
    const Camera = canvasExports.CanvasCamera;
    if (!Camera) throw new Error('The canvas requires a rebuilt Phase 2 WASM package.');
    return new MeInterCamera(new Camera());
  }

  async createRenderer(canvas: HTMLCanvasElement, webglOnly = false): Promise<MeInterRenderer> {
    const Renderer = canvasExports.MeInterRenderer;
    if (!Renderer) throw new Error('The canvas requires a rebuilt Phase 2 WASM package.');
    const raw = await (webglOnly ? Renderer.create_webgl(canvas) : Renderer.create(canvas));
    return {
      backend: raw.backend_name() as RendererBackend,
      resize: (width, height, dpr) => raw.resize(width, height, dpr),
      render: (overlay) => raw.render(this.#engine, JSON.stringify(overlay)),
      dispose: () => raw.free(),
    };
  }

  previewLayout(command: Command): ComputedLayout {
    return JSON.parse(this.#engine.preview_layout_json(JSON.stringify(command))) as ComputedLayout;
  }

  clearPreview(): void { this.#engine.clear_preview(); }

  hitTest(x: number, y: number): NodeId | undefined { return this.#engine.hit_test(x, y); }

  marqueeSelect({ x, y, width, height }: ComputedRect): NodeId[] {
    return JSON.parse(this.#engine.marquee_select(x, y, width, height)) as NodeId[];
  }

  hitResizeHandle(id: NodeId, camera: MeInterCamera, x: number, y: number): ResizeHandle | undefined {
    const handle = this.#engine.hit_resize_handle(id, camera.raw, x, y);
    return handle === undefined ? undefined : JSON.parse(handle) as ResizeHandle;
  }

  computeSnap(ids: NodeId[], rect: ComputedRect, threshold: number): SnapResult {
    return JSON.parse(this.#engine.compute_snap(JSON.stringify(ids), JSON.stringify(rect), threshold)) as SnapResult;
  }

  computeResize(id: NodeId, handle: ResizeHandle, dx: number, dy: number, threshold: number): ResizeResult {
    return JSON.parse(this.#engine.compute_resize(id, JSON.stringify(handle), dx, dy, threshold)) as ResizeResult;
  }

  exportMeInter(): string {
    return this.#engine.export_meinter_json();
  }

  exportSvg(): string {
    return this.#engine.export_svg();
  }

  exportHtmlCss(): string {
    return this.#engine.export_html_css();
  }

  exportTailwind(): string {
    return this.#engine.export_tailwind();
  }

  loadMeInter(json: string): void {
    this.#engine.load_meinter_json(json);
  }

  dispose(): void {
    this.#engine.free();
  }
}
