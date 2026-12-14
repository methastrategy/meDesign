use meinter_core::{ComputedRect, Document, Node};

pub(crate) fn corner_radius(doc: &Document, node: &Node, rect: &ComputedRect) -> f32 {
    node.props
        .radius
        .as_ref()
        .and_then(|value| doc.tokens.resolve_radius(value).ok())
        .unwrap_or(0.0)
        .min(rect.width.min(rect.height) / 2.0)
}
