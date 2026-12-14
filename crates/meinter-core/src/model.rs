use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::tokens::{TokenOr, TokenRegistry};

pub const SCHEMA_VERSION: &str = "1.0";
pub const FILE_EXTENSION: &str = ".meinter";
pub type NodeId = String;
pub type Fill = TokenOr<String>;
pub type Radius = TokenOr<f32>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Document {
    pub schema_version: String,
    pub root_id: NodeId,
    #[serde(deserialize_with = "crate::codec::unique_nodes")]
    pub nodes: BTreeMap<NodeId, Node>,
    pub tokens: TokenRegistry,
}

impl Default for Document {
    fn default() -> Self {
        let root_id = "root".to_owned();
        let mut root = NodeSpec::new(&root_id, NodeKind::Frame);
        root.props.width = 1280.0;
        root.props.height = 720.0;
        Self {
            schema_version: SCHEMA_VERSION.to_owned(),
            nodes: BTreeMap::from([(root_id.clone(), root.into())]),
            root_id,
            tokens: TokenRegistry::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeKind {
    Frame,
    Rect,
    Ellipse,
    Text,
    Image,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LayoutMode {
    #[default]
    Free,
    FlexRow,
    FlexCol,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SizingMode {
    #[default]
    Fixed,
    Hug,
    Fill,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Sizing {
    pub width_mode: SizingMode,
    pub height_mode: SizingMode,
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Padding {
    pub top: TokenOr<f32>,
    pub right: TokenOr<f32>,
    pub bottom: TokenOr<f32>,
    pub left: TokenOr<f32>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AlignItems {
    #[default]
    Start,
    Center,
    End,
    Stretch,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JustifyContent {
    #[default]
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// A color-only stroke uses the default width of one pixel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Stroke {
    Color(Fill),
    Styled(StrokeStyle),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StrokeStyle {
    pub color: Fill,
    pub width: TokenOr<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TextProps {
    pub content: String,
    pub font_family: String,
    pub font_size: TokenOr<f32>,
    pub font_weight: u16,
    pub line_height: f32,
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NodeProps {
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub layout_mode: LayoutMode,
    pub gap: TokenOr<f32>,
    pub padding: Padding,
    pub align_items: AlignItems,
    pub justify_content: JustifyContent,
    pub sizing: Sizing,
    pub fill: Option<Fill>,
    pub stroke: Option<Stroke>,
    pub radius: Option<Radius>,
    pub text: Option<TextProps>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NodeSpec {
    pub id: NodeId,
    pub kind: NodeKind,
    #[serde(flatten)]
    pub props: NodeProps,
}

impl NodeSpec {
    pub fn new(id: impl Into<NodeId>, kind: NodeKind) -> Self {
        Self {
            id: id.into(),
            kind,
            props: NodeProps::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub kind: NodeKind,
    pub children: Vec<NodeId>,
    #[serde(flatten)]
    pub props: NodeProps,
}

impl From<NodeSpec> for Node {
    fn from(spec: NodeSpec) -> Self {
        Self {
            id: spec.id,
            kind: spec.kind,
            children: Vec::new(),
            props: spec.props,
        }
    }
}
