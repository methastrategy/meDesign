use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use taffy::{
    geometry::{Rect, Size},
    prelude::{FlexDirection, Position, Style, TaffyMaxContent, TaffyTree},
    style::{
        AlignContent, AlignItems as TaffyAlign, Dimension, LengthPercentage, LengthPercentageAuto,
    },
    NodeId as TaffyId, TaffyError,
};

use crate::{
    codec::validate, AlignItems, Document, Error, JustifyContent, LayoutMode, NodeId, NodeKind,
    NodeProps, SizingMode,
};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ComputedRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Computes document-space rectangles with fractional coordinates.
/// Leaf Hug uses the supplied intrinsic width/height. Text shaping belongs to the renderer.
pub fn compute_layout(document: &Document) -> Result<HashMap<NodeId, ComputedRect>, Error> {
    validate(document)?;
    let mut layout = LayoutTree {
        document,
        tree: TaffyTree::new(),
        ids: HashMap::new(),
    };
    layout.tree.disable_rounding();
    let root_id = document.root_id.as_str();
    let root = layout.build(root_id, None).map_err(layout_error)?;
    layout
        .tree
        .compute_layout(root, Size::MAX_CONTENT)
        .map_err(layout_error)?;

    let root_props = &document.nodes[root_id].props;
    let mut pending = vec![(root_id, root_props.x, root_props.y)];
    let mut rects = HashMap::with_capacity(document.nodes.len());
    while let Some((id, parent_x, parent_y)) = pending.pop() {
        let bounds = layout.tree.layout(layout.ids[id]).map_err(layout_error)?;
        let rect = ComputedRect {
            x: parent_x + bounds.location.x,
            y: parent_y + bounds.location.y,
            width: bounds.size.width,
            height: bounds.size.height,
        };
        if ![rect.x, rect.y, rect.width, rect.height]
            .into_iter()
            .all(f32::is_finite)
        {
            return Err(Error::Layout(format!("non-finite rectangle for node {id}")));
        }
        rects.insert(id.to_owned(), rect);
        pending.extend(
            document.nodes[id]
                .children
                .iter()
                .map(|child| (child.as_str(), rect.x, rect.y)),
        );
    }
    Ok(rects)
}

fn layout_error(error: TaffyError) -> Error {
    Error::Layout(error.to_string())
}

struct LayoutTree<'a> {
    document: &'a Document,
    tree: TaffyTree<()>,
    ids: HashMap<&'a str, TaffyId>,
}

impl<'a> LayoutTree<'a> {
    fn build(&mut self, id: &'a str, parent: Option<&NodeProps>) -> Result<TaffyId, TaffyError> {
        let node = &self.document.nodes[id];
        let props = &node.props;
        let children = node
            .children
            .iter()
            .map(|child| self.build(child, Some(props)))
            .collect::<Result<Vec<_>, _>>()?;

        let fill_width = props.sizing.width_mode == SizingMode::Fill
            && parent.is_some_and(|p| p.sizing.width_mode != SizingMode::Hug);
        let fill_height = props.sizing.height_mode == SizingMode::Fill
            && parent.is_some_and(|p| p.sizing.height_mode != SizingMode::Hug);
        let hug_width = props.sizing.width_mode != SizingMode::Fixed && !fill_width;
        let hug_height = props.sizing.height_mode != SizingMode::Fixed && !fill_height;
        let frame = node.kind == NodeKind::Frame;

        let mut style = Style {
            size: Size {
                width: axis_size(props.width, fill_width, frame && hug_width),
                height: axis_size(props.height, fill_height, frame && hug_height),
            },
            flex_shrink: 0.0,
            ..Style::default()
        };

        if props.layout_mode == LayoutMode::Free {
            if frame && (hug_width || hug_height) {
                // Absolute children do not contribute to Taffy's intrinsic size.
                // Size a free Hug frame from the furthest positive child edge.
                let mut width: f32 = 0.0;
                let mut height: f32 = 0.0;
                for (child, &handle) in node.children.iter().zip(&children) {
                    self.tree.compute_layout(handle, Size::MAX_CONTENT)?;
                    let child_props = &self.document.nodes[child].props;
                    let size = self.tree.layout(handle)?.size;
                    width = width.max(child_props.x + size.width);
                    height = height.max(child_props.y + size.height);
                }
                if hug_width {
                    style.size.width = Dimension::Length(width);
                }
                if hug_height {
                    style.size.height = Dimension::Length(height);
                }
            }
        } else {
            let tokens = &self.document.tokens;
            let spacing = |value| {
                LengthPercentage::Length(tokens.resolve_spacing(value).expect("validated spacing"))
            };
            let padding = &props.padding;
            style.flex_direction = match props.layout_mode {
                LayoutMode::FlexCol => FlexDirection::Column,
                _ => FlexDirection::Row,
            };
            let gap = spacing(&props.gap);
            style.gap = Size {
                width: gap,
                height: gap,
            };
            style.padding = Rect {
                top: spacing(&padding.top),
                right: spacing(&padding.right),
                bottom: spacing(&padding.bottom),
                left: spacing(&padding.left),
            };
            style.align_items = Some(match props.align_items {
                AlignItems::Start => TaffyAlign::Start,
                AlignItems::Center => TaffyAlign::Center,
                AlignItems::End => TaffyAlign::End,
                AlignItems::Stretch => TaffyAlign::Stretch,
            });
            style.justify_content = Some(match props.justify_content {
                JustifyContent::Start => AlignContent::Start,
                JustifyContent::Center => AlignContent::Center,
                JustifyContent::End => AlignContent::End,
                JustifyContent::SpaceBetween => AlignContent::SpaceBetween,
                JustifyContent::SpaceAround => AlignContent::SpaceAround,
                JustifyContent::SpaceEvenly => AlignContent::SpaceEvenly,
            });
        }

        if let Some(parent) = parent {
            match parent.layout_mode {
                LayoutMode::Free => {
                    style.position = Position::Absolute;
                    style.inset = Rect {
                        left: LengthPercentageAuto::Length(props.x),
                        top: LengthPercentageAuto::Length(props.y),
                        right: fill_inset(fill_width),
                        bottom: fill_inset(fill_height),
                    };
                }
                LayoutMode::FlexRow => {
                    flex_item(&mut style, parent, fill_width, fill_height, hug_height)
                }
                LayoutMode::FlexCol => {
                    flex_item(&mut style, parent, fill_height, fill_width, hug_width)
                }
            }
        }

        let handle = self.tree.new_with_children(style, &children)?;
        self.ids.insert(id, handle);
        Ok(handle)
    }
}

fn axis_size(size: f32, fill: bool, hug_frame: bool) -> Dimension {
    if fill || hug_frame {
        Dimension::Auto
    } else {
        Dimension::Length(size)
    }
}

fn fill_inset(fill: bool) -> LengthPercentageAuto {
    if fill {
        LengthPercentageAuto::Length(0.0)
    } else {
        LengthPercentageAuto::Auto
    }
}

fn flex_item(
    style: &mut Style,
    parent: &NodeProps,
    main_fill: bool,
    cross_fill: bool,
    cross_hug: bool,
) {
    if main_fill {
        style.flex_basis = Dimension::Length(0.0);
        style.flex_grow = 1.0;
        style.flex_shrink = 1.0;
        style.min_size = Size {
            width: Dimension::Length(0.0),
            height: Dimension::Length(0.0),
        };
    }
    if cross_fill {
        style.align_self = Some(TaffyAlign::Stretch);
    } else if cross_hug && parent.align_items == AlignItems::Stretch {
        style.align_self = Some(TaffyAlign::Start);
    }
}
