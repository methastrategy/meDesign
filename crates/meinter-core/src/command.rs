use std::collections::BTreeSet;

use serde::{Deserialize, Deserializer, Serialize};

use crate::{
    codec::validate, AlignItems, Document, Error, Fill, JustifyContent, LayoutMode, Node, NodeId,
    NodeKind, NodeProps, NodeSpec, Padding, Radius, Sizing, Stroke, TextProps, TokenOr, TokenValue,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum Command {
    CreateNode {
        parent_id: Option<NodeId>,
        node: NodeSpec,
        index: Option<usize>,
    },
    UpdateProps {
        node_id: NodeId,
        patch: NodePatch,
    },
    MoveNodes {
        node_ids: Vec<NodeId>,
        dx: f32,
        dy: f32,
    },
    ReparentNode {
        node_id: NodeId,
        new_parent_id: NodeId,
        index: Option<usize>,
    },
    DeleteNodes {
        node_ids: Vec<NodeId>,
    },
    SetToken {
        key: String,
        value: TokenValue,
    },
    Undo,
    Redo,
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct NodePatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout_mode: Option<LayoutMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gap: Option<TokenOr<f32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding: Option<Padding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align_items: Option<AlignItems>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub justify_content: Option<JustifyContent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sizing: Option<Sizing>,
    #[serde(deserialize_with = "nullable", skip_serializing_if = "Option::is_none")]
    pub fill: Option<Option<Fill>>,
    #[serde(deserialize_with = "nullable", skip_serializing_if = "Option::is_none")]
    pub stroke: Option<Option<Stroke>>,
    #[serde(deserialize_with = "nullable", skip_serializing_if = "Option::is_none")]
    pub radius: Option<Option<Radius>>,
    #[serde(deserialize_with = "nullable", skip_serializing_if = "Option::is_none")]
    pub text: Option<Option<TextProps>>,
}

// An omitted property leaves the current value intact. Explicit null clears it.
fn nullable<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<Option<T>>, D::Error> {
    Option::deserialize(deserializer).map(Some)
}

impl NodePatch {
    fn apply(self, props: &mut NodeProps) {
        *props = NodeProps {
            name: self.name.unwrap_or_else(|| std::mem::take(&mut props.name)),
            x: self.x.unwrap_or(props.x),
            y: self.y.unwrap_or(props.y),
            width: self.width.unwrap_or(props.width),
            height: self.height.unwrap_or(props.height),
            layout_mode: self.layout_mode.unwrap_or(props.layout_mode),
            gap: self.gap.unwrap_or_else(|| std::mem::take(&mut props.gap)),
            padding: self
                .padding
                .unwrap_or_else(|| std::mem::take(&mut props.padding)),
            align_items: self.align_items.unwrap_or(props.align_items),
            justify_content: self.justify_content.unwrap_or(props.justify_content),
            sizing: self.sizing.unwrap_or(props.sizing),
            fill: self.fill.unwrap_or_else(|| props.fill.take()),
            stroke: self.stroke.unwrap_or_else(|| props.stroke.take()),
            radius: self.radius.unwrap_or_else(|| props.radius.take()),
            text: self.text.unwrap_or_else(|| props.text.take()),
        };
    }
}

type UndoStack = Vec<Document>;
type RedoStack = Vec<Document>;

#[derive(Debug, Default)]
pub struct Engine {
    document: Document,
    undo: UndoStack,
    redo: RedoStack,
}

impl Engine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn document(&self) -> &Document {
        &self.document
    }

    pub fn replace_document(&mut self, document: Document) -> Result<(), Error> {
        validate(&document)?;
        self.document = document;
        self.undo.clear();
        self.redo.clear();
        Ok(())
    }

    /// Applies the same validation as dispatch without changing state or history.
    pub fn preview_edit(&self, edit: Command) -> Result<Document, Error> {
        if matches!(edit, Command::Undo | Command::Redo) {
            return Err(Error::Invalid(
                "history commands cannot be previewed".into(),
            ));
        }
        let mut next = self.document.clone();
        apply(&mut next, edit)?;
        validate(&next)?;
        Ok(next)
    }

    pub fn dispatch(&mut self, command: Command) -> Result<&Document, Error> {
        match command {
            Command::Undo => {
                if let Some(previous) = self.undo.pop() {
                    self.redo
                        .push(std::mem::replace(&mut self.document, previous));
                }
            }
            Command::Redo => {
                if let Some(next) = self.redo.pop() {
                    self.undo.push(std::mem::replace(&mut self.document, next));
                }
            }
            edit => {
                let next = self.preview_edit(edit)?;
                if next != self.document {
                    self.undo.push(std::mem::replace(&mut self.document, next));
                    self.redo.clear();
                }
            }
        }
        Ok(&self.document)
    }
}

