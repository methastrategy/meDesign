use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::de::{self, MapAccess, Visitor};
use serde::Deserializer;

use crate::{Document, Error, LayoutMode, Node, NodeId, NodeKind, Stroke, SCHEMA_VERSION};

pub fn to_json(document: &Document) -> Result<String, Error> {
    validate(document)?;
    Ok(serde_json::to_string_pretty(document)?)
}

pub fn from_json(json: &str) -> Result<Document, Error> {
    let document = serde_json::from_str(json)?;
    validate(&document)?;
    Ok(document)
}

pub(crate) fn validate(document: &Document) -> Result<(), Error> {
    if document.schema_version != SCHEMA_VERSION {
        return Err(Error::SchemaVersion(document.schema_version.clone()));
    }
    if document.nodes.get(&document.root_id).map(|node| node.kind) != Some(NodeKind::Frame) {
        return Err(Error::Invalid("root must be an existing frame".into()));
    }

    let tokens = &document.tokens;
    for (group, values) in [
        ("spacing", &tokens.spacing),
        ("radius", &tokens.radius),
        ("fontSize", &tokens.font_size),
    ] {
        for (name, &value) in values {
            if name.trim().is_empty() {
                return Err(Error::Invalid(format!("empty {group} token name")));
            }
            nonnegative(value, group)?;
        }
    }
    if tokens
        .color
        .iter()
        .any(|(name, value)| name.trim().is_empty() || value.trim().is_empty())
    {
        return Err(Error::Invalid(
            "color token names and values must be nonempty".into(),
        ));
    }

    let mut visited = BTreeSet::new();
    let mut pending = vec![(&document.root_id, 0)];
    while let Some((id, depth)) = pending.pop() {
        // Layout descends the scene recursively, including on wasm32.
        if depth > 128 {
            return Err(Error::Invalid(
                "scene tree exceeds 128 levels below the root".into(),
            ));
        }
        if !visited.insert(id) {
            return Err(Error::Invalid(format!("cycle or repeated child: {id}")));
        }
        let node = document
            .nodes
            .get(id)
            .ok_or_else(|| Error::Invalid(format!("missing node: {id}")))?;
        if id.trim().is_empty() || &node.id != id {
            return Err(Error::Invalid(format!(
                "node ID does not match its key: {id}"
            )));
        }
        let props = &node.props;
        if node.kind != NodeKind::Frame
            && (!node.children.is_empty() || props.layout_mode != LayoutMode::Free)
        {
            return Err(Error::Invalid(format!(
                "only frames can have children or flex layout: {id}"
            )));
        }
        if !props.x.is_finite() || !props.y.is_finite() {
            return Err(Error::Invalid(format!(
                "node position must be finite: {id}"
            )));
        }
        nonnegative(props.width, "width")?;
        nonnegative(props.height, "height")?;

        let padding = &props.padding;
        for value in [
            &props.gap,
            &padding.top,
            &padding.right,
            &padding.bottom,
            &padding.left,
        ] {
            nonnegative(tokens.resolve_spacing(value)?, "gap or padding")?;
        }
        if let Some(fill) = &props.fill {
            validate_color(tokens.resolve_color(fill)?)?;
        }
        match &props.stroke {
            Some(Stroke::Color(color)) => validate_color(tokens.resolve_color(color)?)?,
            Some(Stroke::Styled(stroke)) => {
                validate_color(tokens.resolve_color(&stroke.color)?)?;
                nonnegative(tokens.resolve_spacing(&stroke.width)?, "stroke width")?;
            }
            None => {}
        }
        if let Some(radius) = &props.radius {
            nonnegative(tokens.resolve_radius(radius)?, "radius")?;
        }
        if let Some(text) = &props.text {
            if node.kind != NodeKind::Text || !(1..=1000).contains(&text.font_weight) {
                return Err(Error::Invalid(format!("invalid text properties: {id}")));
            }
            nonnegative(tokens.resolve_font_size(&text.font_size)?, "font size")?;
            nonnegative(text.line_height, "line height")?;
        }
        pending.extend(node.children.iter().rev().map(|child| (child, depth + 1)));
    }
    if visited.len() != document.nodes.len() {
        return Err(Error::Invalid(
            "document has nodes unreachable from its root".into(),
        ));
    }
    Ok(())
}

fn nonnegative(value: f32, field: &str) -> Result<(), Error> {
    if !value.is_finite() || value < 0.0 {
        return Err(Error::Invalid(format!(
            "{field} must be finite and nonnegative"
        )));
    }
    Ok(())
}

fn validate_color(value: &str) -> Result<(), Error> {
    if value.trim().is_empty() {
        return Err(Error::Invalid("color must be nonempty".into()));
    }
    Ok(())
}

pub(crate) fn unique_nodes<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<NodeId, Node>, D::Error> {
    struct Nodes;

    impl<'de> Visitor<'de> for Nodes {
        type Value = BTreeMap<NodeId, Node>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("an object with unique node IDs")
        }

        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
            let mut nodes = BTreeMap::new();
            while let Some((id, node)) = map.next_entry::<NodeId, Node>()? {
                match nodes.entry(id) {
                    std::collections::btree_map::Entry::Vacant(entry) => {
                        entry.insert(node);
                    }
                    std::collections::btree_map::Entry::Occupied(entry) => {
                        return Err(de::Error::custom(format!(
                            "duplicate node ID: {}",
                            entry.key()
                        )));
                    }
                }
            }
            Ok(nodes)
        }
    }
    deserializer.deserialize_map(Nodes)
}
