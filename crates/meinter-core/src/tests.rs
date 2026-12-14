use crate::{
    compute_layout, from_json, to_json, AlignItems, Command, ComputedRect, Engine, Error,
    JustifyContent, LayoutMode, NodeKind, NodePatch, NodeSpec, Padding, Sizing, SizingMode,
    TokenOr,
};

fn create(engine: &mut Engine, parent: Option<&str>, node: NodeSpec) {
    engine
        .dispatch(Command::CreateNode {
            parent_id: parent.map(str::to_owned),
            node,
            index: None,
        })
        .unwrap();
}

fn sized(id: &str, kind: NodeKind, width: f32, height: f32) -> NodeSpec {
    let mut node = NodeSpec::new(id, kind);
    node.props.width = width;
    node.props.height = height;
    node
}

fn uniform_padding(size: f32) -> Padding {
    Padding {
        top: TokenOr::Literal(size),
        right: TokenOr::Literal(size),
        bottom: TokenOr::Literal(size),
        left: TokenOr::Literal(size),
    }
}

fn rect(x: f32, y: f32, width: f32, height: f32) -> ComputedRect {
    ComputedRect {
        x,
        y,
        width,
        height,
    }
}

fn dispatch_json(engine: &mut Engine, json: &str) -> Result<(), Error> {
    engine.dispatch(serde_json::from_str(json)?).map(|_| ())
}

#[test]
fn creates_node_under_root_by_default() {
    let mut engine = Engine::new();
    engine
        .dispatch(Command::CreateNode {
            parent_id: None,
            node: NodeSpec::new("shape", NodeKind::Rect),
            index: None,
        })
        .unwrap();
    let document = engine.document();
    assert_eq!(document.nodes[&document.root_id].children, ["shape"]);
    assert_eq!(document.nodes["shape"].kind, NodeKind::Rect);
}

#[test]
fn flex_row_distributes_remaining_width_after_gap_and_padding() {
    let mut engine = Engine::new();
    let mut row = sized("row", NodeKind::Frame, 200.0, 80.0);
    row.props.x = 5.5;
    row.props.y = -3.0;
    row.props.layout_mode = LayoutMode::FlexRow;
    row.props.padding = uniform_padding(10.0);
    row.props.gap = TokenOr::Literal(6.0);
    row.props.align_items = AlignItems::Center;
    create(&mut engine, None, row);
    create(
        &mut engine,
        Some("row"),
        sized("fixed", NodeKind::Rect, 40.0, 20.0),
    );
    for id in ["fill-a", "fill-b"] {
        let mut fill = sized(id, NodeKind::Ellipse, 150.0, 5.0);
        fill.props.sizing = Sizing {
            width_mode: SizingMode::Fill,
            height_mode: SizingMode::Fill,
        };
        create(&mut engine, Some("row"), fill);
    }
    let layout = compute_layout(engine.document()).unwrap();
    assert_eq!(layout["row"], rect(5.5, -3.0, 200.0, 80.0));
    assert_eq!(layout["fixed"], rect(15.5, 27.0, 40.0, 20.0));
    assert_eq!(layout["fill-a"], rect(61.5, 7.0, 64.0, 60.0));
    assert_eq!(layout["fill-b"], rect(131.5, 7.0, 64.0, 60.0));
}

#[test]
fn flex_column_and_nested_hug_row_use_document_coordinates() {
    let mut engine = Engine::new();
    let mut col = sized("col", NodeKind::Frame, 100.0, 140.0);
    col.props.x = 10.0;
    col.props.y = 20.0;
    col.props.layout_mode = LayoutMode::FlexCol;
    col.props.padding = uniform_padding(8.0);
    col.props.gap = TokenOr::Literal(4.0);
    col.props.align_items = AlignItems::End;
    create(&mut engine, None, col);

    let mut row = sized("row", NodeKind::Frame, 999.0, 999.0);
    row.props.layout_mode = LayoutMode::FlexRow;
    row.props.padding = uniform_padding(2.0);
    row.props.gap = TokenOr::Literal(3.0);
    row.props.sizing = Sizing {
        width_mode: SizingMode::Hug,
        height_mode: SizingMode::Hug,
    };
    create(&mut engine, Some("col"), row);
    create(
        &mut engine,
        Some("row"),
        sized("a", NodeKind::Rect, 12.0, 10.0),
    );
    create(
        &mut engine,
        Some("row"),
        sized("b", NodeKind::Rect, 8.0, 16.0),
    );

    let mut fill = sized("fill", NodeKind::Image, 1.0, 1.0);
    fill.props.sizing = Sizing {
        width_mode: SizingMode::Fill,
        height_mode: SizingMode::Fill,
    };
    create(&mut engine, Some("col"), fill);
    let layout = compute_layout(engine.document()).unwrap();
    assert_eq!(layout["row"], rect(75.0, 28.0, 27.0, 20.0));
    assert_eq!(layout["a"], rect(77.0, 30.0, 12.0, 10.0));
    assert_eq!(layout["b"], rect(92.0, 30.0, 8.0, 16.0));
    assert_eq!(layout["fill"], rect(18.0, 52.0, 84.0, 100.0));
}

