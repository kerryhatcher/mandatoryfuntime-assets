// Frame coordinates are centered metres for tiles and clip space for thumbnails.
@group(0) @binding(0) var<uniform> view: vec4<f32>;

struct Vertex {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
}

@vertex
fn vertex(@location(0) pos: vec3<f32>, @location(1) color: vec3<f32>) -> Vertex {
    let xy = (pos.xy - view.xy) * view.z;
    // Return rows south to north, as expected by the existing image encoders.
    return Vertex(vec4(xy.x, -xy.y, 0.5 + pos.z * view.w * 0.5, 1.0), color);
}

@fragment
fn fragment(in: Vertex) -> @location(0) vec4<f32> {
    return vec4(pow(max(in.color, vec3(0.0)), vec3(0.4545)), 1.0);
}
