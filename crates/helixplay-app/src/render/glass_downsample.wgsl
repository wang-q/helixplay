// Downsamples the tonemapped scene for the frosted-glass backdrop.
// Ported from the reference implementation (starwhirl); the pipeline this app
// changes, and why, is in `glass.rs`.
//
// Nine bilinear taps spaced four source pixels apart average a 12x12 area into
// one texel; the composite pass then upsamples this texture with a linear
// sampler, which gives the soft, mip-like blur the reference uses.

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var scene_sampler: sampler;

@fragment
fn fs_downsample(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let dims = vec2<f32>(textureDimensions(scene));
    let step = 4.0 / dims;
    var color = vec3(0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let offset = vec2<f32>(f32(x), f32(y)) * step;
            color += textureSample(scene, scene_sampler, uv + offset).rgb;
        }
    }
    return vec4(color / 9.0, 1.0);
}
