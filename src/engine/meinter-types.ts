export type NodeId = string;
export type NodeKind = 'Frame' | 'Rect' | 'Ellipse' | 'Text' | 'Image';
export type LayoutMode = 'free' | 'flex-row' | 'flex-col';
export type SizingMode = 'fixed' | 'hug' | 'fill';
export type AlignItems = 'start' | 'center' | 'end' | 'stretch';
export type JustifyContent = 'start' | 'center' | 'end' | 'space-between' | 'space-around' | 'space-evenly';

export interface TokenReference {
  $token: string;
}

export type TokenOr<T> = T | TokenReference;
export type TokenValue = string | number;
export type Fill = TokenOr<string>;
export type Radius = TokenOr<number>;
export type Stroke = Fill | { color: Fill; width: TokenOr<number> };

export interface TokenRegistry {
  color: Record<string, string>;
  spacing: Record<string, number>;
  radius: Record<string, number>;
  fontSize: Record<string, number>;
}

export interface Sizing {
  widthMode: SizingMode;
  heightMode: SizingMode;
}

export interface Padding {
  top: TokenOr<number>;
  right: TokenOr<number>;
  bottom: TokenOr<number>;
  left: TokenOr<number>;
}

export interface TextProps {
  content: string;
  fontFamily: string;
  fontSize: TokenOr<number>;
  fontWeight: number;
  lineHeight: number;
}

export interface NodeProps {
  name: string;
  x: number;
  y: number;
  width: number;
  height: number;
  layoutMode: LayoutMode;
  gap: TokenOr<number>;
  padding: Padding;
  alignItems: AlignItems;
  justifyContent: JustifyContent;
  sizing: Sizing;
  fill: Fill | null;
  stroke: Stroke | null;
  radius: Radius | null;
  text: TextProps | null;
}

/** Omitted fields retain their values. Padding and sizing replace their whole objects. */
export type NodePatch = Partial<Omit<NodeProps, 'padding' | 'sizing'>> & {
  padding?: Partial<Padding>;
  sizing?: Partial<Sizing>;
};

export type NodeSpec = NodePatch & { id: NodeId; kind: NodeKind };

export interface Node extends NodeProps {
  id: NodeId;
  kind: NodeKind;
  children: NodeId[];
}

export interface Document {
  schemaVersion: '1.0';
  rootId: NodeId;
  nodes: Record<NodeId, Node>;
  tokens: TokenRegistry;
}

export type Command =
  | { type: 'CreateNode'; parent_id?: NodeId | null; node: NodeSpec; index?: number | null }
  | { type: 'UpdateProps'; node_id: NodeId; patch: NodePatch }
  | { type: 'MoveNodes'; node_ids: NodeId[]; dx: number; dy: number }
  | { type: 'ReparentNode'; node_id: NodeId; new_parent_id: NodeId; index?: number | null }
  | { type: 'DeleteNodes'; node_ids: NodeId[] }
  | { type: 'SetToken'; key: string; value: TokenValue }
  | { type: 'Undo' }
  | { type: 'Redo' };

export interface ComputedRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export type ComputedLayout = Record<NodeId, ComputedRect>;

export type CanvasTheme = 'dark' | 'light';
export type RendererBackend = 'webgpu' | 'webgl2' | 'native';
export type ResizeHandle = 'NW' | 'N' | 'NE' | 'E' | 'SE' | 'S' | 'SW' | 'W';

export interface CameraState {
  panX: number;
  panY: number;
  zoom: number;
}

export interface SnapGuide {
  axis: 'horizontal' | 'vertical';
  position: number;
  start: number;
  end: number;
}

export interface SnapResult {
  dx: number;
  dy: number;
  guides: SnapGuide[];
}

export interface ResizeResult {
  rect: ComputedRect;
  guides: SnapGuide[];
}

export interface OverlayState {
  camera: CameraState;
  theme: CanvasTheme;
  selection: NodeId[];
  showHandles: boolean;
  marquee: ComputedRect | null;
  guides: SnapGuide[];
}