#[test]
fn free_layout_keeps_local_offsets_and_handles_hug_and_fill() {
    let mut engine = Engine::new();
    let mut frame = sized("free", NodeKind::Frame, 100.0, 999.0);
    frame.props.x = 12.0;
    frame.props.y = 5.0;
    frame.props.sizing.height_mode = SizingMode::Hug;
    create(&mut engine, None, frame);
    let mut child = sized("child", NodeKind::Rect, 5.0, 20.0);
    child.props.x = 9.0;
    child.props.y = 7.0;
    child.props.sizing.width_mode = SizingMode::Fill;
    create(&mut engine, Some("free"), child);
    let layout = compute_layout(engine.document()).unwrap();
    assert_eq!(layout["free"], rect(12.0, 5.0, 100.0, 27.0));
    assert_eq!(layout["child"], rect(21.0, 12.0, 91.0, 20.0));
}

#[test]
fn row_applies_justify_content_in_addition_to_cross_alignment() {
    let mut engine = Engine::new();
    let mut row = sized("row", NodeKind::Frame, 100.0, 50.0);
    row.props.layout_mode = LayoutMode::FlexRow;
    row.props.padding = uniform_padding(5.0);
    row.props.justify_content = JustifyContent::SpaceBetween;
    row.props.align_items = AlignItems::End;
    create(&mut engine, None, row);
    create(
        &mut engine,
        Some("row"),
        sized("a", NodeKind::Rect, 10.0, 10.0),
    );
    create(
        &mut engine,
        Some("row"),
        sized("b", NodeKind::Rect, 20.0, 20.0),
    );
    let layout = compute_layout(engine.document()).unwrap();
    assert_eq!(layout["a"], rect(5.0, 35.0, 10.0, 10.0));
    assert_eq!(layout["b"], rect(75.0, 25.0, 20.0, 20.0));
}

#[test]
fn token_bindings_resolve_live_and_validate_namespace() {
    let mut engine = Engine::new();
    for json in [
        r##"{"type":"SetToken","key":"color.accent","value":"#b58d42"}"##,
        r#"{"type":"SetToken","key":"spacing.gap","value":4}"#,
        r#"{"type":"SetToken","key":"radius.soft","value":6}"#,
        r#"{"type":"SetToken","key":"fontSize.body","value":18}"#,
        r#"{"type":"UpdateProps","node_id":"root","patch":{"layoutMode":"flex-row","gap":{"$token":"spacing.gap"}}}"#,
        r#"{"type":"CreateNode","node":{"id":"label","kind":"Text","width":20,"height":20,"fill":{"$token":"color.accent"},"stroke":{"$token":"color.accent"},"radius":{"$token":"radius.soft"},"text":{"content":"ทดสอบ Test","fontFamily":"IBM Plex Sans Thai","fontSize":{"$token":"fontSize.body"},"fontWeight":400,"lineHeight":1.5}}}"#,
        r#"{"type":"CreateNode","node":{"id":"next","kind":"Rect","width":10,"height":10}}"#,
    ] {
        dispatch_json(&mut engine, json).unwrap();
    }
    let doc = engine.document();
    let props = &doc.nodes["label"].props;
    assert_eq!(
        doc.tokens
            .resolve_color(props.fill.as_ref().unwrap())
            .unwrap(),
        "#b58d42"
    );
    assert_eq!(
        doc.tokens
            .resolve_radius(props.radius.as_ref().unwrap())
            .unwrap(),
        6.0
    );
    assert_eq!(
        doc.tokens
            .resolve_font_size(&props.text.as_ref().unwrap().font_size)
            .unwrap(),
        18.0
    );
    assert_eq!(compute_layout(doc).unwrap()["next"].x, 24.0);

    dispatch_json(
        &mut engine,
        r#"{"type":"SetToken","key":"spacing.gap","value":12}"#,
    )
    .unwrap();
    assert_eq!(compute_layout(engine.document()).unwrap()["next"].x, 32.0);
    let previous = engine.document().clone();
    assert!(dispatch_json(
        &mut engine,
        r#"{"type":"UpdateProps","node_id":"label","patch":{"fill":{"$token":"spacing.gap"}}}"#
    )
    .is_err());
    assert_eq!(engine.document(), &previous);
    dispatch_json(
        &mut engine,
        r#"{"type":"UpdateProps","node_id":"label","patch":{"fill":null}}"#,
    )
    .unwrap();
    assert!(engine.document().nodes["label"].props.fill.is_none());
    assert!(engine.document().nodes["label"].props.stroke.is_some());
}

