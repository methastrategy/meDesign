import type { CanvasController, CanvasSnapshot } from '../canvas/canvas-controller.js';
import type {
  AlignItems,
  Document as SceneDocument,
  Fill,
  JustifyContent,
  LayoutMode,
  Node,
  NodeId,
  NodePatch,
  SizingMode,
  Stroke,
  TokenOr,
} from '../engine/meinter-types.js';
import './panels.css';

function isTokenRef<T>(value: TokenOr<T> | null | undefined): value is { $token: string } {
  return typeof value === 'object' && value !== null && '$token' in value;
}

function resolveColorHex(fill: Fill | null | undefined, doc: SceneDocument): string {
  if (!fill) return '#000000';
  const raw = isTokenRef(fill)
    ? doc.tokens.color[fill.$token.replace(/^color\./, '')] ?? '#000000'
    : fill;
  return /^#[0-9a-f]{6}$/i.test(raw) ? raw : '#d6aa62';
}

function resolveNumber(val: TokenOr<number> | null | undefined, map: Record<string, number>, prefix: string, fallback = 0): number {
  if (val === null || val === undefined) return fallback;
  if (typeof val === 'number') return val;
  return map[val.$token.replace(new RegExp(`^${prefix}\\.`), '')] ?? fallback;
}

export class InspectorPanel {
  readonly element = document.createElement('div');
  readonly #controller: CanvasController;
  #snapshot?: CanvasSnapshot;
  #renderedNodeId: NodeId | null = null;

