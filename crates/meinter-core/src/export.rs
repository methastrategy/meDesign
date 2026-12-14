use std::collections::HashMap;
use std::fmt::Write as _;

use crate::{
    compute_layout, AlignItems, ComputedRect, Document, Error, Fill, JustifyContent, LayoutMode,
    Node, NodeId, NodeKind, Stroke, TokenOr,
};

pub fn export_svg(doc: &Document) -> Result<String, Error> {
    let layout = compute_layout(doc)?;
    let (vx, vy, vw, vh) = scene_view_box(doc, &layout);

    let mut out = String::new();
    let _ = writeln!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{vw}" height="{vh}" viewBox="{vx} {vy} {vw} {vh}">"#,
        vx = fmt_num(vx),
        vy = fmt_num(vy),
        vw = fmt_num(vw),
        vh = fmt_num(vh),
    );

    if let Some(root) = doc.nodes.get(&doc.root_id) {
        if root.props.fill.is_some() || root.props.stroke.is_some() {
            append_svg_node(&mut out, doc, root, &layout, 1)?;
        } else {
            for child_id in &root.children {
                if let Some(child) = doc.nodes.get(child_id) {
                    append_svg_node(&mut out, doc, child, &layout, 1)?;
                }
            }
        }
    }

    out.push_str("</svg>\n");
    Ok(out)
}

pub fn export_html_css(doc: &Document) -> Result<String, Error> {
    let layout = compute_layout(doc)?;
    let mut css = String::new();
    let mut body = String::new();

    css.push_str(":root {\n");
    for (k, v) in &doc.tokens.color {
        let _ = writeln!(css, "  --color-{}: {};", css_ident(k), v);
    }
    for (k, v) in &doc.tokens.spacing {
        let _ = writeln!(css, "  --spacing-{}: {}px;", css_ident(k), fmt_num(*v));
    }
    for (k, v) in &doc.tokens.radius {
        let _ = writeln!(css, "  --radius-{}: {}px;", css_ident(k), fmt_num(*v));
    }
    for (k, v) in &doc.tokens.font_size {
        let _ = writeln!(css, "  --font-size-{}: {}px;", css_ident(k), fmt_num(*v));
    }
    css.push_str("}\n");
    css.push_str("*, *::before, *::after { box-sizing: border-box; }\n");
    css.push_str(
        "body { margin: 0; font-family: 'IBM Plex Sans Thai', 'Plus Jakarta Sans', sans-serif; }\n",
    );

    let mut class_idx = 0usize;
    if let Some(root) = doc.nodes.get(&doc.root_id) {
        for child_id in &root.children {
            if let Some(child) = doc.nodes.get(child_id) {
                append_html_node(
                    &mut body,
                    &mut css,
                    doc,
                    child,
                    LayoutMode::Free,
                    None,
                    &layout,
                    &mut class_idx,
                    2,
                )?;
            }
        }
    }

    let mut html = String::new();
    html.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n");
    html.push_str("  <meta charset=\"UTF-8\" />\n");
    html.push_str("  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\" />\n");
    html.push_str("  <title>meInter Export</title>\n");
    html.push_str("  <link rel=\"stylesheet\" href=\"https://fonts.googleapis.com/css2?family=IBM+Plex+Sans+Thai:wght@400;500;600;700&family=Plus+Jakarta+Sans:wght@400;500;600;700&display=swap\" />\n");
    html.push_str("  <style>\n");
    for line in css.lines() {
        let _ = writeln!(html, "    {line}");
    }
    html.push_str("  </style>\n</head>\n<body>\n");
    html.push_str(&body);
    html.push_str("</body>\n</html>\n");
    Ok(html)
}

pub fn export_tailwind(doc: &Document) -> Result<String, Error> {
    let layout = compute_layout(doc)?;
    let mut out = String::new();
    out.push_str("<div class=\"relative w-full min-h-screen font-['IBM_Plex_Sans_Thai','Plus_Jakarta_Sans',sans-serif]\">\n");

    if let Some(root) = doc.nodes.get(&doc.root_id) {
        for child_id in &root.children {
            if let Some(child) = doc.nodes.get(child_id) {
                append_tailwind_node(&mut out, doc, child, LayoutMode::Free, None, &layout, 1)?;
            }
        }
    }

    out.push_str("</div>\n");
    Ok(out)
}

