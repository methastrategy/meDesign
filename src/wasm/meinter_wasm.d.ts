/* tslint:disable */
/* eslint-disable */

export class CanvasCamera {
    free(): void;
    [Symbol.dispose](): void;
    constructor();
    pan(dx: number, dy: number): void;
    reset(): void;
    screen_to_world(x: number, y: number): Float32Array;
    zoom_at(x: number, y: number, factor: number): void;
    readonly pan_x: number;
    readonly pan_y: number;
    readonly zoom: number;
}

export class MeInterEngine {
    free(): void;
    [Symbol.dispose](): void;
    clear_preview(): void;
    compute_layout_json(): string;
    compute_resize(id: string, handle_json: string, dx: number, dy: number, threshold: number): string;
    compute_snap(ids_json: string, rect_json: string, threshold: number): string;
    dispatch_command(command_json: string): string;
    export_html_css(): string;
    export_meinter_json(): string;
    export_svg(): string;
    export_tailwind(): string;
    get_state_json(): string;
    hit_resize_handle(id: string, camera: CanvasCamera, x: number, y: number): string | undefined;
    hit_test(x: number, y: number): string | undefined;
    load_meinter_json(json: string): void;
    marquee_select(x: number, y: number, width: number, height: number): string;
    constructor();
    preview_layout_json(command_json: string): string;
}

export class MeInterRenderer {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    backend_name(): string;
    static create(canvas: HTMLCanvasElement): Promise<MeInterRenderer>;
    static create_webgl(canvas: HTMLCanvasElement): Promise<MeInterRenderer>;
    render(engine: MeInterEngine, overlay_json: string): void;
    resize(width: number, height: number, dpr: number): void;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_canvascamera_free: (a: number, b: number) => void;
    readonly __wbg_meinterengine_free: (a: number, b: number) => void;
    readonly __wbg_meinterrenderer_free: (a: number, b: number) => void;
    readonly canvascamera_new: () => number;
    readonly canvascamera_pan: (a: number, b: number, c: number) => void;
    readonly canvascamera_pan_x: (a: number) => number;
    readonly canvascamera_pan_y: (a: number) => number;
    readonly canvascamera_reset: (a: number) => void;
    readonly canvascamera_screen_to_world: (a: number, b: number, c: number) => [number, number];
    readonly canvascamera_zoom: (a: number) => number;
    readonly canvascamera_zoom_at: (a: number, b: number, c: number, d: number) => void;
    readonly meinterengine_clear_preview: (a: number) => void;
    readonly meinterengine_compute_layout_json: (a: number) => [number, number, number, number];
    readonly meinterengine_compute_resize: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => [number, number, number, number];
    readonly meinterengine_compute_snap: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number, number, number];
    readonly meinterengine_dispatch_command: (a: number, b: number, c: number) => [number, number, number, number];
    readonly meinterengine_export_html_css: (a: number) => [number, number, number, number];
    readonly meinterengine_export_meinter_json: (a: number) => [number, number, number, number];
    readonly meinterengine_export_svg: (a: number) => [number, number, number, number];
    readonly meinterengine_export_tailwind: (a: number) => [number, number, number, number];
    readonly meinterengine_get_state_json: (a: number) => [number, number];
    readonly meinterengine_hit_resize_handle: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number, number, number];
    readonly meinterengine_hit_test: (a: number, b: number, c: number) => [number, number, number, number];
    readonly meinterengine_load_meinter_json: (a: number, b: number, c: number) => [number, number];
    readonly meinterengine_marquee_select: (a: number, b: number, c: number, d: number, e: number) => [number, number, number, number];
    readonly meinterengine_new: () => number;
    readonly meinterengine_preview_layout_json: (a: number, b: number, c: number) => [number, number, number, number];
    readonly meinterrenderer_backend_name: (a: number) => [number, number];
    readonly meinterrenderer_create: (a: any) => any;
    readonly meinterrenderer_create_webgl: (a: any) => any;
    readonly meinterrenderer_render: (a: number, b: number, c: number, d: number) => [number, number];
    readonly meinterrenderer_resize: (a: number, b: number, c: number, d: number) => void;
    readonly wasm_bindgen_a62a1870ace3ce20___convert__closures_____invoke___js_sys_60316e446ef74908___Function_fn_wasm_bindgen_a62a1870ace3ce20___JsValue_____wasm_bindgen_a62a1870ace3ce20___sys__Undefined___js_sys_60316e446ef74908___Function_fn_wasm_bindgen_a62a1870ace3ce20___JsValue_____wasm_bindgen_a62a1870ace3ce20___sys__Undefined_______true_: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen_a62a1870ace3ce20___convert__closures_____invoke___wasm_bindgen_a62a1870ace3ce20___JsValue__core_d941ad8722425d2e___result__Result_____wasm_bindgen_a62a1870ace3ce20___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_destroy_closure: (a: number, b: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