  constructor(controller: CanvasController) {
    this.#controller = controller;
    this.element.className = 'meinter-panel meinter-inspector-panel';
    this.#controller.subscribe((snapshot) => {
      this.#snapshot = snapshot;
      const activeEl = document.activeElement;
      const editingSameNode =
        snapshot.selection.length === 1 &&
        snapshot.selection[0] === this.#renderedNodeId &&
        activeEl instanceof HTMLElement &&
        this.element.contains(activeEl) &&
        (activeEl.tagName === 'INPUT' || activeEl.tagName === 'TEXTAREA' || activeEl.tagName === 'SELECT');
      if (!editingSameNode) {
        this.render();
      }
    });
  }

  private patchNode(nodeId: NodeId, patch: NodePatch): void {
    this.#controller.dispatch({
      type: 'UpdateProps',
      node_id: nodeId,
      patch,
    });
  }

  private render(): void {
    const snap = this.#snapshot;
    this.element.innerHTML = '';

    if (!snap) {
      this.#renderedNodeId = null;
      this.element.innerHTML = '<div class="meinter-panel-empty">Loading inspector…</div>';
      return;
    }

    if (snap.selection.length === 0) {
      this.#renderedNodeId = null;
      const totalLayers = Math.max(0, Object.keys(snap.doc.nodes).length - 1);
      const empty = document.createElement('div');
      empty.className = 'meinter-panel-empty';
      empty.innerHTML = `
        <strong>No Selection</strong>
        <span>Document: ${snap.fileName ?? 'Untitled.meinter'} (${totalLayers} layers)</span>
        <span>Select any layer on the canvas or in the Layers tree to edit layout, tokens, and Thai/Latin typography.</span>
      `;
      this.element.append(empty);
      return;
    }

    if (snap.selection.length > 1) {
      this.#renderedNodeId = null;
      const multi = document.createElement('div');
      multi.className = 'meinter-panel-section';
      const header = document.createElement('div');
      header.className = 'meinter-section-header';
      header.textContent = `${snap.selection.length} Layers Selected`;
      const delBtn = document.createElement('button');
      delBtn.type = 'button';
      delBtn.className = 'meinter-btn meinter-btn-danger';
      delBtn.textContent = `Delete ${snap.selection.length} Selected`;
      delBtn.addEventListener('click', () => {
        this.#controller.dispatch({ type: 'DeleteNodes', node_ids: [...snap.selection] });
      });
      multi.append(header, delBtn);
      this.element.append(multi);
      return;
    }

    const nodeId = snap.selection[0];
    const node = snap.doc.nodes[nodeId];
    if (!node) {
      this.#renderedNodeId = null;
      return;
    }
    this.#renderedNodeId = nodeId;

    this.renderIdentity(node);
    this.renderGeometry(node);
    if (node.kind === 'Frame') {
      this.renderAutoLayout(node, snap.doc);
    }
    this.renderAppearance(node, snap.doc);
    if (node.kind === 'Text') {
      this.renderTypography(node, snap.doc);
    }
  }

  private renderIdentity(node: Node): void {
    const sec = this.section('Layer', node.kind);
    const nameInput = document.createElement('input');
    nameInput.type = 'text';
    nameInput.className = 'meinter-input';
    nameInput.value = node.name;
    nameInput.addEventListener('change', () => {
      const next = nameInput.value.trim();
      if (next && next !== node.name) {
        this.patchNode(node.id, { name: next });
      }
    });
    sec.append(this.field('Name', nameInput));
    this.element.append(sec);
  }

  private renderGeometry(node: Node): void {
    const sec = this.section('Layout & Geometry');
    const grid = document.createElement('div');
    grid.className = 'meinter-grid-2';

    const makeNum = (label: string, value: number, onCommit: (num: number) => void) => {
      const input = document.createElement('input');
      input.type = 'number';
      input.className = 'meinter-input';
      input.value = String(Math.round(value * 100) / 100);
      input.addEventListener('change', () => {
        const parsed = Number(input.value);
        if (Number.isFinite(parsed)) onCommit(parsed);
      });
      return this.field(label, input);
    };

    grid.append(
      makeNum('X', node.x, (x) => this.patchNode(node.id, { x })),
      makeNum('Y', node.y, (y) => this.patchNode(node.id, { y })),
      makeNum('W', node.width, (width) => this.patchNode(node.id, { width: Math.max(1, width) })),
      makeNum('H', node.height, (height) => this.patchNode(node.id, { height: Math.max(1, height) })),
    );

    const sizingGrid = document.createElement('div');
    sizingGrid.className = 'meinter-grid-2';
    const modes: SizingMode[] = ['fixed', 'hug', 'fill'];

    const makeSizingSelect = (label: string, current: SizingMode, onChange: (m: SizingMode) => void) => {
      const sel = document.createElement('select');
      sel.className = 'meinter-select';
      for (const m of modes) {
        const opt = document.createElement('option');
        opt.value = m;
        opt.textContent = m;
        opt.selected = m === current;
        sel.append(opt);
      }
      sel.addEventListener('change', () => onChange(sel.value as SizingMode));
      return this.field(label, sel);
    };

    sizingGrid.append(
      makeSizingSelect('Width Mode', node.sizing.widthMode, (widthMode) =>
        this.patchNode(node.id, { sizing: { ...node.sizing, widthMode } }),
      ),
      makeSizingSelect('Height Mode', node.sizing.heightMode, (heightMode) =>
        this.patchNode(node.id, { sizing: { ...node.sizing, heightMode } }),
      ),
    );

    sec.append(grid, sizingGrid);
    this.element.append(sec);
  }

  private renderAutoLayout(node: Node, doc: SceneDocument): void {
    const sec = this.section('Auto-Layout');

    const modeSelect = document.createElement('select');
    modeSelect.className = 'meinter-select';
    for (const m of ['free', 'flex-row', 'flex-col'] as LayoutMode[]) {
      const opt = document.createElement('option');
      opt.value = m;
      opt.textContent = m;
      opt.selected = m === node.layoutMode;
      modeSelect.append(opt);
    }
    modeSelect.addEventListener('change', () => {
      this.patchNode(node.id, { layoutMode: modeSelect.value as LayoutMode });
    });

    const gapInput = document.createElement('input');
    gapInput.type = 'number';
    gapInput.className = 'meinter-input';
    gapInput.min = '0';
    gapInput.value = String(resolveNumber(node.gap, doc.tokens.spacing, 'spacing', 0));
    gapInput.addEventListener('change', () => {
      const val = Math.max(0, Number(gapInput.value) || 0);
      this.patchNode(node.id, { gap: val });
    });

    const topGrid = document.createElement('div');
    topGrid.className = 'meinter-grid-2';
    topGrid.append(this.field('Mode', modeSelect), this.field('Gap (px)', gapInput));
    sec.append(topGrid);

    const alignSelect = document.createElement('select');
    alignSelect.className = 'meinter-select';
    for (const a of ['start', 'center', 'end', 'stretch'] as AlignItems[]) {
      const opt = document.createElement('option');
      opt.value = a;
      opt.textContent = a;
      opt.selected = a === node.alignItems;
      alignSelect.append(opt);
    }
    alignSelect.addEventListener('change', () => {
      this.patchNode(node.id, { alignItems: alignSelect.value as AlignItems });
    });

    const justifySelect = document.createElement('select');
    justifySelect.className = 'meinter-select';
    for (const j of ['start', 'center', 'end', 'space-between', 'space-around', 'space-evenly'] as JustifyContent[]) {
      const opt = document.createElement('option');
      opt.value = j;
      opt.textContent = j;
      opt.selected = j === node.justifyContent;
      justifySelect.append(opt);
    }
    justifySelect.addEventListener('change', () => {
      this.patchNode(node.id, { justifyContent: justifySelect.value as JustifyContent });
    });

    const flexGrid = document.createElement('div');
    flexGrid.className = 'meinter-grid-2';
    flexGrid.append(this.field('Align', alignSelect), this.field('Justify', justifySelect));
    sec.append(flexGrid);

    const padGrid = document.createElement('div');
    padGrid.className = 'meinter-grid-4';
    const edges = ['top', 'right', 'bottom', 'left'] as const;
    for (const edge of edges) {
      const input = document.createElement('input');
      input.type = 'number';
      input.className = 'meinter-input';
      input.min = '0';
      input.value = String(resolveNumber(node.padding[edge], doc.tokens.spacing, 'spacing', 0));
      input.addEventListener('change', () => {
        const val = Math.max(0, Number(input.value) || 0);
        this.patchNode(node.id, {
          padding: { ...node.padding, [edge]: val },
        });
      });
      padGrid.append(this.field(edge[0].toUpperCase(), input));
    }
    sec.append(this.field('Padding', padGrid));

    this.element.append(sec);
  }

  private renderAppearance(node: Node, doc: SceneDocument): void {
    const sec = this.section('Appearance');

    // Fill
    const fillRow = document.createElement('div');
    fillRow.className = 'meinter-color-row';
    const fillColor = document.createElement('input');
    fillColor.type = 'color';
    fillColor.className = 'meinter-color-swatch';
    fillColor.value = resolveColorHex(node.fill, doc);
    fillColor.addEventListener('change', () => {
      this.patchNode(node.id, { fill: fillColor.value });
    });

    const fillHex = document.createElement('input');
    fillHex.type = 'text';
    fillHex.className = 'meinter-input';
    fillHex.placeholder = 'none';
    fillHex.value = isTokenRef(node.fill) ? node.fill.$token : (node.fill ?? '');
    fillHex.addEventListener('change', () => {
      const raw = fillHex.value.trim();
      if (!raw) {
        this.patchNode(node.id, { fill: null });
      } else if (raw.startsWith('color.')) {
        this.patchNode(node.id, { fill: { $token: raw } });
      } else {
        this.patchNode(node.id, { fill: raw });
      }
    });

    const fillClear = document.createElement('button');
    fillClear.type = 'button';
    fillClear.className = 'meinter-btn';
    fillClear.textContent = 'Clear';
    fillClear.disabled = node.fill === null;
    fillClear.addEventListener('click', () => this.patchNode(node.id, { fill: null }));

    fillRow.append(fillColor, fillHex, fillClear);
    sec.append(this.field('Fill', fillRow));

    const colorKeys = Object.keys(doc.tokens.color);
    if (colorKeys.length > 0) {
      const tokenSelect = document.createElement('select');
      tokenSelect.className = 'meinter-select';
      const literalOpt = document.createElement('option');
      literalOpt.value = '';
      literalOpt.textContent = 'Bind fill token…';
      tokenSelect.append(literalOpt);
      for (const key of colorKeys) {
        const opt = document.createElement('option');
        opt.value = `color.${key}`;
        opt.textContent = `$token: color.${key} (${doc.tokens.color[key]})`;
        opt.selected = isTokenRef(node.fill) && node.fill.$token === `color.${key}`;
        tokenSelect.append(opt);
      }
      tokenSelect.addEventListener('change', () => {
        if (tokenSelect.value) {
          this.patchNode(node.id, { fill: { $token: tokenSelect.value } });
        }
      });
      sec.append(tokenSelect);
    }

    // Stroke
    const strokeObj = node.stroke && typeof node.stroke === 'object' && 'color' in node.stroke
      ? node.stroke
      : node.stroke
        ? { color: node.stroke as Fill, width: 1 }
        : null;
    const strokeRow = document.createElement('div');
    strokeRow.className = 'meinter-color-row';
    const strokeColor = document.createElement('input');
    strokeColor.type = 'color';
    strokeColor.className = 'meinter-color-swatch';
    strokeColor.value = resolveColorHex(strokeObj?.color ?? null, doc);
    strokeColor.addEventListener('change', () => {
      const width = strokeObj ? resolveNumber(strokeObj.width, doc.tokens.spacing, 'spacing', 1) : 1;
      const next: Stroke = { color: strokeColor.value, width };
      this.patchNode(node.id, { stroke: next });
    });

    const strokeWidth = document.createElement('input');
    strokeWidth.type = 'number';
    strokeWidth.className = 'meinter-input';
    strokeWidth.min = '0';
    strokeWidth.value = String(strokeObj ? resolveNumber(strokeObj.width, doc.tokens.spacing, 'spacing', 1) : 0);
    strokeWidth.addEventListener('change', () => {
      const w = Math.max(0, Number(strokeWidth.value) || 0);
      if (w === 0) {
        this.patchNode(node.id, { stroke: null });
      } else {
        this.patchNode(node.id, {
          stroke: { color: strokeObj?.color ?? '#746046', width: w },
        });
      }
    });

    const strokeClear = document.createElement('button');
    strokeClear.type = 'button';
    strokeClear.className = 'meinter-btn';
    strokeClear.textContent = 'Clear';
    strokeClear.disabled = node.stroke === null;
    strokeClear.addEventListener('click', () => this.patchNode(node.id, { stroke: null }));

    strokeRow.append(strokeColor, strokeWidth, strokeClear);
    sec.append(this.field('Stroke (color / width)', strokeRow));

    // Radius
    if (node.kind === 'Frame' || node.kind === 'Rect' || node.kind === 'Image') {
      const radiusInput = document.createElement('input');
      radiusInput.type = 'number';
      radiusInput.className = 'meinter-input';
      radiusInput.min = '0';
      radiusInput.value = String(resolveNumber(node.radius, doc.tokens.radius, 'radius', 0));
      radiusInput.addEventListener('change', () => {
        const r = Math.max(0, Number(radiusInput.value) || 0);
        this.patchNode(node.id, { radius: r });
      });
      sec.append(this.field('Corner Radius (px)', radiusInput));
    }

    this.element.append(sec);
  }

  private renderTypography(node: Node, doc: SceneDocument): void {
    if (!node.text) return;
    const text = node.text;
    const sec = this.section('Typography');

    const contentEl = document.createElement('textarea');
    contentEl.className = 'meinter-textarea';
    contentEl.value = text.content;
    contentEl.addEventListener('change', () => {
      this.patchNode(node.id, { text: { ...text, content: contentEl.value } });
    });
    sec.append(this.field('Content (Thai / Latin)', contentEl));

    const fontSizeInput = document.createElement('input');
    fontSizeInput.type = 'number';
    fontSizeInput.className = 'meinter-input';
    fontSizeInput.min = '8';
    fontSizeInput.value = String(resolveNumber(text.fontSize, doc.tokens.fontSize, 'fontSize', 16));
    fontSizeInput.addEventListener('change', () => {
      const size = Math.max(8, Number(fontSizeInput.value) || 16);
      this.patchNode(node.id, { text: { ...text, fontSize: size } });
    });

    const weightSelect = document.createElement('select');
    weightSelect.className = 'meinter-select';
    for (const w of [400, 500, 600, 700]) {
      const opt = document.createElement('option');
      opt.value = String(w);
      opt.textContent = String(w);
      opt.selected = text.fontWeight === w;
      weightSelect.append(opt);
    }
    weightSelect.addEventListener('change', () => {
      this.patchNode(node.id, { text: { ...text, fontWeight: Number(weightSelect.value) } });
    });

    const lineHeightInput = document.createElement('input');
    lineHeightInput.type = 'number';
    lineHeightInput.className = 'meinter-input';
    lineHeightInput.step = '0.05';
    lineHeightInput.min = '0.8';
    lineHeightInput.value = String(text.lineHeight);
    lineHeightInput.addEventListener('change', () => {
      const lh = Math.max(0.8, Number(lineHeightInput.value) || 1.4);
      this.patchNode(node.id, { text: { ...text, lineHeight: lh } });
    });

    const row = document.createElement('div');
    row.className = 'meinter-grid-2';
    row.append(this.field('Font Size', fontSizeInput), this.field('Weight', weightSelect));
    sec.append(row, this.field('Line Height', lineHeightInput));

    this.element.append(sec);
  }

  private section(title: string, badge?: string): HTMLElement {
    const el = document.createElement('section');
    el.className = 'meinter-panel-section';
    const header = document.createElement('div');
    header.className = 'meinter-section-header';
    const label = document.createElement('span');
    label.textContent = title;
    header.append(label);
    if (badge) {
      const badgeEl = document.createElement('span');
      badgeEl.className = 'meinter-kind-badge';
      badgeEl.textContent = badge;
      header.append(badgeEl);
    }
    el.append(header);
    return el;
  }

  private field(labelText: string, control: HTMLElement): HTMLElement {
    const wrap = document.createElement('label');
    wrap.className = 'meinter-field';
    const span = document.createElement('span');
    span.className = 'meinter-field-label';
    span.textContent = labelText;
    wrap.append(span, control);
    return wrap;
  }
}
