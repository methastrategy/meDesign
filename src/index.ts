/**
 * @file meInter
 * meInter — UI/UX Prototyping & Design Systems
 * Part of meApps Creative & Document Suite
 */

import { StudioShell } from '@mecraft/studio-shell';
import { CanvasController } from './canvas/canvas-controller.js';
import {
  formatTokensAsCss,
  openMeInterFile,
  readDroppedMeInterFile,
  saveMeInterFile,
  type MeInterFileHandle,
} from './storage/meinter-file.js';
import { InspectorPanel } from './studio/inspector-panel.js';
import { LayersPanel } from './studio/layers-panel.js';
import { TokensPanel } from './studio/tokens-panel.js';
import { openExportModal } from './studio/export-modal.js';

export { MeInterWasmBridge } from './engine/wasm-bridge.js';
export type { MeInterRenderer } from './engine/wasm-bridge.js';
export type * from './engine/meinter-types.js';

export const APP_METADATA = {
  id: 'meinter',
  name: 'meInter',
  title: 'meInter — UI/UX Prototyping & Design Systems',
  tagline: 'UI/UX Prototyping & Design Systems',
  route: '/meinter/',
  category: 'VECTOR_DESIGN',
  version: '1.0.0',
  status: 'production',
  inspiredBy: 'Figma / Penpot (penpot/penpot)',
  supportedExtensions: ['.meinter', '.design', '.fig', '.penpot'],
  privacyInvariant: '100% In-Device RAM Privacy (Zero-Cloud Upload)',
} as const;

export function getAppInfo() {
  return APP_METADATA;
}

