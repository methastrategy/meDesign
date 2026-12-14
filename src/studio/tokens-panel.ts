import type { CanvasController, CanvasSnapshot } from '../canvas/canvas-controller.js';
import type { TokenRegistry } from '../engine/meinter-types.js';
import { formatTokensAsCss } from '../storage/meinter-file.js';
import './panels.css';

type TokenGroup = keyof TokenRegistry;

export class TokensPanel {
  readonly element = document.createElement('div');
  readonly #controller: CanvasController;
  readonly #onToast?: (msg: string, type?: 'info' | 'success' | 'error') => void;
  #snapshot?: CanvasSnapshot;

  constructor(
    controller: CanvasController,
    onToast?: (msg: string, type?: 'info' | 'success' | 'error') => void,
  ) {
    this.#controller = controller;
    this.#onToast = onToast;
    this.element.className = 'meinter-panel meinter-tokens-panel';
    this.#controller.subscribe((snapshot) => {
      this.#snapshot = snapshot;
      this.render();
    });
  }

  private render(): void {
    const snap = this.#snapshot;
    this.element.innerHTML = '';

    if (!snap) {
      this.element.innerHTML = '<div class="meinter-panel-empty">Loading tokens…</div>';
      return;
    }

    const { tokens } = snap.doc;

    const actionsSec = document.createElement('section');
    actionsSec.className = 'meinter-panel-section';
    const copyBtn = document.createElement('button');
    copyBtn.type = 'button';
    copyBtn.className = 'meinter-btn meinter-btn-accent';
    copyBtn.textContent = 'Copy CSS Variables';
    copyBtn.addEventListener('click', async () => {
      const css = formatTokensAsCss(tokens);
      try {
        await navigator.clipboard.writeText(css);
        this.#onToast?.('Copied CSS custom properties to clipboard', 'success');
      } catch {
        this.#onToast?.('Clipboard unavailable in this context', 'info');
      }
    });
    actionsSec.append(copyBtn);
    this.element.append(actionsSec);

    this.renderColorGroup(tokens.color);
    this.renderNumericGroup('Spacing', 'spacing', tokens.spacing);
    this.renderNumericGroup('Radius', 'radius', tokens.radius);
    this.renderNumericGroup('Font Size', 'fontSize', tokens.fontSize);
    this.renderAddTokenForm();
  }

  private renderColorGroup(colors: Record<string, string>): void {
    const sec = document.createElement('section');
    sec.className = 'meinter-panel-section';
    const header = document.createElement('div');
    header.className = 'meinter-section-header';
    header.textContent = 'Colors';
    sec.append(header);

    const entries = Object.entries(colors);
    if (entries.length === 0) {
      const muted = document.createElement('span');
      muted.className = 'meinter-field-label';
      muted.textContent = 'No color tokens defined.';
      sec.append(muted);
    }

    for (const [key, value] of entries) {
      const row = document.createElement('div');
      row.className = 'meinter-token-row';

      const swatch = document.createElement('input');
      swatch.type = 'color';
      swatch.className = 'meinter-color-swatch';
      swatch.value = /^#[0-9a-f]{6}$/i.test(value) ? value : '#d6aa62';
      swatch.addEventListener('change', () => {
        this.#controller.dispatch({
          type: 'SetToken',
          key: `color.${key}`,
          value: swatch.value,
        });
      });

      const keyEl = document.createElement('span');
      keyEl.className = 'meinter-token-key';
      keyEl.textContent = key;
      keyEl.title = `color.${key}`;

      const hexInput = document.createElement('input');
      hexInput.type = 'text';
      hexInput.className = 'meinter-input meinter-token-val';
      hexInput.value = value;
      hexInput.addEventListener('change', () => {
        const next = hexInput.value.trim();
        if (next) {
          this.#controller.dispatch({
            type: 'SetToken',
            key: `color.${key}`,
            value: next,
          });
        }
      });

      row.append(swatch, keyEl, hexInput);
      sec.append(row);
    }

    this.element.append(sec);
  }

  private renderNumericGroup(
    title: string,
    group: Exclude<TokenGroup, 'color'>,
    values: Record<string, number>,
  ): void {
    const sec = document.createElement('section');
    sec.className = 'meinter-panel-section';
    const header = document.createElement('div');
    header.className = 'meinter-section-header';
    header.textContent = title;
    sec.append(header);

    const entries = Object.entries(values);
    if (entries.length === 0) {
      const muted = document.createElement('span');
      muted.className = 'meinter-field-label';
      muted.textContent = `No ${title.toLowerCase()} tokens defined.`;
      sec.append(muted);
    }

    for (const [key, value] of entries) {
      const row = document.createElement('div');
      row.className = 'meinter-token-row';

      const keyEl = document.createElement('span');
      keyEl.className = 'meinter-token-key';
      keyEl.textContent = key;
      keyEl.title = `${group}.${key}`;

      const pxWrap = document.createElement('div');
      pxWrap.className = 'meinter-px-wrap meinter-token-val';
      const numInput = document.createElement('input');
      numInput.type = 'number';
      numInput.className = 'meinter-input';
      numInput.min = '0';
      numInput.value = String(value);
      numInput.addEventListener('change', () => {
        const next = Math.max(0, Number(numInput.value) || 0);
        this.#controller.dispatch({
          type: 'SetToken',
          key: `${group}.${key}`,
          value: next,
        });
      });

      const suffix = document.createElement('span');
      suffix.className = 'meinter-px-suffix';
      suffix.textContent = 'px';
      pxWrap.append(numInput, suffix);

      row.append(keyEl, pxWrap);
      sec.append(row);
    }

    this.element.append(sec);
  }

  private renderAddTokenForm(): void {
    const sec = document.createElement('section');
    sec.className = 'meinter-panel-section';
    const header = document.createElement('div');
    header.className = 'meinter-section-header';
    header.textContent = 'Add Token';
    sec.append(header);

    const groupSelect = document.createElement('select');
    groupSelect.className = 'meinter-select';
    for (const g of ['color', 'spacing', 'radius', 'fontSize'] as TokenGroup[]) {
      const opt = document.createElement('option');
      opt.value = g;
      opt.textContent = g;
      groupSelect.append(opt);
    }

    const keyInput = document.createElement('input');
    keyInput.type = 'text';
    keyInput.className = 'meinter-input';
    keyInput.placeholder = 'Token key (e.g. accent)';

    const valInput = document.createElement('input');
    valInput.type = 'text';
    valInput.className = 'meinter-input';
    valInput.value = '#d6aa62';

    groupSelect.addEventListener('change', () => {
      valInput.value = groupSelect.value === 'color' ? '#d6aa62' : '16';
    });

    const addBtn = document.createElement('button');
    addBtn.type = 'button';
    addBtn.className = 'meinter-btn meinter-btn-accent';
    addBtn.textContent = '+ Add Token';
    addBtn.addEventListener('click', () => {
      const key = keyInput.value.trim();
      const group = groupSelect.value as TokenGroup;
      if (!key) {
        this.#onToast?.('Enter a token key name first', 'error');
        return;
      }
      const rawVal = valInput.value.trim();
      const value = group === 'color' ? (rawVal || '#d6aa62') : Math.max(0, Number(rawVal) || 0);
      this.#controller.dispatch({
        type: 'SetToken',
        key: `${group}.${key}`,
        value,
      });
    });

    const grid = document.createElement('div');
    grid.className = 'meinter-grid-2';
    grid.append(groupSelect, valInput);
    sec.append(grid, keyInput, addBtn);
    this.element.append(sec);
  }
}
