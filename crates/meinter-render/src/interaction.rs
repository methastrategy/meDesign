use std::collections::{BTreeMap, BTreeSet};

use meinter_core::{ComputedRect, Document, Node, NodeId, NodeKind};
use serde::{Deserialize, Serialize};

use crate::camera::Camera;

pub type Layout = BTreeMap<NodeId, ComputedRect>;

pub(crate) fn paint_order(doc: &Document) -> Vec<&Node> {
    let mut nodes = Vec::with_capacity(doc.nodes.len());
    let mut pending = vec![&doc.root_id];
    while let Some(node) = pending.pop().and_then(|id| doc.nodes.get(id)) {
        nodes.push(node);
        pending.extend(node.children.iter().rev());
    }
    nodes
}

pub fn hit_test_nodes(doc: &Document, layout: &Layout, x: f32, y: f32) -> Option<NodeId> {
    paint_order(doc).into_iter().rev().find_map(|node| {
        let rect = layout.get(&node.id)?;
        let [w, h] = [rect.width / 2.0, rect.height / 2.0];
        let [dx, dy] = [(x - rect.x - w).abs(), (y - rect.y - h).abs()];
        if node.id == doc.root_id || w <= 0.0 || h <= 0.0 || dx > w || dy > h {
            return None;
        }
        let inside = match node.kind {
            NodeKind::Ellipse => (dx / w).powi(2) + (dy / h).powi(2) <= 1.0,
            NodeKind::Frame | NodeKind::Rect => {
                let radius = crate::shapes::corner_radius(doc, node, rect);
                (dx - w + radius).max(0.0).hypot((dy - h + radius).max(0.0)) <= radius
            }
            _ => true,
        };
        inside.then(|| node.id.clone())
    })
}