export function createStudioShell(target?: HTMLElement | string): StudioShell {
  const canvas = new CanvasController();
  const layersPanel = new LayersPanel(canvas);
  const inspectorPanel = new InspectorPanel(canvas);
  let shellRef: StudioShell | undefined;

  const notify = (msg: string, type: 'info' | 'success' | 'error' = 'info') => {
    shellRef?.toast(msg, { type });
  };

  const tokensPanel = new TokensPanel(canvas, notify);
  tokensPanel.element.hidden = true;

  const rightHost = document.createElement('div');
  rightHost.className = 'meinter-right-host';
  rightHost.append(inspectorPanel.element, tokensPanel.element);

  let activeFileHandle: MeInterFileHandle | undefined;

  const handleNew = () => {
    try {
      canvas.newDocument();
      activeFileHandle = undefined;
      notify('Created new .meinter document', 'info');
    } catch (error) {
      notify(error instanceof Error ? error.message : String(error), 'error');
    }
  };

  const handleOpen = async () => {
    try {
      const opened = await openMeInterFile();
      if (!opened) return;
      canvas.loadDocumentJson(opened.content, opened.name);
      activeFileHandle = opened.handle;
      notify(`Opened ${opened.name}`, 'success');
    } catch (error) {
      notify(`Failed to open file: ${error instanceof Error ? error.message : String(error)}`, 'error');
    }
  };

  const handleSave = async (forceSaveAs = false) => {
    try {
      const snap = canvas.getSnapshot();
      const json = canvas.exportDocumentJson();
      const suggested = snap?.fileName ?? 'untitled.meinter';
      const saved = await saveMeInterFile(json, activeFileHandle, suggested, forceSaveAs);
      if (!saved) return;
      activeFileHandle = saved.handle ?? activeFileHandle;
      canvas.markSaved(saved.name);
      notify(`Saved ${saved.name}`, 'success');
    } catch (error) {
      notify(`Failed to save file: ${error instanceof Error ? error.message : String(error)}`, 'error');
    }
  };

  const handleDropFiles = async (files: File[]) => {
    const file = files.find((f) => /\.(meinter|json)$/i.test(f.name));
    if (!file) {
      notify('Drop a .meinter or .json document file to open it', 'info');
      return;
    }
    try {
      const opened = await readDroppedMeInterFile(file);
      canvas.loadDocumentJson(opened.content, opened.name);
      activeFileHandle = undefined;
      notify(`Opened ${opened.name}`, 'success');
    } catch (error) {
      notify(`Invalid .meinter file: ${error instanceof Error ? error.message : String(error)}`, 'error');
    }
  };

  const handleExportCss = async () => {
    const snap = canvas.getSnapshot();
    if (!snap) return;
    const css = formatTokensAsCss(snap.doc.tokens);
    try {
      await navigator.clipboard.writeText(css);
      notify('Exported Design Tokens (CSS) to clipboard', 'success');
    } catch {
      notify('Design Tokens CSS ready (clipboard unavailable)', 'info');
    }
  };

  const shell = new StudioShell({
    appId: APP_METADATA.id,
    appName: APP_METADATA.name,
    appTag: 'Design Studio',
    version: '1.0.0',
    documentTitle: APP_METADATA.title,
    theme: 'luxury-dark',
    menu: [
      {
        id: 'file',
        label: 'File',
        items: [
          { id: 'new-doc', label: 'New Document', action: handleNew },
          { id: 'open-doc', label: 'Open (.meinter)...', shortcut: 'Ctrl+O', action: () => void handleOpen() },
          { id: 'save-doc', label: 'Save', shortcut: 'Ctrl+S', action: () => void handleSave(false) },
          { id: 'save-as-doc', label: 'Save As...', shortcut: 'Ctrl+Shift+S', action: () => void handleSave(true) },
          { id: 'div-file', label: '', divider: true },
          {
            id: 'export-design',
            label: 'Export (SVG / PNG / HTML / Tailwind)...',
            shortcut: 'Ctrl+Shift+E',
            action: () => { if (shellRef) openExportModal(shellRef, canvas, notify); },
          },
          { id: 'export-css', label: 'Export Design Tokens (CSS)', action: () => void handleExportCss() },
        ],
      },
      {
        id: 'edit',
        label: 'Edit',
        items: [
          { id: 'undo', label: 'Undo', shortcut: 'Ctrl+Z', action: () => canvas.dispatch({ type: 'Undo' }) },
          { id: 'redo', label: 'Redo', shortcut: 'Ctrl+Shift+Z', action: () => canvas.dispatch({ type: 'Redo' }) },
          {
            id: 'delete-selected',
            label: 'Delete Selected',
            shortcut: 'Del',
            action: () => {
              const sel = canvas.getSnapshot()?.selection ?? [];
              if (sel.length > 0) {
                canvas.dispatch({ type: 'DeleteNodes', node_ids: sel });
              }
            },
          },
        ],
      },
    ],
    ribbon: [
      {
        id: 'tools',
        tools: [
          { id: 'select', label: 'Select (V)', active: true, action: () => canvas.chooseTool('select') },
          { id: 'frame', label: 'Frame (F)', action: () => canvas.chooseTool('frame') },
          { id: 'rect', label: 'Rectangle (R)', action: () => canvas.chooseTool('rect') },
          { id: 'ellipse', label: 'Ellipse (O)', action: () => canvas.chooseTool('ellipse') },
          { id: 'text', label: 'Text (T)', action: () => canvas.chooseTool('text') },
          { id: 'autolayout', label: 'Auto-Layout (A)', disabled: true, action: () => canvas.toggleAutoLayout() },
          { id: 'export', label: 'Export', action: () => { if (shellRef) openExportModal(shellRef, canvas, notify); } },
        ],
      },
    ],
    panes: {
      left: {
        title: 'Layers',
        initialWidth: 232,
        minWidth: 180,
        collapsible: true,
        content: layersPanel.element,
      },
      center: {
        content: canvas.element,
        onDropFiles: (files) => void handleDropFiles(files),
      },
      right: {
        title: 'Properties',
        initialWidth: 284,
        minWidth: 220,
        collapsible: true,
        activeTabId: 'inspector',
        tabs: [
          { id: 'inspector', label: 'Inspector' },
          { id: 'tokens', label: 'Tokens' },
        ],
        onTabChange: (tabId) => {
          inspectorPanel.element.hidden = tabId !== 'inspector';
          tokensPanel.element.hidden = tabId !== 'tokens';
        },
        content: rightHost,
      },
    },
    statusBar: {
      showPrivacyBadge: true,
      items: [{ id: 'status-msg', content: 'Loading canvas' }],
    },
    update: {
      currentVersion: '1.0.0',
      latestVersion: '1.0.0',
      releaseDate: '2026-11-23',
      changelog: [
        'Initialized with centralized @mecraft/studio-shell standard',
        '3-Pane professional desktop cockpit layout',
        '100% In-Device RAM Privacy verification',
      ],
    },
  });

  shellRef = shell;
  shell.getRootElement().classList.add('meinter-studio');

  window.addEventListener('keydown', (event) => {
    if (!(event.ctrlKey || event.metaKey)) return;
    const key = event.key.toLowerCase();
    if (key === 's') {
      event.preventDefault();
      void handleSave(event.shiftKey);
    } else if (key === 'o') {
      event.preventDefault();
      void handleOpen();
    } else if (key === 'e' && event.shiftKey) {
      event.preventDefault();
      openExportModal(shell, canvas, notify);
    }
  });

  if (target) shell.mount(target);
  void canvas.connect(shell);
  return shell;
}