#[test]
fn multi_step_history_is_transactional_and_new_edits_drop_redo() {
    let mut engine = Engine::new();
    let initial = engine.document().clone();
    create(
        &mut engine,
        None,
        sized("shape", NodeKind::Rect, 12.0, 15.0),
    );
    let created = engine.document().clone();
    engine
        .dispatch(Command::MoveNodes {
            node_ids: vec!["shape".into(), "shape".into()],
            dx: 3.0,
            dy: -4.0,
        })
        .unwrap();
    assert_eq!(
        compute_layout(engine.document()).unwrap()["shape"],
        rect(3.0, -4.0, 12.0, 15.0)
    );
    let moved = engine.document().clone();
    engine.dispatch(Command::Undo).unwrap();
    assert_eq!(engine.document(), &created);
    engine.dispatch(Command::Undo).unwrap();
    engine.dispatch(Command::Undo).unwrap();
    assert_eq!(engine.document(), &initial);
    engine.dispatch(Command::Redo).unwrap();
    assert_eq!(engine.document(), &created);
    assert!(engine
        .dispatch(Command::MoveNodes {
            node_ids: vec!["shape".into(), "unknown".into()],
            dx: 99.0,
            dy: 0.0
        })
        .is_err());
    assert_eq!(engine.document(), &created);
    engine.dispatch(Command::Redo).unwrap();
    assert_eq!(engine.document(), &moved);
    engine.dispatch(Command::Undo).unwrap();
    engine
        .dispatch(Command::UpdateProps {
            node_id: "shape".into(),
            patch: NodePatch {
                x: Some(12.0),
                ..Default::default()
            },
        })
        .unwrap();
    engine.dispatch(Command::Redo).unwrap();
    assert_eq!(engine.document().nodes["shape"].props.x, 12.0);
}

#[test]
fn reparent_and_delete_preserve_order_and_undo_subtrees() {
    let mut engine = Engine::new();
    create(&mut engine, None, NodeSpec::new("a", NodeKind::Frame));
    create(&mut engine, None, NodeSpec::new("b", NodeKind::Frame));
    create(
        &mut engine,
        Some("a"),
        NodeSpec::new("child", NodeKind::Frame),
    );
    create(
        &mut engine,
        Some("child"),
        NodeSpec::new("leaf", NodeKind::Image),
    );
    create(
        &mut engine,
        Some("b"),
        NodeSpec::new("sibling", NodeKind::Text),
    );
    let original = engine.document().clone();
    for target in ["child", "a"] {
        assert!(engine
            .dispatch(Command::ReparentNode {
                node_id: "a".into(),
                new_parent_id: target.into(),
                index: None,
            })
            .is_err());
    }
    assert_eq!(engine.document(), &original);
    engine
        .dispatch(Command::ReparentNode {
            node_id: "child".into(),
            new_parent_id: "b".into(),
            index: Some(0),
        })
        .unwrap();
    assert_eq!(engine.document().nodes["b"].children, ["child", "sibling"]);
    assert!(engine.document().nodes["a"].children.is_empty());
    let reparented = engine.document().clone();
    engine
        .dispatch(Command::DeleteNodes {
            node_ids: vec!["b".into(), "child".into()],
        })
        .unwrap();
    assert!(!engine.document().nodes.contains_key("leaf"));
    assert_eq!(engine.document().nodes["root"].children, ["a"]);
    engine.dispatch(Command::Undo).unwrap();
    assert_eq!(engine.document(), &reparented);
    engine.dispatch(Command::Undo).unwrap();
    assert_eq!(engine.document(), &original);
}