fn apply(document: &mut Document, command: Command) -> Result<(), Error> {
    match command {
        Command::CreateNode {
            parent_id,
            node,
            index,
        } => {
            let parent = parent_id.unwrap_or_else(|| document.root_id.clone());
            if document.nodes.contains_key(&node.id) {
                return Err(Error::Invalid(format!("node already exists: {}", node.id)));
            }
            insert_child(document, &parent, node.id.clone(), index)?;
            document.nodes.insert(node.id.clone(), node.into());
        }
        Command::UpdateProps { node_id, patch } => {
            patch.apply(&mut node_mut(document, &node_id)?.props);
        }
        Command::MoveNodes { node_ids, dx, dy } => {
            if !dx.is_finite() || !dy.is_finite() {
                return Err(Error::Invalid("move delta must be finite".into()));
            }
            // Move each explicitly named node once in its local coordinate space.
            for id in node_ids.into_iter().collect::<BTreeSet<_>>() {
                let props = &mut node_mut(document, &id)?.props;
                props.x += dx;
                props.y += dy;
            }
        }
        Command::ReparentNode {
            node_id,
            new_parent_id,
            index,
        } => {
            if document.root_id == node_id {
                return Err(Error::Invalid("cannot reparent the root".into()));
            }
            let parent = document
                .nodes
                .values_mut()
                .find(|node| node.children.contains(&node_id))
                .ok_or_else(|| missing_node(&node_id))?;
            parent.children.retain(|child| child != &node_id);
            // The index refers to the target parent's child list after removal.
            insert_child(document, &new_parent_id, node_id, index)?;
        }
        Command::DeleteNodes { node_ids } => {
            let mut pending = node_ids;
            for id in &pending {
                if id == &document.root_id {
                    return Err(Error::Invalid("cannot delete the root".into()));
                }
                if !document.nodes.contains_key(id) {
                    return Err(missing_node(id));
                }
            }
            let mut removed = BTreeSet::new();
            while let Some(id) = pending.pop() {
                if let Some(node) = document.nodes.remove(&id) {
                    pending.extend(node.children);
                    removed.insert(id);
                }
            }
            for node in document.nodes.values_mut() {
                node.children.retain(|child| !removed.contains(child));
            }
        }
        Command::SetToken { key, value } => document.tokens.set(&key, value)?,
        Command::Undo | Command::Redo => unreachable!("history commands are handled by Engine"),
    }
    Ok(())
}

fn node_mut<'a>(document: &'a mut Document, id: &str) -> Result<&'a mut Node, Error> {
    document.nodes.get_mut(id).ok_or_else(|| missing_node(id))
}

fn missing_node(id: &str) -> Error {
    Error::Invalid(format!("missing node: {id}"))
}

fn insert_child(
    document: &mut Document,
    parent_id: &str,
    id: NodeId,
    index: Option<usize>,
) -> Result<(), Error> {
    let parent = node_mut(document, parent_id)?;
    if parent.kind != NodeKind::Frame {
        return Err(Error::Invalid(format!(
            "parent is not a frame: {parent_id}"
        )));
    }
    let index = index.unwrap_or(parent.children.len());
    if index > parent.children.len() {
        return Err(Error::Invalid(format!(
            "child index out of bounds: {index}"
        )));
    }
    parent.children.insert(index, id);
    Ok(())
}
