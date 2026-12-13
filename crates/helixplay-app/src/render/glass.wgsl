// Frosted-glass composite for the HUD panels.
// Ported from the reference implementation (starwhirl); the pipeline this app
// changes, and why, is in `glass.rs`.
//
// Runs after tonemapping and before the UI pass. Pixels inside a panel's
// rounded rectangle are replaced with the downsampled backdrop; the UI then
// draws the panel fill and text on top.

struct GlassParams {
    // xy = top-left in physical pixels, zw = size.
    rects: array<vec4<f32>, 16>,
    // Corner radii, four per vec4.
    radii: array<vec4<f32>, 4>,
    // Panel fill alpha, four per vec4.
    opacities: array<vec4<f32>, 4>,
    resolution: vec2<f32>,
    count: u32,
};

@group(0) @binding(0) var<uniform> glass: GlassParams;
@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var blurred_texture: texture_2d<f32>;
@group(0) @binding(3) var scene_sampler: sampler;

fn rounded_mask(pixel: vec2<f32>, rect: vec4<f32>, radius: f32) -> f32 {
    let half_size = rect.zw * 0.5;
    let r = min(radius, min(half_size.x, half_size.y));
    let local = abs(pixel - (rect.xy + half_size)) - (half_size - vec2(r));
    let distance = length(max(local, vec2(0.0))) + min(max(local.x, local.y), 0.0) - r;
    return 1.0 - smoothstep(-1.0, 1.0, distance);
}

@fragment
fn fs_glass(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let scene_color = textureSampleLevel(scene, scene_sampler, uv, 0.0);
    let pixel = uv * glass.resolution;

    var mask = 0.0;
    for (var i = 0u; i < glass.count; i++) {
        let rect = glass.rects[i];
        let radius = glass.radii[i / 4u][i % 4u];
        let opacity = glass.opacities[i / 4u][i % 4u];
        mask = max(mask, rounded_mask(pixel, rect, radius) * opacity);
    }
    if mask <= 0.001 {
        return scene_color;
    }

    let blurred = textureSampleLevel(blurred_texture, scene_sampler, uv, 0.0).rgb;
    // Slight darkening keeps the labels readable over bright blurs (the UI fill
    // on top is only a light tint).
    let frosted = mix(scene_color.rgb, blurred * 0.82, mask);
    return vec4(frosted, scene_color.a);
}