fn scene_view_box(doc: &Document, layout: &HashMap<NodeId, ComputedRect>) -> (f32, f32, f32, f32) {
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;

    for (id, rect) in layout {
        if id == &doc.root_id {
            continue;
        }
        min_x = min_x.min(rect.x);
        min_y = min_y.min(rect.y);
        max_x = max_x.max(rect.x + rect.width);
        max_y = max_y.max(rect.y + rect.height);
    }

    if min_x.is_finite() && max_x > min_x && max_y > min_y {
        (min_x, min_y, max_x - min_x, max_y - min_y)
    } else if let Some(root_rect) = layout.get(&doc.root_id) {
        (
            root_rect.x,
            root_rect.y,
            root_rect.width.max(1.0),
            root_rect.height.max(1.0),
        )
    } else {
        (0.0, 0.0, 1280.0, 720.0)
    }
}

fn append_svg_node(
    out: &mut String,
    doc: &Document,
    node: &Node,
    layout: &HashMap<NodeId, ComputedRect>,
    depth: usize,
) -> Result<(), Error> {
    let rect = layout.get(&node.id).copied().unwrap_or(ComputedRect {
        x: node.props.x,
        y: node.props.y,
        width: node.props.width,
        height: node.props.height,
    });
    let pad = "  ".repeat(depth);

    let fill = match &node.props.fill {
        Some(f) => doc.tokens.resolve_color(f)?.to_owned(),
        None => "none".to_owned(),
    };
    let (stroke, stroke_w) = resolve_stroke_values(doc, node.props.stroke.as_ref())?;

    match node.kind {
        NodeKind::Frame | NodeKind::Rect | NodeKind::Image => {
            let rx = match &node.props.radius {
                Some(r) => doc.tokens.resolve_radius(r)?,
                None => 0.0,
            };
            let _ = write!(
                out,
                r#"{pad}<rect id="{id}" x="{x}" y="{y}" width="{w}" height="{h}""#,
                id = escape_xml(&node.id),
                x = fmt_num(rect.x),
                y = fmt_num(rect.y),
                w = fmt_num(rect.width),
                h = fmt_num(rect.height),
            );
            if rx > 0.0 {
                let _ = write!(out, r#" rx="{rx}" ry="{rx}""#, rx = fmt_num(rx));
            }
            let _ = write!(out, r#" fill="{fill}""#, fill = escape_xml(&fill));
            if let Some(sc) = stroke {
                let _ = write!(
                    out,
                    r#" stroke="{sc}" stroke-width="{sw}""#,
                    sc = escape_xml(&sc),
                    sw = fmt_num(stroke_w),
                );
            }
            out.push_str(" />\n");
        }
        NodeKind::Ellipse => {
            let cx = rect.x + rect.width * 0.5;
            let cy = rect.y + rect.height * 0.5;
            let rx = rect.width * 0.5;
            let ry = rect.height * 0.5;
            let _ = write!(
                out,
                r#"{pad}<ellipse id="{id}" cx="{cx}" cy="{cy}" rx="{rx}" ry="{ry}" fill="{fill}""#,
                id = escape_xml(&node.id),
                cx = fmt_num(cx),
                cy = fmt_num(cy),
                rx = fmt_num(rx),
                ry = fmt_num(ry),
                fill = escape_xml(&fill),
            );
            if let Some(sc) = stroke {
                let _ = write!(
                    out,
                    r#" stroke="{sc}" stroke-width="{sw}""#,
                    sc = escape_xml(&sc),
                    sw = fmt_num(stroke_w),
                );
            }
            out.push_str(" />\n");
        }
        NodeKind::Text => {
            if let Some(text) = &node.props.text {
                let font_size = doc.tokens.resolve_font_size(&text.font_size)?;
                let line_px = font_size * text.line_height;
                let text_fill = if fill == "none" { "#f3ecdf" } else { fill.as_str() };
                let _ = writeln!(
                    out,
                    r#"{pad}<text id="{id}" x="{x}" y="{y}" fill="{fill}" font-family="IBM Plex Sans Thai, Plus Jakarta Sans, sans-serif" font-size="{fs}" font-weight="{fw}" letter-spacing="0">"#,
                    id = escape_xml(&node.id),
                    x = fmt_num(rect.x),
                    y = fmt_num(rect.y + font_size),
                    fill = escape_xml(text_fill),
                    fs = fmt_num(font_size),
                    fw = text.font_weight,
                );
                for (i, line) in text.content.split('\n').enumerate() {
                    let dy = if i == 0 { 0.0 } else { line_px };
                    let _ = writeln!(
                        out,
                        r#"{pad}  <tspan x="{x}" dy="{dy}">{txt}</tspan>"#,
                        x = fmt_num(rect.x),
                        dy = fmt_num(dy),
                        txt = escape_xml(line),
                    );
                }
                let _ = writeln!(out, "{pad}</text>");
            }
        }
    }

    for child_id in &node.children {
        if let Some(child) = doc.nodes.get(child_id) {
            append_svg_node(out, doc, child, layout, depth)?;
        }
    }

    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn append_html_node(
    body: &mut String,
    css: &mut String,
    doc: &Document,
    node: &Node,
    parent_layout: LayoutMode,
    parent_rect: Option<ComputedRect>,
    layout: &HashMap<NodeId, ComputedRect>,
    class_idx: &mut usize,
    depth: usize,
) -> Result<(), Error> {
    let rect = layout.get(&node.id).copied().unwrap_or(ComputedRect {
        x: node.props.x,
        y: node.props.y,
        width: node.props.width,
        height: node.props.height,
    });
    *class_idx += 1;
    let cls = format!("meinter-n-{}", *class_idx);

    let mut rules = Vec::new();
    if parent_layout == LayoutMode::Free {
        let px = parent_rect.map(|r| r.x).unwrap_or(0.0);
        let py = parent_rect.map(|r| r.y).unwrap_or(0.0);
        rules.push("position: absolute".to_owned());
        rules.push(format!("left: {}px", fmt_num(rect.x - px)));
        rules.push(format!("top: {}px", fmt_num(rect.y - py)));
    }
    rules.push(format!("width: {}px", fmt_num(rect.width)));
    rules.push(format!("height: {}px", fmt_num(rect.height)));

    if node.kind == NodeKind::Frame {
        match node.props.layout_mode {
            LayoutMode::Free => rules.push("position: relative".to_owned()),
            LayoutMode::FlexRow => {
                rules.push("display: flex".to_owned());
                rules.push("flex-direction: row".to_owned());
            }
            LayoutMode::FlexCol => {
                rules.push("display: flex".to_owned());
                rules.push("flex-direction: column".to_owned());
            }
        }
        if node.props.layout_mode != LayoutMode::Free {
            rules.push(format!(
                "gap: {}",
                css_spacing_expr(doc, &node.props.gap)?
            ));
            rules.push(format!(
                "padding: {} {} {} {}",
                css_spacing_expr(doc, &node.props.padding.top)?,
                css_spacing_expr(doc, &node.props.padding.right)?,
                css_spacing_expr(doc, &node.props.padding.bottom)?,
                css_spacing_expr(doc, &node.props.padding.left)?,
            ));
            rules.push(format!(
                "align-items: {}",
                css_align(node.props.align_items)
            ));
            rules.push(format!(
                "justify-content: {}",
                css_justify(node.props.justify_content)
            ));
        }
    }

    if node.kind == NodeKind::Text {
        if let Some(fill) = &node.props.fill {
            rules.push(format!("color: {}", css_color_expr(doc, fill)?));
        }
        if let Some(text) = &node.props.text {
            rules.push(format!(
                "font-size: {}",
                css_font_size_expr(doc, &text.font_size)?
            ));
            rules.push(format!("font-weight: {}", text.font_weight));
            rules.push(format!("line-height: {}", fmt_num(text.line_height)));
            rules.push("letter-spacing: 0".to_owned());
            rules.push("white-space: pre-wrap".to_owned());
        }
    } else {
        if let Some(fill) = &node.props.fill {
            rules.push(format!("background: {}", css_color_expr(doc, fill)?));
        }
        if let Some(stroke) = &node.props.stroke {
            let (color, width) = css_stroke_expr(doc, stroke)?;
            rules.push(format!("border: {width} solid {color}"));
        }
        if node.kind == NodeKind::Ellipse {
            rules.push("border-radius: 9999px".to_owned());
        } else if let Some(radius) = &node.props.radius {
            rules.push(format!("border-radius: {}", css_radius_expr(doc, radius)?));
        }
    }

    let _ = writeln!(css, ".{cls} {{ {}; }}", rules.join("; "));

    let pad = "  ".repeat(depth);
    let tag = if node.kind == NodeKind::Text { "p" } else { "div" };
    if node.kind == NodeKind::Text {
        let content = node
            .props
            .text
            .as_ref()
            .map(|t| escape_xml(&t.content))
            .unwrap_or_default();
        let _ = writeln!(body, r#"{pad}<{tag} class="{cls}">{content}</{tag}>"#);
    } else if node.children.is_empty() {
        let _ = writeln!(body, r#"{pad}<{tag} class="{cls}"></{tag}>"#);
    } else {
        let _ = writeln!(body, r#"{pad}<{tag} class="{cls}">"#);
        for child_id in &node.children {
            if let Some(child) = doc.nodes.get(child_id) {
                append_html_node(
                    body,
                    css,
                    doc,
                    child,
                    node.props.layout_mode,
                    Some(rect),
                    layout,
                    class_idx,
                    depth + 1,
                )?;
            }
        }
        let _ = writeln!(body, "{pad}</{tag}>");
    }

    Ok(())
}

fn append_tailwind_node(
    out: &mut String,
    doc: &Document,
    node: &Node,
    parent_layout: LayoutMode,
    parent_rect: Option<ComputedRect>,
    layout: &HashMap<NodeId, ComputedRect>,
    depth: usize,
) -> Result<(), Error> {
    let rect = layout.get(&node.id).copied().unwrap_or(ComputedRect {
        x: node.props.x,
        y: node.props.y,
        width: node.props.width,
        height: node.props.height,
    });
    let mut classes = Vec::new();

    if parent_layout == LayoutMode::Free {
        let px = parent_rect.map(|r| r.x).unwrap_or(0.0);
        let py = parent_rect.map(|r| r.y).unwrap_or(0.0);
        classes.push("absolute".to_owned());
        classes.push(format!("left-[{}px]", fmt_num(rect.x - px)));
        classes.push(format!("top-[{}px]", fmt_num(rect.y - py)));
    }
    classes.push(format!("w-[{}px]", fmt_num(rect.width)));
    classes.push(format!("h-[{}px]", fmt_num(rect.height)));

    if node.kind == NodeKind::Frame {
        match node.props.layout_mode {
            LayoutMode::Free => {
                if parent_layout != LayoutMode::Free {
                    classes.push("relative".to_owned());
                }
            }
            LayoutMode::FlexRow => classes.push("flex flex-row".to_owned()),
            LayoutMode::FlexCol => classes.push("flex flex-col".to_owned()),
        }
        if node.props.layout_mode != LayoutMode::Free {
            let gap = doc.tokens.resolve_spacing(&node.props.gap)?;
            if gap > 0.0 {
                classes.push(format!("gap-[{}px]", fmt_num(gap)));
            }
            classes.push(match node.props.align_items {
                AlignItems::Start => "items-start".to_owned(),
                AlignItems::Center => "items-center".to_owned(),
                AlignItems::End => "items-end".to_owned(),
                AlignItems::Stretch => "items-stretch".to_owned(),
            });
            classes.push(match node.props.justify_content {
                JustifyContent::Start => "justify-start".to_owned(),
                JustifyContent::Center => "justify-center".to_owned(),
                JustifyContent::End => "justify-end".to_owned(),
                JustifyContent::SpaceBetween => "justify-between".to_owned(),
                JustifyContent::SpaceAround => "justify-around".to_owned(),
                JustifyContent::SpaceEvenly => "justify-evenly".to_owned(),
            });
        }
    }

    if node.kind == NodeKind::Text {
        if let Some(fill) = &node.props.fill {
            let color = doc.tokens.resolve_color(fill)?;
            classes.push(format!("text-[{}]", tw_val(color)));
        }
        if let Some(text) = &node.props.text {
            let size = doc.tokens.resolve_font_size(&text.font_size)?;
            classes.push(format!("text-[{}px]", fmt_num(size)));
            classes.push(match text.font_weight {
                700.. => "font-bold".to_owned(),
                600..=699 => "font-semibold".to_owned(),
                500..=599 => "font-medium".to_owned(),
                _ => "font-normal".to_owned(),
            });
            classes.push(format!("leading-[{}]", fmt_num(text.line_height)));
            classes.push("tracking-normal whitespace-pre-wrap".to_owned());
        }
    } else {
        if let Some(fill) = &node.props.fill {
            let color = doc.tokens.resolve_color(fill)?;
            classes.push(format!("bg-[{}]", tw_val(color)));
        }
        if let (Some(sc), sw) = resolve_stroke_values(doc, node.props.stroke.as_ref())? {
            classes.push(format!("border border-[{}px] border-[{}]", fmt_num(sw), tw_val(&sc)));
        }
        if node.kind == NodeKind::Ellipse {
            classes.push("rounded-full".to_owned());
        } else if let Some(radius) = &node.props.radius {
            let r = doc.tokens.resolve_radius(radius)?;
            if r > 0.0 {
                classes.push(format!("rounded-[{}px]", fmt_num(r)));
            }
        }
    }

    let pad = "  ".repeat(depth);
    let class_attr = classes.join(" ");
    if node.kind == NodeKind::Text {
        let content = node
            .props
            .text
            .as_ref()
            .map(|t| escape_xml(&t.content))
            .unwrap_or_default();
        let _ = writeln!(out, r#"{pad}<p class="{class_attr}">{content}</p>"#);
    } else if node.children.is_empty() {
        let _ = writeln!(out, r#"{pad}<div class="{class_attr}"></div>"#);
    } else {
        let _ = writeln!(out, r#"{pad}<div class="{class_attr}">"#);
        for child_id in &node.children {
            if let Some(child) = doc.nodes.get(child_id) {
                append_tailwind_node(
                    out,
                    doc,
                    child,
                    node.props.layout_mode,
                    Some(rect),
                    layout,
                    depth + 1,
                )?;
            }
        }
        let _ = writeln!(out, "{pad}</div>");
    }

    Ok(())
}

fn resolve_stroke_values(
    doc: &Document,
    stroke: Option<&Stroke>,
) -> Result<(Option<String>, f32), Error> {
    match stroke {
        None => Ok((None, 0.0)),
        Some(Stroke::Color(c)) => Ok((Some(doc.tokens.resolve_color(c)?.to_owned()), 1.0)),
        Some(Stroke::Styled(s)) => Ok((
            Some(doc.tokens.resolve_color(&s.color)?.to_owned()),
            doc.tokens.resolve_spacing(&s.width)?,
        )),
    }
}

fn css_color_expr(doc: &Document, fill: &Fill) -> Result<String, Error> {
    match fill {
        TokenOr::Literal(c) => Ok(c.clone()),
        TokenOr::Reference(r) => {
            doc.tokens.resolve_color(fill)?;
            Ok(format!("var(--color-{})", css_ident(r.key.trim_start_matches("color."))))
        }
    }
}

fn css_spacing_expr(doc: &Document, val: &TokenOr<f32>) -> Result<String, Error> {
    match val {
        TokenOr::Literal(v) => Ok(format!("{}px", fmt_num(*v))),
        TokenOr::Reference(r) => {
            doc.tokens.resolve_spacing(val)?;
            Ok(format!("var(--spacing-{})", css_ident(r.key.trim_start_matches("spacing."))))
        }
    }
}

fn css_radius_expr(doc: &Document, val: &TokenOr<f32>) -> Result<String, Error> {
    match val {
        TokenOr::Literal(v) => Ok(format!("{}px", fmt_num(*v))),
        TokenOr::Reference(r) => {
            doc.tokens.resolve_radius(val)?;
            Ok(format!("var(--radius-{})", css_ident(r.key.trim_start_matches("radius."))))
        }
    }
}

fn css_font_size_expr(doc: &Document, val: &TokenOr<f32>) -> Result<String, Error> {
    match val {
        TokenOr::Literal(v) => Ok(format!("{}px", fmt_num(*v))),
        TokenOr::Reference(r) => {
            doc.tokens.resolve_font_size(val)?;
            Ok(format!(
                "var(--font-size-{})",
                css_ident(r.key.trim_start_matches("fontSize."))
            ))
        }
    }
}

fn css_stroke_expr(doc: &Document, stroke: &Stroke) -> Result<(String, String), Error> {
    match stroke {
        Stroke::Color(c) => Ok((css_color_expr(doc, c)?, "1px".to_owned())),
        Stroke::Styled(s) => Ok((
            css_color_expr(doc, &s.color)?,
            css_spacing_expr(doc, &s.width)?,
        )),
    }
}

fn css_align(align: AlignItems) -> &'static str {
    match align {
        AlignItems::Start => "flex-start",
        AlignItems::Center => "center",
        AlignItems::End => "flex-end",
        AlignItems::Stretch => "stretch",
    }
}

fn css_justify(justify: JustifyContent) -> &'static str {
    match justify {
        JustifyContent::Start => "flex-start",
        JustifyContent::Center => "center",
        JustifyContent::End => "flex-end",
        JustifyContent::SpaceBetween => "space-between",
        JustifyContent::SpaceAround => "space-around",
        JustifyContent::SpaceEvenly => "space-evenly",
    }
}

fn css_ident(raw: &str) -> String {
    raw.trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect()
}

fn tw_val(raw: &str) -> String {
    raw.trim().replace(' ', "_")
}

fn fmt_num(n: f32) -> String {
    if (n - n.round()).abs() < 0.005 {
        format!("{}", n.round() as i32)
    } else {
        format!("{n:.2}")
    }
}

fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}