pub fn marquee_select(doc: &Document, layout: &Layout, rect: ComputedRect) -> Vec<NodeId> {
    paint_order(doc)
        .into_iter()
        .filter(|node| node.id != doc.root_id)
        .filter_map(|node| {
            let bounds = layout.get(&node.id)?;
            (bounds.width > 0.0
                && bounds.height > 0.0
                && rect.x <= bounds.x + bounds.width
                && bounds.x <= rect.x + rect.width
                && rect.y <= bounds.y + bounds.height
                && bounds.y <= rect.y + rect.height)
                .then(|| node.id.clone())
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResizeHandle {
    NW,
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
}

impl ResizeHandle {
    pub const ALL: [Self; 8] = [
        Self::NW,
        Self::N,
        Self::NE,
        Self::E,
        Self::SE,
        Self::S,
        Self::SW,
        Self::W,
    ];

    /// -1 moves the start edge, 1 moves the end edge, and 0 leaves an axis fixed.
    fn axes(self) -> [i8; 2] {
        match self {
            Self::NW => [-1, -1],
            Self::N => [0, -1],
            Self::NE => [1, -1],
            Self::E => [1, 0],
            Self::SE => [1, 1],
            Self::S => [0, 1],
            Self::SW => [-1, 1],
            Self::W => [-1, 0],
        }
    }

    pub fn position(self, rect: ComputedRect) -> [f32; 2] {
        let [x, y] = self.axes().map(|edge| f32::from(edge + 1) / 2.0);
        [rect.x + x * rect.width, rect.y + y * rect.height]
    }
}

pub fn hit_test_resize_handle(
    rect: ComputedRect,
    camera: &Camera,
    x: f32,
    y: f32,
) -> Option<ResizeHandle> {
    ResizeHandle::ALL
        .iter()
        .filter_map(|&handle| {
            let [wx, wy] = handle.position(rect);
            let [sx, sy] = camera.world_to_screen(wx, wy);
            let [dx, dy] = [(sx - x).abs(), (sy - y).abs()];
            (dx <= 6.0 && dy <= 6.0).then_some((handle, dx * dx + dy * dy))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(handle, _)| handle)
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GuideAxis {
    Vertical,
    Horizontal,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SnapGuide {
    pub axis: GuideAxis,
    pub position: f32,
    pub start: f32,
    pub end: f32,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct SnapResult {
    pub dx: f32,
    pub dy: f32,
    pub guides: Vec<SnapGuide>,
}

#[derive(Clone, Copy)]
struct Alignment {
    delta: f32,
    position: f32,
    target: ComputedRect,
    gap: f32,
}

fn guides(
    moving_ids: &[NodeId],
    proposed: ComputedRect,
    doc: &Document,
    layout: &Layout,
    threshold: f32,
    handle: Option<ResizeHandle>,
) -> [Option<Alignment>; 2] {
    let mut excluded = BTreeSet::new();
    let mut pending: Vec<_> = moving_ids.iter().collect();
    while let Some(id) = pending.pop() {
        if excluded.insert(id) {
            if let Some(node) = doc.nodes.get(id) {
                pending.extend(&node.children);
            }
        }
    }
    let axes = [[proposed.x, proposed.width], [proposed.y, proposed.height]];
    let mut best: [Option<Alignment>; 2] = [None, None];
    for (id, &target) in layout {
        if *id == doc.root_id
            || excluded.contains(id)
            || target.width <= 0.0
            || target.height <= 0.0
        {
            continue;
        }
        let target_axes = [[target.x, target.width], [target.y, target.height]];
        for axis in 0..2 {
            let [start, length] = axes[axis];
            let [other, size] = target_axes[axis];
            let sources = [start, start + length / 2.0, start + length];
            let sources = match handle.map(|value| value.axes()[axis]) {
                None => &sources[..],
                Some(-1) => &sources[..1],
                Some(1) => &sources[2..],
                _ => continue,
            };
            let [cross_start, cross_length] = axes[1 - axis];
            let [target_start, target_length] = target_axes[1 - axis];
            let gap = (cross_start - target_start - target_length)
                .max(target_start - cross_start - cross_length)
                .max(0.0);
            for &from in sources {
                for position in [other, other + size / 2.0, other + size] {
                    let delta = position - from;
                    if delta.abs() <= threshold
                        && best[axis].is_none_or(|previous| {
                            (delta.abs(), gap) < (previous.delta.abs(), previous.gap)
                        })
                    {
                        best[axis] = Some(Alignment {
                            delta,
                            position,
                            target,
                            gap,
                        });
                    }
                }
            }
        }
    }
    best
}

fn make_guide(axis: GuideAxis, aligned: ComputedRect, hit: Alignment) -> SnapGuide {
    let target = hit.target;
    let (start, end) = match axis {
        GuideAxis::Vertical => (
            aligned.y.min(target.y),
            (aligned.y + aligned.height).max(target.y + target.height),
        ),
        GuideAxis::Horizontal => (
            aligned.x.min(target.x),
            (aligned.x + aligned.width).max(target.x + target.width),
        ),
    };
    SnapGuide {
        axis,
        position: hit.position,
        start,
        end,
    }
}

pub fn compute_snap_guides(
    moving_ids: &[NodeId],
    proposed: ComputedRect,
    doc: &Document,
    layout: &Layout,
    threshold_world: f32,
) -> SnapResult {
    let [x, y] = guides(moving_ids, proposed, doc, layout, threshold_world, None);
    let dx = x.map_or(0.0, |hit| hit.delta);
    let dy = y.map_or(0.0, |hit| hit.delta);
    let aligned = ComputedRect {
        x: proposed.x + dx,
        y: proposed.y + dy,
        ..proposed
    };
    SnapResult {
        dx,
        dy,
        guides: snap_lines(aligned, [x, y]),
    }
}

fn snap_lines(rect: ComputedRect, hits: [Option<Alignment>; 2]) -> Vec<SnapGuide> {
    [GuideAxis::Vertical, GuideAxis::Horizontal]
        .into_iter()
        .zip(hits)
        .filter_map(|(axis, hit)| hit.map(|hit| make_guide(axis, rect, hit)))
        .collect()
}

#[derive(Debug, Serialize)]
pub struct ResizeResult {
    pub rect: ComputedRect,
    pub guides: Vec<SnapGuide>,
}

pub fn compute_resize(
    id: &NodeId,
    original: ComputedRect,
    handle: ResizeHandle,
    delta: [f32; 2],
    doc: &Document,
    layout: &Layout,
    threshold: f32,
) -> ResizeResult {
    let [x_edge, y_edge] = handle.axes();
    let adjust = |start: f32, length: f32, edge, delta: f32| {
        let min = length.min(1.0);
        match edge {
            -1 => {
                let delta = delta.min(length - min);
                (start + delta, length - delta)
            }
            1 => (start, (length + delta).max(min)),
            _ => (start, length),
        }
    };
    let (x, width) = adjust(original.x, original.width, x_edge, delta[0]);
    let (y, height) = adjust(original.y, original.height, y_edge, delta[1]);
    let proposed = ComputedRect {
        x,
        y,
        width,
        height,
    };
    let [mut x_snap, mut y_snap] = guides(
        std::slice::from_ref(id),
        proposed,
        doc,
        layout,
        threshold,
        Some(handle),
    );
    let snap = |start: f32, length: f32, edge: i8, hit: &mut Option<Alignment>| {
        if let Some(candidate) = *hit {
            if length + f32::from(edge) * candidate.delta >= length.min(1.0) {
                return adjust(start, length, edge, candidate.delta);
            }
            *hit = None;
        }
        (start, length)
    };
    let (x, width) = snap(x, width, x_edge, &mut x_snap);
    let (y, height) = snap(y, height, y_edge, &mut y_snap);
    let rect = ComputedRect {
        x,
        y,
        width,
        height,
    };
    ResizeResult {
        rect,
        guides: snap_lines(rect, [x_snap, y_snap]),
    }
}
