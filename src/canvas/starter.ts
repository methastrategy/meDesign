import type { MeInterWasmBridge } from '../engine/wasm-bridge.js';
import type { NodeSpec, TextProps } from '../engine/meinter-types.js';

export const canvasFont = 'IBM Plex Sans Thai, Plus Jakarta Sans, sans-serif';

export function textProps(content: string, fontSize = 22, fontWeight = 500, lineHeight = 1.55): TextProps {
  return { content, fontFamily: canvasFont, fontSize, fontWeight, lineHeight };
}

const frame: NodeSpec = {
  id: 'specimen', kind: 'Frame', name: 'Bangkok Type Specimen', x: 0, y: 0,
  width: 640, height: 416, fill: '#20201f', radius: 18, stroke: '#746046',
};

const marks: NodeSpec[] = [
  { id: 'specimen-card', kind: 'Rect', name: 'Type card', x: 32, y: 178, width: 576, height: 206,
    fill: '#f0e6d2', radius: 12 },
  { id: 'badge', kind: 'Ellipse', name: 'Brass badge', x: 511, y: 42, width: 84, height: 84,
    fill: '#d6aa62' },
  { id: 'badge-counter', kind: 'Ellipse', name: 'Badge counter', x: 530, y: 61, width: 46, height: 46,
    fill: '#20201f', stroke: '#f3ce89' },
  { id: 'rule', kind: 'Rect', name: 'Divider', x: 56, y: 322, width: 528, height: 1, fill: '#b6a384' },
  { id: 'kicker', kind: 'Text', name: 'Specimen title', x: 32, y: 32, width: 440, height: 30,
    fill: '#d6aa62', text: textProps('BANGKOK TYPE STUDIO', 16, 600) },
  { id: 'title', kind: 'Text', name: 'Thai headline', x: 32, y: 63, width: 458, height: 72,
    fill: '#faf2df', text: textProps('ตัวอักษรมีชีวิต', 48, 700, 1.34) },
  { id: 'subtitle', kind: 'Text', name: 'English subtitle', x: 34, y: 130, width: 450, height: 36,
    fill: '#d0c7b6', text: textProps('Type in two scripts', 20) },
  { id: 'thai-sample', kind: 'Text', name: 'Thai sample', x: 56, y: 198, width: 528, height: 58,
    fill: '#292218', text: textProps('เสียงของตัวอักษร', 36, 700, 1.4) },
  { id: 'latin-sample', kind: 'Text', name: 'Latin sample', x: 56, y: 261, width: 528, height: 50,
    fill: '#292218', text: textProps('The sound of type', 33, 600, 1.4) },
  { id: 'mixed-sample', kind: 'Text', name: 'Mixed script sample', x: 56, y: 338, width: 528, height: 31,
    fill: '#544735', text: textProps('กรุงเทพฯ  /  Bangkok', 17, 500) },
];

export function seedStarter(bridge: MeInterWasmBridge): void {
  if (Object.keys(bridge.getState().nodes).length !== 1) return;
  bridge.dispatch({ type: 'CreateNode', node: frame });
  for (const node of marks) bridge.dispatch({ type: 'CreateNode', parent_id: frame.id, node });
  // Load the starter document as the baseline so Undo starts with the first edit.
  bridge.loadMeInter(bridge.exportMeInter());
}
