/**
 * @file meInter
 * meInter — UI/UX Prototyping & Design Systems
 * Part of meApps Creative & Document Suite
 */

import { StudioShell } from '@mecraft/studio-shell';
import { CanvasController } from './canvas/canvas-controller.js';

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
  supportedExtensions: [".meinter",".design",".fig",".penpot"],
  privacyInvariant: '100% In-Device RAM Privacy (Zero-Cloud Upload)'
} as const;

export function getAppInfo() {
  return APP_METADATA;
}

export function createStudioShell(target?: HTMLElement | string): StudioShell {
  const canvas = new CanvasController();
  const shell = new StudioShell({
    appId: APP_METADATA.id,
    appName: APP_METADATA.name,
    appTag: 'Design Studio',
    version: '1.0.0',
    documentTitle: APP_METADATA.title,
    theme: 'luxury-dark',
    menu: [
    {
        "id": "file",
        "label": "File",
        "items": [
            {
                "id": "export-css",
                "label": "Export Design Tokens (CSS)"
            }
        ]
    }
],
    ribbon: [{
      id: 'tools',
      tools: [
        { id: 'select', label: 'Select (V)', active: true, action: () => canvas.chooseTool('select') },
        { id: 'frame', label: 'Frame (F)', action: () => canvas.chooseTool('frame') },
        { id: 'rect', label: 'Rectangle (R)', action: () => canvas.chooseTool('rect') },
        { id: 'ellipse', label: 'Ellipse (O)', action: () => canvas.chooseTool('ellipse') },
        { id: 'text', label: 'Text (T)', action: () => canvas.chooseTool('text') },
        { id: 'autolayout', label: 'Auto-Layout (A)', disabled: true, action: () => canvas.toggleAutoLayout() },
      ],
    }],
    panes: { center: { content: canvas.element } },
    statusBar: {
      showPrivacyBadge: true,
      items: [{ id: 'status-msg', content: 'Loading canvas' }]
    },
    update: {
      currentVersion: '1.0.0',
      latestVersion: '1.0.0',
      releaseDate: '2026-11-23',
      changelog: [
        'Initialized with centralized @mecraft/studio-shell standard',
        '3-Pane professional desktop cockpit layout',
        '100% In-Device RAM Privacy verification'
      ]
    }
  });

  shell.getRootElement().classList.add('meinter-studio');
  if (target) shell.mount(target);
  void canvas.connect(shell);
  return shell;
}
