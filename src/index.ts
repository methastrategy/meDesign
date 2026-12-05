/**
 * @file meDesign (medesign)
 * meDesign Studio — UI/UX Prototyping & Curated Design Suite
 * Part of meCraft Creative & Document Suite
 */

import { StudioShell } from '@mecraft/studio-shell';

export const APP_METADATA = {
  id: 'medesign',
  name: 'meDesign',
  title: 'meDesign Studio — UI/UX Prototyping & Curated Design Suite',
  tagline: 'UI/UX Prototyping & Curated Design Suite',
  category: 'VECTOR_DESIGN',
  version: '1.0.0',
  status: 'preview',
  inspiredBy: 'Figma / Penpot (penpot/penpot)',
  supportedExtensions: [".design",".fig",".penpot"],
  privacyInvariant: '100% In-Device RAM Privacy (Zero-Cloud Upload)'
} as const;

export function getAppInfo() {
  return APP_METADATA;
}

export function createStudioShell(target?: HTMLElement | string): StudioShell {
  const shell = new StudioShell({
    appId: 'medesign',
    appName: 'meDesign',
    appTag: 'Preview',
    showUpdateBtn: false,
    autoSteamStartup: false,
    version: '1.0.0',
    documentTitle: 'meDesign Studio — UI/UX Prototyping & Curated Design Suite',
    theme: 'luxury-dark',
    menu: [
    {
        "id": "file",
        "disabled": true,
        "label": "File",
        "items": [
            {
                "id": "export-css",
                "disabled": true,
                "label": "Export Design Tokens (CSS)"
            }
        ]
    }
],
    ribbon: [
    {
        "id": "tools",
        "tools": [
            {
                "id": "frame",
                "disabled": true,
                "label": "Frame (F)"
            },
            {
                "id": "rect",
                "disabled": true,
                "label": "Rectangle"
            },
            {
                "id": "text",
                "disabled": true,
                "label": "Text"
            },
            {
                "id": "autolayout",
                "disabled": true,
                "label": "Auto-Layout"
            }
        ]
    }
],
    panes: {
      left: {
        title: 'Layers & Artboards',
        initialWidth: 200,
        minWidth: 140,
        collapsible: true,
        content: "<div style=\"padding: 10px; font-size: 11px; color: #f1f5f9;\">❖ Frame: Landing_Hero_Desktop</div>"
      },
      center: {
        content: "<div style=\"display: flex; align-items: center; justify-content: center; width: 100%; height: 100%; background: #0b0d14; color: #f1f5f9;\">Preview • Infinite Canvas Viewport sample</div>"
      },
      right: {
        title: 'Design Tokens',
        initialWidth: 260,
        minWidth: 180,
        collapsible: true,
        content: "<div style=\"padding: 10px; font-size: 11px; color: #94a3b8;\">Auto-Layout: Horizontal · Gap: 16px</div>"
      }
    },
    statusBar: {
      showPrivacyBadge: true,
      items: [
    {
        "id": "status-msg",
        "content": "meDesign Studio Ready"
    }
]
    }
  });

  if (target) {
    shell.mount(target);
  }

  return shell;
}
