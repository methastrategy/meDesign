struct View {
    size: vec2f,
    pan: vec2f,
    zoom: f32,
    pixel: f32,
    srgb_target: f32,
    padding: f32,
}
@group(0) @binding(0) var<uniform> view: View;

struct Vertex {
    @builtin(position) clip: vec4f,
    @location(0) point: vec2f,
    @location(1) half_size: vec2f,
    @location(2) fill: vec4f,
    @location(3) stroke: vec4f,
    @location(4) params: vec3f,
    @location(5) world: vec2f,
}

@vertex fn vs_main(
    @builtin(vertex_index) vertex: u32,
    @location(0) bounds: vec4f,
    @location(1) fill: vec4f,
    @location(2) stroke: vec4f,
    @location(3) params: vec4f,
) -> Vertex {
    let points = array<vec2f, 6>(
        vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(-1.0, 1.0),
        vec2f(-1.0, 1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0),
    );
    let half_size = bounds.zw * 0.5;
    let point = points[vertex] * (half_size + vec2f(view.pixel));
    let world = bounds.xy + half_size + point;
    let screen = world * view.zoom + view.pan;
    let clip = (screen / view.size * 2.0 - 1.0) * vec2f(1.0, -1.0);
    return Vertex(vec4f(clip, 0.0, 1.0), point, half_size, fill, stroke, params.xyz, world);
}

fn box_distance(point: vec2f, size: vec2f, radius: f32) -> f32 {
    let offset = abs(point) - size + vec2f(radius);
    return length(max(offset, vec2f(0.0))) + min(max(offset.x, offset.y), 0.0) - radius;
}

// Gradient-corrected ellipse distance near the boundary, in document units.
fn ellipse_distance(point: vec2f, size: vec2f) -> f32 {
    let unit = point / size;
    let radial = length(unit);
    return radial * (radial - 1.0) / max(length(unit / size), 0.000001)
        - select(0.0, min(size.x, size.y), radial < 0.000001);
}

fn linearize(rgb: vec3f) -> vec3f {
    let low = rgb / 12.92;
    let high = pow((rgb + 0.055) / 1.055, vec3f(2.4));
    return select(high, low, rgb <= vec3f(0.04045));
}

fn output_color(color: vec4f) -> vec4f {
    return vec4f(select(color.rgb, linearize(color.rgb), view.srgb_target > 0.5), color.a);
}

@fragment fn fs_main(input: Vertex) -> @location(0) vec4f {
    let shape = input.params.z;
    if shape > 1.5 {
        // Adapt the grid by powers of two so it stays legible at both zoom limits.
        let spacing = 24.0 * exp2(ceil(log2(max(1.0, 14.0 / (24.0 * view.zoom)))));
        let grid = abs(fract(input.world / spacing + vec2f(0.5)) - vec2f(0.5)) * spacing;
        let dot = 1.0 - smoothstep(0.25, 1.25, length(grid) * view.zoom);
        return output_color(mix(input.fill, input.stroke, dot));
    }

    let distance = select(
        box_distance(input.point, input.half_size, input.params.x),
        ellipse_distance(input.point, max(input.half_size, vec2f(0.00001))),
        shape > 0.5,
    );
    let aa = view.pixel * 0.5;
    let coverage = 1.0 - smoothstep(-aa, aa, distance);
    let stroke = select(0.0, 1.0 - smoothstep(-aa, aa, -distance - input.params.y), input.params.y > 0.0);
    let stroke_alpha = input.stroke.a * stroke;
    let fill_alpha = input.fill.a * (1.0 - stroke_alpha);
    let alpha = stroke_alpha + fill_alpha;
    let premultiplied = input.stroke.rgb * stroke_alpha + input.fill.rgb * fill_alpha;
    let rgb = premultiplied / max(alpha, 0.000001);
    return output_color(vec4f(rgb, alpha * coverage));
}
