use bytemuck::{Pod, Zeroable};
use meinter_core::{ComputedRect, Document, NodeId, NodeKind, Stroke};
use serde::{Deserialize, Serialize};

use crate::{
    camera::Camera,
    interaction::{paint_order, GuideAxis, Layout, ResizeHandle, SnapGuide},
    shapes::corner_radius,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CanvasTheme {
    #[default]
    Dark,
    Light,
}

impl CanvasTheme {
    pub(crate) fn colors(self) -> ([f32; 4], [f32; 4]) {
        match self {
            Self::Dark => ([0.078, 0.078, 0.083, 1.0], [0.16, 0.155, 0.15, 1.0]),
            Self::Light => ([0.92, 0.91, 0.88, 1.0], [0.81, 0.79, 0.75, 1.0]),
        }
    }

    fn accent(self) -> [f32; 4] {
        match self {
            Self::Dark => [0.96, 0.72, 0.32, 1.0],
            Self::Light => [0.56, 0.32, 0.05, 1.0],
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OverlayState {
    pub camera: Camera,
    pub theme: CanvasTheme,
    pub selection: Vec<NodeId>,
    pub show_handles: bool,
    pub marquee: Option<ComputedRect>,
    pub guides: Vec<SnapGuide>,
}

/// Vertex layout uses four vec4 attributes, within WebGL2 downlevel limits.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Instance {
    pub bounds: [f32; 4],
    pub fill: [f32; 4],
    pub stroke: [f32; 4],
    /// Radius, stroke width, and shape (box=0, ellipse=1, grid=2).
    pub params: [f32; 4],
}

const CLEAR: [f32; 4] = [0.0; 4];

impl Instance {
    fn rect(rect: ComputedRect, fill: [f32; 4], stroke: [f32; 4], width: f32, radius: f32) -> Self {
        Self {
            bounds: [rect.x, rect.y, rect.width, rect.height],
            fill,
            stroke,
            params: [radius, width, 0.0, 0.0],
        }
    }

    pub(crate) fn grid(theme: CanvasTheme, camera: Camera, width: f32, height: f32) -> Self {
        let (fill, stroke) = theme.colors();
        let [x, y] = camera.screen_to_world(0.0, 0.0);
        let bounds = [x, y, width / camera.zoom, height / camera.zoom];
        Self {
            bounds,
            fill,
            stroke,
            params: [0.0, 0.0, 2.0, 0.0],
        }
    }
}

fn shape_instances(doc: &Document, layout: &Layout, output: &mut Vec<Instance>) {
    let color = |value| {
        doc.tokens
            .resolve_color(value)
            .ok()
            .and_then(|raw| csscolorparser::parse(raw).ok())
            .map_or(CLEAR, |parsed| parsed.to_array())
    };
    for node in paint_order(doc) {
        if node.kind == NodeKind::Text {
            continue;
        }
        let Some(&rect) = layout.get(&node.id) else {
            continue;
        };
        if rect.width <= 0.0 || rect.height <= 0.0 {
            continue;
        }
        let fill = node.props.fill.as_ref().map_or(CLEAR, color);
        let (stroke, width) = match &node.props.stroke {
            Some(Stroke::Color(value)) => (color(value), 1.0),
            Some(Stroke::Styled(style)) => (
                color(&style.color),
                doc.tokens.resolve_spacing(&style.width).unwrap_or(0.0),
            ),
            None => (CLEAR, 0.0),
        };
        if fill[3] == 0.0 && (stroke[3] == 0.0 || width == 0.0) {
            continue;
        }
        let mut instance =
            Instance::rect(rect, fill, stroke, width, corner_radius(doc, node, &rect));
        if node.kind == NodeKind::Ellipse {
            instance.params[2] = 1.0;
        }
        output.push(instance);
    }
}

pub fn build_instances(
    doc: &Document,
    layout: &Layout,
    overlay: &OverlayState,
    output: &mut Vec<Instance>,
) {
    shape_instances(doc, layout, output);
    let pixel = overlay.camera.zoom.recip();
    let accent = overlay.theme.accent();
    for bounds in overlay.selection.iter().filter_map(|id| layout.get(id)) {
        output.push(Instance::rect(*bounds, CLEAR, accent, pixel, 0.0));
        if overlay.show_handles && overlay.selection.len() == 1 {
            let side = 8.0 * pixel;
            for handle in ResizeHandle::ALL {
                let [x, y] = handle.position(*bounds);
                let rect = ComputedRect {
                    x: x - side / 2.0,
                    y: y - side / 2.0,
                    width: side,
                    height: side,
                };
                output.push(Instance::rect(
                    rect,
                    [0.99, 0.97, 0.92, 1.0],
                    accent,
                    pixel,
                    pixel,
                ));
            }
        }
    }
    if let Some(rect) = overlay.marquee {
        let [r, g, b, _] = accent;
        output.push(Instance::rect(rect, [r, g, b, 0.14], accent, pixel, 0.0));
    }
    for guide in &overlay.guides {
        let length = (guide.end - guide.start).max(pixel);
        let rect = match guide.axis {
            GuideAxis::Horizontal => ComputedRect {
                x: guide.start,
                y: guide.position - pixel / 2.0,
                width: length,
                height: pixel,
            },
            GuideAxis::Vertical => ComputedRect {
                x: guide.position - pixel / 2.0,
                y: guide.start,
                width: pixel,
                height: length,
            },
        };
        output.push(Instance::rect(
            rect,
            [0.94, 0.35, 0.29, 1.0],
            CLEAR,
            0.0,
            0.0,
        ));
    }
}
