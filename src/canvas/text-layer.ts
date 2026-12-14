import type {
  CameraState, ComputedLayout, ComputedRect, Document as SceneDocument, Node, NodeId,
} from '../engine/meinter-types.js';
import { textProps } from './starter.js';

export class TextLayer {
  readonly element = document.createElement('div');
  #labels = new Map<NodeId, HTMLDivElement>();
  #document?: SceneDocument;
  #layout?: ComputedLayout;
  #editor?: { id: NodeId; element: HTMLTextAreaElement; finish: () => void };

  constructor() {
    this.element.className = 'meinter-text-layer';
  }

  frame(doc: SceneDocument, layout: ComputedLayout, camera: CameraState): void {
    this.element.style.transform = `translate(${camera.panX}px, ${camera.panY}px) scale(${camera.zoom})`;
    if (doc === this.#document && layout === this.#layout) return;
    this.#document = doc;
    this.#layout = layout;

    const previous = this.#labels;
    const next = new Map<NodeId, HTMLDivElement>();
    const structuralChange = doc.nodes !== this.elementNodes;
    this.elementNodes = doc.nodes;
    const stack = [doc.rootId];
    while (stack.length) {
      const node = doc.nodes[stack.pop()!];
      stack.push(...node.children.slice().reverse());
      const bounds = layout[node.id];
      if (node.kind !== 'Text' || !bounds) continue;
      const label = previous.get(node.id) ?? document.createElement('div');
      label.className = 'meinter-text-node';
      label.dataset.nodeId = node.id;
      label.hidden = this.#editor?.id === node.id;
      const content = node.text?.content ?? '';
      if (label.textContent !== content) label.textContent = content;
      this.styleNode(label, node, bounds, doc);
      next.set(node.id, label);
      if (structuralChange || !label.isConnected) {
        this.element.insertBefore(label, this.#editor?.element ?? null);
      }
    }
    for (const [id, label] of previous) if (!next.has(id)) label.remove();
    this.#labels = next;
    if (this.#editor) {
      const { id, element } = this.#editor;
      if (doc.nodes[id] && layout[id]) this.styleNode(element, doc.nodes[id], layout[id], doc);
      else this.finish();
    }
  }

  private elementNodes?: SceneDocument['nodes'];

  edit(node: Node, bounds: ComputedRect, doc: SceneDocument, onCommit: (content: string) => void): void {
    if (this.#editor?.id === node.id) return;
    this.finish();
    const element = document.createElement('textarea');
    const content = node.text?.content ?? '';
    element.className = 'meinter-text-node meinter-text-editor';
    element.setAttribute('aria-label', node.name || 'Edit canvas text');
    element.value = content;
    element.spellcheck = false;
    this.styleNode(element, node, bounds, doc);
    const finish = () => {
      if (this.#editor?.element !== element) return;
      this.#editor = undefined;
      element.remove();
      const label = this.#labels.get(node.id);
      if (label) label.hidden = false;
      if (element.value !== content) onCommit(element.value);
    };
    this.#editor = { id: node.id, element, finish };
    const label = this.#labels.get(node.id);
    if (label) label.hidden = true;
    this.element.append(element);
    element.addEventListener('blur', finish);
    element.addEventListener('keydown', (event) => {
      if (event.isComposing) return;
      if (event.key === 'Escape' || (event.key === 'Enter' && (event.ctrlKey || event.metaKey))) {
        event.preventDefault();
        finish();
        this.element.parentElement?.focus({ preventScroll: true });
      }
    });
    element.focus({ preventScroll: true });
    element.setSelectionRange(content.length, content.length);
  }

  finish(): void { this.#editor?.finish(); }

  private styleNode(element: HTMLElement, node: Node, bounds: ComputedRect, doc: SceneDocument): void {
    const text = node.text ?? textProps('');
    const size = typeof text.fontSize === 'number'
      ? text.fontSize : doc.tokens.fontSize[text.fontSize.$token.slice('fontSize.'.length)];
    const fill = typeof node.fill === 'string'
      ? node.fill : node.fill && doc.tokens.color[node.fill.$token.slice('color.'.length)];
    Object.assign(element.style, {
      left: `${bounds.x}px`, top: `${bounds.y}px`,
      width: `${bounds.width}px`, height: `${bounds.height}px`,
      fontSize: `${size ?? 22}px`, fontWeight: String(text.fontWeight),
      lineHeight: String(text.lineHeight), color: fill || '',
    });
  }
}
