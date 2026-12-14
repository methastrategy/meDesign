use meinter_core::{
    compute_layout, Command, ComputedRect, Document, Engine, NodeKind, NodeSpec, Stroke,
    StrokeStyle, TokenOr, TokenValue,
};

use crate::{
    camera::Camera,
    interaction::{
        compute_resize, compute_snap_guides, hit_test_nodes, hit_test_resize_handle,
        marquee_select, GuideAxis, Layout, ResizeHandle,
    },
    scene::{build_instances, OverlayState},
};

fn rect(x: f32, y: f32, width: f32, height: f32) -> ComputedRect {
    ComputedRect {
        x,
        y,
        width,
        height,
    }
}

fn add(engine: &mut Engine, parent: Option<&str>, id: &str, kind: NodeKind, bounds: ComputedRect) {
    let mut node = NodeSpec::new(id, kind);
    node.props.x = bounds.x;
    node.props.y = bounds.y;
    node.props.width = bounds.width;
    node.props.height = bounds.height;
    node.props.fill = Some(TokenOr::Literal("#ffffff".into()));
    engine
        .dispatch(Command::CreateNode {
            parent_id: parent.map(str::to_owned),
            node,
            index: None,
        })
        .unwrap();
}

fn layout(doc: &Document) -> Layout {
    compute_layout(doc).unwrap().into_iter().collect()
}

#[test]
fn camera_round_trip_and_zoom_anchor_at_both_limits() {
    let mut camera = Camera::default();
    camera.pan(-97.0, 40.0);
    let [x, y] = camera.world_to_screen(15.25, -8.5);
    assert_eq!(camera.screen_to_world(x, y), [15.25, -8.5]);
    let anchor = camera.screen_to_world(123.0, 80.0);
    for (factor, zoom) in [
        (1.5, 1.5),
        (100.0, Camera::MAX_ZOOM),
        (0.0001, Camera::MIN_ZOOM),
    ] {
        camera.zoom_at(123.0, 80.0, factor);
        assert_eq!(camera.zoom, zoom);
        let [x, y] = camera.world_to_screen(anchor[0], anchor[1]);
        assert!((x - 123.0).abs() < 0.001 && (y - 80.0).abs() < 0.001);
    }
}

#[test]
fn nested_children_follow_tree_paint_order_and_ellipse_hit_shape() {
    let mut engine = Engine::new();
    add(
        &mut engine,
        None,
        "back",
        NodeKind::Rect,
        rect(0.0, 0.0, 180.0, 180.0),
    );
    add(
        &mut engine,
        None,
        "frame",
        NodeKind::Frame,
        rect(20.0, 20.0, 100.0, 100.0),
    );
    add(
        &mut engine,
        Some("frame"),
        "oval",
        NodeKind::Ellipse,
        rect(10.0, 10.0, 60.0, 60.0),
    );
    add(
        &mut engine,
        None,
        "above",
        NodeKind::Rect,
        rect(58.0, 58.0, 10.0, 10.0),
    );
    let doc = engine.document();
    let bounds = layout(doc);
    for (x, y, expected) in [
        (60.0, 60.0, Some("above")),
        (48.0, 48.0, Some("oval")),
        (31.0, 31.0, Some("frame")),
        (3.0, 3.0, Some("back")),
        (500.0, 500.0, None),
    ] {
        assert_eq!(hit_test_nodes(doc, &bounds, x, y).as_deref(), expected);
    }
    assert_eq!(
        marquee_select(doc, &bounds, rect(80.0, 80.0, 80.0, 80.0)),
        ["back", "frame", "oval"]
    );
}

#[test]
fn every_handle_hits_in_screen_pixels_at_any_zoom() {
    let bounds = rect(20.0, 30.0, 800.0, 800.0);
    for zoom in [0.05, 1.0, 16.0] {
        let camera = Camera {
            pan_x: 75.0,
            pan_y: -68.0,
            zoom,
        };
        for handle in ResizeHandle::ALL {
            let [x, y] = handle.position(bounds);
            let [sx, sy] = camera.world_to_screen(x, y);
            assert_eq!(
                hit_test_resize_handle(bounds, &camera, sx + 5.0, sy - 5.0),
                Some(handle)
            );
        }
        let [x, y] = camera.world_to_screen(420.0, 430.0);
        assert_eq!(hit_test_resize_handle(bounds, &camera, x, y), None);
    }
}

