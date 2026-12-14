import init, { MeInterEngine, type InitInput } from '../wasm/meinter_wasm.js';
import type { Command, ComputedLayout, Document } from './meinter-types.js';

let initialization: ReturnType<typeof init> | undefined;

export class MeInterWasmBridge {
  readonly #engine: MeInterEngine;

  private constructor(engine: MeInterEngine) {
    this.#engine = engine;
  }

  /** Each bridge owns its document and history. The WASM module is initialized once. */
  static async create(module?: InitInput): Promise<MeInterWasmBridge> {
    initialization ??= init(module === undefined ? undefined : { module_or_path: module }).catch((error) => {
      initialization = undefined;
      throw error;
    });
    await initialization;
    return new MeInterWasmBridge(new MeInterEngine());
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

  exportMeInter(): string {
    return this.#engine.export_meinter_json();
  }

  loadMeInter(json: string): void {
    this.#engine.load_meinter_json(json);
  }

  dispose(): void {
    this.#engine.free();
  }
}
