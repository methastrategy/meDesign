import type { CanvasController, CanvasSnapshot } from '../canvas/canvas-controller.js';
import type { Node, NodeId, NodeKind } from '../engine/meinter-types.js';
import './panels.css';

const KIND_GLYPH: Record<NodeKind, string> = {
  Frame: '❖',
  Rect: '□',
  Ellipse: '○',
  Text: 'T',
  Image: '▣',
};

export class LayersPanel {
  readonly element = document.createElement('div');
  readonly #controller: CanvasController;
  readonly #collapsed = new Set<NodeId>();
  #snapshot?: CanvasSnapshot;
  #editingId: NodeId | null = null;

  constructor(controller: CanvasController) {
    this.#controller = controller;
    this.element.className = 'meinter-panel meinter-layers-panel';
    this.#controller.subscribe((snapshot) => {
      this.#snapshot = snapshot;
      this.render();
    });
  }

  private render(): void {
    const snap = this.#snapshot;
    this.element.innerHTML = '';

    if (!snap) {
      this.element.innerHTML = '<div class="meinter-panel-empty">Loading layers…</div>';
      return;
    }

    const root = snap.doc.nodes[snap.doc.rootId];
    if (!root || root.children.length === 0) {
      const empty = document.createElement('div');
      empty.className = 'meinter-panel-empty';
      empty.textContent = 'No layers yet. Use Frame (F), Rect (R), Ellipse (O), or Text (T) to create elements.';
      this.element.append(empty);
      return;
    }

    const list = document.createElement('div');
    list.className = 'meinter-layer-list';
    list.setAttribute('role', 'tree');
    for (const childId of root.children) {
      this.appendNodeRow(list, childId, root.id, 0, root.children);
    }
    this.element.append(list);
  }

  private appendNodeRow(
    container: HTMLElement,
    nodeId: NodeId,
    parentId: NodeId,
    depth: number,
    siblings: NodeId[],
  ): void {
    const snap = this.#snapshot;
    if (!snap) return;
    const node: Node | undefined = snap.doc.nodes[nodeId];
    if (!node) return;

    const isSelected = snap.selection.includes(nodeId);
    const hasChildren = node.children.length > 0;
    const isCollapsed = this.#collapsed.has(nodeId);

    const row = document.createElement('div');
    row.className = `meinter-layer-row${isSelected ? ' selected' : ''}`;
    row.style.paddingLeft = `${6 + depth * 14}px`;
    row.setAttribute('role', 'treeitem');
    row.setAttribute('aria-selected', String(isSelected));
    row.tabIndex = 0;

    const toggle = document.createElement('button');
    toggle.type = 'button';
    toggle.className = 'meinter-layer-toggle';
    toggle.textContent = hasChildren ? (isCollapsed ? '▸' : '▾') : '';
    toggle.disabled = !hasChildren;
    toggle.setAttribute('aria-label', isCollapsed ? 'Expand layer' : 'Collapse layer');
    toggle.addEventListener('click', (event) => {
      event.stopPropagation();
      if (!hasChildren) return;
      if (this.#collapsed.has(nodeId)) this.#collapsed.delete(nodeId);
      else this.#collapsed.add(nodeId);
      this.render();
    });

    const glyph = document.createElement('span');
    glyph.className = 'meinter-layer-glyph';
    glyph.textContent = KIND_GLYPH[node.kind];

    row.append(toggle, glyph);

    if (this.#editingId === nodeId) {
      const input = document.createElement('input');
      input.type = 'text';
      input.className = 'meinter-input';
      input.value = node.name;
      const commit = (save: boolean) => {
        if (this.#editingId !== nodeId) return;
        this.#editingId = null;
        const nextName = input.value.trim();
        if (save && nextName && nextName !== node.name) {
          this.#controller.dispatch({
            type: 'UpdateProps',
            node_id: nodeId,
            patch: { name: nextName },
          });
        } else {
          this.render();
        }
      };
      input.addEventListener('click', (e) => e.stopPropagation());
      input.addEventListener('blur', () => commit(true));
      input.addEventListener('keydown', (e) => {
        if (e.key === 'Enter') {
          e.preventDefault();
          commit(true);
        } else if (e.key === 'Escape') {
          e.preventDefault();
          commit(false);
        }
      });
      row.append(input);
      requestAnimationFrame(() => {
        input.focus();
        input.select();
      });
    } else {
      const nameEl = document.createElement('span');
      nameEl.className = 'meinter-layer-name';
      nameEl.textContent = node.name;
      nameEl.title = `${node.name} (${node.kind})`;
      nameEl.addEventListener('dblclick', (event) => {
        event.stopPropagation();
        this.#editingId = nodeId;
        this.render();
      });
      row.append(nameEl);
    }

    const actions = document.createElement('div');
    actions.className = 'meinter-layer-actions';

    const idx = siblings.indexOf(nodeId);
    const upBtn = document.createElement('button');
    upBtn.type = 'button';
    upBtn.className = 'meinter-btn meinter-btn-icon';
    upBtn.textContent = '↑';
    upBtn.title = 'Move layer up';
    upBtn.disabled = idx <= 0;
    upBtn.addEventListener('click', (event) => {
      event.stopPropagation();
      if (idx > 0) {
        this.#controller.dispatch({
          type: 'ReparentNode',
          node_id: nodeId,
          new_parent_id: parentId,
          index: idx - 1,
        });
      }
    });

    const downBtn = document.createElement('button');
    downBtn.type = 'button';
    downBtn.className = 'meinter-btn meinter-btn-icon';
    downBtn.textContent = '↓';
    downBtn.title = 'Move layer down';
    downBtn.disabled = idx < 0 || idx >= siblings.length - 1;
    downBtn.addEventListener('click', (event) => {
      event.stopPropagation();
      if (idx >= 0 && idx < siblings.length - 1) {
        this.#controller.dispatch({
          type: 'ReparentNode',
          node_id: nodeId,
          new_parent_id: parentId,
          index: idx + 1,
        });
      }
    });

    const delBtn = document.createElement('button');
    delBtn.type = 'button';
    delBtn.className = 'meinter-btn meinter-btn-icon meinter-btn-danger';
    delBtn.textContent = '✕';
    delBtn.title = 'Delete layer';
    delBtn.addEventListener('click', (event) => {
      event.stopPropagation();
      this.#controller.dispatch({
        type: 'DeleteNodes',
        node_ids: [nodeId],
      });
    });

    actions.append(upBtn, downBtn, delBtn);
    row.append(actions);

    row.addEventListener('click', (event) => {
      if (event.shiftKey) {
        const next = isSelected
          ? snap.selection.filter((id) => id !== nodeId)
          : [...snap.selection, nodeId];
        this.#controller.selectNodes(next);
      } else {
        this.#controller.selectNodes([nodeId]);
      }
    });

    container.append(row);

    if (hasChildren && !isCollapsed) {
      for (const childId of node.children) {
        this.appendNodeRow(container, childId, nodeId, depth + 1, node.children);
      }
    }
  }
}