#[test]
fn meinter_roundtrip_is_stable_and_loading_resets_history() {
    let mut engine = Engine::new();
    dispatch_json(&mut engine, r#"{"type":"CreateNode","node":{"id":"ข้อความ","kind":"Text","text":{"content":"ภาษาไทย + English","fontFamily":"IBM Plex Sans Thai","fontSize":18,"fontWeight":500,"lineHeight":1.4}}}"#).unwrap();
    let json = to_json(engine.document()).unwrap();
    assert!(json.contains(r#""schemaVersion": "1.0""#));
    assert!(json.contains("ภาษาไทย + English"));
    let saved = from_json(&json).unwrap();
    assert_eq!(engine.document(), &saved);
    assert_eq!(to_json(&saved).unwrap(), json);
    engine.replace_document(saved.clone()).unwrap();
    engine.dispatch(Command::Undo).unwrap();
    assert_eq!(engine.document(), &saved);
}

#[test]
fn codec_rejects_invalid_scene_graphs_and_schema_versions() {
    let mut engine = Engine::new();
    create(&mut engine, None, NodeSpec::new("shape", NodeKind::Rect));
    let mut json = serde_json::to_value(engine.document()).unwrap();
    for (path, invalid) in [
        ("/rootId", serde_json::json!("missing")),
        ("/nodes/shape/id", serde_json::json!("mismatch")),
        ("/nodes/shape/width", serde_json::json!(-1)),
        (
            "/nodes/root/children",
            serde_json::json!(["shape", "shape"]),
        ),
        ("/nodes/root/children", serde_json::json!(["root"])),
        ("/nodes/root/children", serde_json::json!(["missing"])),
        ("/nodes/root/children", serde_json::json!([])),
        ("/nodes/shape/children", serde_json::json!(["root"])),
    ] {
        let mut broken = json.clone();
        *broken.pointer_mut(path).unwrap() = invalid;
        assert!(
            from_json(&broken.to_string()).is_err(),
            "accepted {path}: {broken}"
        );
    }
    assert!(from_json(r#"{"schemaVersion":"1.0","rootId":"r","nodes":{"r":{"id":"r","kind":"Frame","children":[]},"r":{"id":"r","kind":"Frame","children":[]}},"tokens":{}}"#).is_err());
    json["schemaVersion"] = serde_json::json!("2.0");
    assert!(
        matches!(from_json(&json.to_string()), Err(Error::SchemaVersion(version)) if version == "2.0")
    );
}

#[test]
fn export_svg_html_and_tailwind_resolve_tokens_and_preserve_thai() {
    let mut engine = Engine::new();
    engine
        .dispatch(Command::SetToken {
            key: "color.brass".into(),
            value: crate::TokenValue::Color("#d6aa62".into()),
        })
        .unwrap();

    let mut frame = NodeSpec::new("card", NodeKind::Frame);
    frame.props.x = 20.0;
    frame.props.y = 40.0;
    frame.props.width = 320.0;
    frame.props.height = 160.0;
    frame.props.layout_mode = LayoutMode::FlexCol;
    frame.props.gap = TokenOr::Literal(12.0);
    frame.props.fill = Some(TokenOr::reference("color.brass"));
    frame.props.radius = Some(TokenOr::Literal(14.0));
    create(&mut engine, None, frame);

    let mut label = NodeSpec::new("headline", NodeKind::Text);
    label.props.width = 280.0;
    label.props.height = 48.0;
    label.props.fill = Some(TokenOr::Literal("#20201f".into()));
    label.props.text = Some(crate::TextProps {
        content: "สวัสดี <meInter>".into(),
        font_family: "IBM Plex Sans Thai".into(),
        font_size: TokenOr::Literal(24.0),
        font_weight: 700,
        line_height: 1.4,
    });
    create(&mut engine, Some("card"), label);

    let svg = crate::export_svg(engine.document()).unwrap();
    assert!(svg.contains(r#"viewBox="20 40 320 160""#));
    assert!(svg.contains(r##"fill="#d6aa62""##));
    assert!(svg.contains(r#"letter-spacing="0""#));
    assert!(svg.contains("สวัสดี &lt;meInter&gt;"));

    let html = crate::export_html_css(engine.document()).unwrap();
    assert!(html.contains("--color-brass: #d6aa62;"));
    assert!(html.contains("var(--color-brass)"));
    assert!(html.contains("display: flex; flex-direction: column"));
    assert!(html.contains("letter-spacing: 0"));
    assert!(html.contains("สวัสดี &lt;meInter&gt;"));

    let tw = crate::export_tailwind(engine.document()).unwrap();
    assert!(tw.contains("flex flex-col"));
    assert!(tw.contains("bg-[#d6aa62]"));
    assert!(tw.contains("rounded-[14px]"));
    assert!(tw.contains("tracking-normal"));
    assert!(tw.contains("สวัสดี &lt;meInter&gt;"));
}