#[test]
fn move_aligns_axes_and_excludes_descendants() {
    let mut engine = Engine::new();
    add(
        &mut engine,
        None,
        "moving",
        NodeKind::Frame,
        rect(0.0, 0.0, 30.0, 40.0),
    );
    add(
        &mut engine,
        Some("moving"),
        "child",
        NodeKind::Rect,
        rect(57.0, 78.0, 10.0, 10.0),
    );
    add(
        &mut engine,
        None,
        "target",
        NodeKind::Rect,
        rect(90.0, 80.0, 60.0, 60.0),
    );
    let doc = engine.document();
    let bounds = layout(doc);
    let result = compute_snap_guides(
        &["moving".into()],
        rect(57.0, 78.0, 30.0, 40.0),
        doc,
        &bounds,
        5.0,
    );
    assert_eq!((result.dx, result.dy), (3.0, 2.0));
    assert_eq!(result.guides[0].axis, GuideAxis::Vertical);
    assert_eq!(
        (
            result.guides[0].position,
            result.guides[0].start,
            result.guides[0].end
        ),
        (90.0, 80.0, 140.0)
    );
    assert_eq!(result.guides[1].axis, GuideAxis::Horizontal);
}

#[test]
fn resize_snaps_moving_edge_and_keeps_opposite_edge_fixed() {
    let mut engine = Engine::new();
    let original = rect(30.0, 40.0, 35.0, 30.0);
    add(&mut engine, None, "moving", NodeKind::Rect, original);
    add(
        &mut engine,
        None,
        "target",
        NodeKind::Rect,
        rect(90.0, 70.0, 60.0, 60.0),
    );
    let doc = engine.document();
    let result = compute_resize(
        &"moving".into(),
        original,
        ResizeHandle::E,
        [22.0, 25.0],
        doc,
        &layout(doc),
        4.0,
    );
    assert_eq!(result.rect, rect(30.0, 40.0, 60.0, 30.0));
    assert_eq!(result.guides.len(), 1);
    assert_eq!(result.guides[0].position, 90.0);
}

#[test]
fn instances_resolve_live_tokens_and_keep_overlays_above_shapes() {
    let mut engine = Engine::new();
    for (key, value) in [
        ("color.accent", TokenValue::Color("#33669980".into())),
        ("spacing.stroke", TokenValue::Number(2.0)),
        ("radius.corner", TokenValue::Number(6.0)),
    ] {
        engine
            .dispatch(Command::SetToken {
                key: key.into(),
                value,
            })
            .unwrap();
    }
    let mut frame = NodeSpec::new("panel", NodeKind::Frame);
    frame.props.x = 10.0;
    frame.props.y = 15.0;
    frame.props.width = 100.0;
    frame.props.height = 60.0;
    frame.props.fill = Some(TokenOr::reference("color.accent"));
    frame.props.radius = Some(TokenOr::reference("radius.corner"));
    frame.props.stroke = Some(Stroke::Styled(StrokeStyle {
        color: TokenOr::Literal("red".into()),
        width: TokenOr::reference("spacing.stroke"),
    }));
    engine
        .dispatch(Command::CreateNode {
            parent_id: None,
            node: frame,
            index: None,
        })
        .unwrap();
    add(
        &mut engine,
        Some("panel"),
        "badge",
        NodeKind::Ellipse,
        rect(8.0, 6.0, 20.0, 10.0),
    );
    add(
        &mut engine,
        Some("panel"),
        "label",
        NodeKind::Text,
        rect(10.0, 12.0, 60.0, 20.0),
    );
    let doc = engine.document();
    let mut instances = Vec::new();
    build_instances(
        doc,
        &layout(doc),
        &OverlayState {
            selection: vec!["panel".into()],
            show_handles: true,
            camera: Camera {
                zoom: 2.0,
                ..Camera::default()
            },
            ..OverlayState::default()
        },
        &mut instances,
    );
    assert_eq!(instances.len(), 11);
    assert_eq!(instances[0].bounds, [10.0, 15.0, 100.0, 60.0]);
    assert_eq!(instances[0].fill, [0.2, 0.4, 0.6, 128.0 / 255.0]);
    assert_eq!(instances[0].stroke, [1.0, 0.0, 0.0, 1.0]);
    assert_eq!(instances[0].params[..3], [6.0, 2.0, 0.0]);
    assert_eq!(instances[1].bounds, [18.0, 21.0, 20.0, 10.0]);
    assert_eq!(instances[1].params[2], 1.0);
    assert_eq!(instances[2].params[1], 0.5);
    assert_eq!(instances[3].bounds, [8.0, 13.0, 4.0, 4.0]);
}
