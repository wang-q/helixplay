//! Frosted-glass composite for HUD panels and the gallery drawer.
//!
//! Ported from the reference implementation (starwhirl); the only change is
//! the core pipeline: this app renders through `Camera2d`, so the pass runs in
//! `Core2d` instead of `Core3d`.
//!
//! The reference draws a blurred backdrop behind every `Glass()` panel. Bevy
//! renders the UI after post-processing, so this pass runs in `Core2d` between
//! tonemapping and the UI pass: it first downsamples the tonemapped scene to an
//! eighth of its size, then composites that smooth backdrop into the panel
//! rectangles (rounded SDF) before swapping the view target.

use bevy::asset::{AssetServer, embedded_asset, load_embedded_asset};
use bevy::camera::visibility::VisibilitySystems;
use bevy::core_pipeline::tonemapping::tonemapping;
use bevy::core_pipeline::{Core2d, Core2dSystems, FullscreenShader};
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::RenderStartup;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
    Buffer, BufferDescriptor, BufferId, BufferUsages, CachedRenderPipelineId,
    ColorTargetState, ColorWrites, Extent3d, FilterMode, FragmentState, LoadOp,
    MultisampleState, Operations, PipelineCache, RenderPassColorAttachment,
    RenderPassDescriptor, RenderPipelineDescriptor, Sampler, SamplerBindingType,
    SamplerDescriptor, ShaderStages, ShaderType, StoreOp, TextureDescriptor,
    TextureDimension, TextureFormat, TextureSampleType, TextureUsages, TextureView,
    TextureViewId,
    binding_types::{sampler, texture_2d, uniform_buffer},
    encase::UniformBuffer,
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::view::{ExtractedView, ViewTarget};
use bevy::ui::{ComputedNode, UiGlobalTransform, UiSystems};

use crate::theme::GLASS_ALPHA;

/// Maximum number of glass panels blurred per frame; matches the shader array.
const MAX_PANELS: usize = 16;

/// Downsample factor of the blurred backdrop.
const BLUR_DOWNSCALE: u32 = 8;

/// Marks a UI panel whose backdrop should be blurred.
#[derive(Component)]
pub struct GlassSurface;

/// Screen-space rectangles of the visible glass panels, extracted to the render world.
#[derive(Resource, Clone)]
pub struct GlassPanels {
    rects: [Vec4; MAX_PANELS],
    radii: [Vec4; MAX_PANELS / 4],
    opacities: [Vec4; MAX_PANELS / 4],
    count: u32,
}

impl Default for GlassPanels {
    fn default() -> Self {
        Self {
            rects: [Vec4::ZERO; MAX_PANELS],
            radii: [Vec4::ZERO; MAX_PANELS / 4],
            opacities: [Vec4::ZERO; MAX_PANELS / 4],
            count: 0,
        }
    }
}

impl ExtractResource<RenderApp> for GlassPanels {
    type Source = GlassPanels;

    fn extract_resource(source: &Self::Source) -> Self {
        source.clone()
    }
}

/// Uniform block; field order must match `GlassParams` in `glass.wgsl`.
#[derive(Clone, Copy, ShaderType)]
struct GlassParams {
    rects: [Vec4; MAX_PANELS],
    radii: [Vec4; MAX_PANELS / 4],
    opacities: [Vec4; MAX_PANELS / 4],
    resolution: Vec2,
    count: u32,
}

/// Render-world resources created once at startup.
#[derive(Resource)]
pub(super) struct GlassPipeline {
    composite_layout: BindGroupLayoutDescriptor,
    downsample_layout: BindGroupLayoutDescriptor,
    composite_shader: Handle<Shader>,
    downsample_shader: Handle<Shader>,
    sampler: Sampler,
}

/// Downsampled backdrop, recreated when the viewport changes.
struct BlurTarget {
    size: UVec2,
    view: TextureView,
}

/// Per-view pipeline, uniform and bind-group state.
#[derive(Resource, Default)]
pub(super) struct GlassRenderState {
    composite_pipeline: Option<CachedRenderPipelineId>,
    downsample_pipeline: Option<CachedRenderPipelineId>,
    format: Option<TextureFormat>,
    uniform: Option<Buffer>,
    blur: Option<BlurTarget>,
    composite_bind_group: Option<(BufferId, TextureViewId, TextureViewId, BindGroup)>,
    downsample_bind_group: Option<(TextureViewId, BindGroup)>,
}

/// Records the visible glass panels in physical pixels after UI layout.
pub fn collect_glass_panels(
    surfaces: Query<
        (
            &ComputedNode,
            &UiGlobalTransform,
            &InheritedVisibility,
            &BackgroundColor,
        ),
        With<GlassSurface>,
    >,
    mut panels: ResMut<GlassPanels>,
) {
    panels.count = 0;
    for (node, transform, visibility, background) in &surfaces {
        if !visibility.get() || panels.count as usize >= MAX_PANELS {
            continue;
        }
        let size = node.size();
        if size.x < 1.0 || size.y < 1.0 {
            continue;
        }
        let center = transform.translation;
        let index = panels.count as usize;
        panels.rects[index] = Vec4::new(
            center.x - size.x * 0.5,
            center.y - size.y * 0.5,
            size.x,
            size.y,
        );
        panels.radii[index / 4][index % 4] = node
            .border_radius
            .top_left
            .x
            .max(node.border_radius.top_left.y);
        panels.opacities[index / 4][index % 4] =
            (background.0.alpha() / GLASS_ALPHA).clamp(0.0, 1.0);
        panels.count += 1;
    }
}

pub(super) fn init_pipeline(
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    asset_server: Res<AssetServer>,
) {
    let composite_layout = BindGroupLayoutDescriptor::new(
        "glass_composite_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                uniform_buffer::<GlassParams>(false),
                texture_2d(TextureSampleType::Float { filterable: true }),
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
            ),
        ),
    );
    let downsample_layout = BindGroupLayoutDescriptor::new(
        "glass_downsample_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
            ),
        ),
    );
    commands.insert_resource(GlassPipeline {
        composite_layout,
        downsample_layout,
        composite_shader: load_embedded_asset!(asset_server.as_ref(), "glass.wgsl"),
        downsample_shader: load_embedded_asset!(
            asset_server.as_ref(),
            "glass_downsample.wgsl"
        ),
        sampler: render_device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..default()
        }),
    });
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_glass(
    view: ViewQuery<(&ExtractedView, &ViewTarget)>,
    panels: Option<Res<GlassPanels>>,
    glass_pipeline: Option<Res<GlassPipeline>>,
    fullscreen: Res<FullscreenShader>,
    mut state: ResMut<GlassRenderState>,
    pipeline_cache: Res<PipelineCache>,
    render_queue: Res<RenderQueue>,
    mut ctx: RenderContext,
) {
    let (Some(panels), Some(glass_pipeline)) = (panels, glass_pipeline) else {
        return;
    };
    if panels.count == 0 {
        return;
    }
    let (view, target) = view.into_inner();
    let format = target.main_texture_format();
    let viewport = UVec2::new(view.viewport.z, view.viewport.w);
    let render_device = ctx.render_device().clone();

    let GlassRenderState {
        composite_pipeline,
        downsample_pipeline,
        format: pipeline_format,
        uniform,
        blur,
        composite_bind_group,
        downsample_bind_group,
    } = &mut *state;
    if *pipeline_format != Some(format) {
        *composite_pipeline =
            Some(pipeline_cache.queue_render_pipeline(pipeline_descriptor(
                &glass_pipeline.composite_layout,
                &glass_pipeline.composite_shader,
                &fullscreen,
                format,
                "fs_glass",
            )));
        *downsample_pipeline =
            Some(pipeline_cache.queue_render_pipeline(pipeline_descriptor(
                &glass_pipeline.downsample_layout,
                &glass_pipeline.downsample_shader,
                &fullscreen,
                format,
                "fs_downsample",
            )));
        *pipeline_format = Some(format);
        *blur = None;
        *composite_bind_group = None;
        *downsample_bind_group = None;
        *uniform = None;
    }

    let blur_size = (viewport + BLUR_DOWNSCALE - 1) / BLUR_DOWNSCALE;
    if blur.as_ref().is_none_or(|target| target.size != blur_size) {
        let texture = render_device.create_texture(&TextureDescriptor {
            label: Some("glass_blur_texture"),
            size: Extent3d {
                width: blur_size.x.max(1),
                height: blur_size.y.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        *blur = Some(BlurTarget {
            size: blur_size,
            view: texture.create_view(&default()),
        });
        *composite_bind_group = None;
    }

    let params = GlassParams {
        rects: panels.rects,
        radii: panels.radii,
        opacities: panels.opacities,
        resolution: viewport.as_vec2(),
        count: panels.count,
    };
    let mut bytes = Vec::new();
    {
        let mut buffer = UniformBuffer::new(&mut bytes);
        if buffer.write(&params).is_err() {
            return;
        }
    }
    if uniform.is_none() {
        *uniform = Some(render_device.create_buffer(&BufferDescriptor {
            label: Some("glass_params"),
            size: GlassParams::min_size().get(),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        }));
    }
    let Some(uniform) = uniform.as_ref() else {
        return;
    };
    render_queue.write_buffer(uniform, 0, &bytes);

    let post_process = target.post_process_write();
    let source = post_process.source;
    let destination = post_process.destination;
    let Some(blur_target) = blur.as_ref() else {
        return;
    };

    // Downsample the tonemapped scene into the blurred backdrop texture.
    let downsample_stale = downsample_bind_group
        .as_ref()
        .is_none_or(|(texture, _)| *texture != source.id());
    if downsample_stale {
        let layout =
            pipeline_cache.get_bind_group_layout(&glass_pipeline.downsample_layout);
        let created = render_device.create_bind_group(
            Some("glass_downsample_bind_group"),
            &layout,
            &BindGroupEntries::sequential((source, &glass_pipeline.sampler)),
        );
        *downsample_bind_group = Some((source.id(), created));
    }
    let Some((_, downsample_bind_group)) = downsample_bind_group.as_ref() else {
        return;
    };

    let composite_stale =
        composite_bind_group
            .as_ref()
            .is_none_or(|(buffer, scene, blur, _)| {
                *buffer != uniform.id()
                    || *scene != source.id()
                    || *blur != blur_target.view.id()
            });
    if composite_stale {
        let layout =
            pipeline_cache.get_bind_group_layout(&glass_pipeline.composite_layout);
        let created = render_device.create_bind_group(
            Some("glass_composite_bind_group"),
            &layout,
            &BindGroupEntries::sequential((
                uniform.as_entire_binding(),
                source,
                &blur_target.view,
                &glass_pipeline.sampler,
            )),
        );
        *composite_bind_group =
            Some((uniform.id(), source.id(), blur_target.view.id(), created));
    }
    let Some((_, _, _, composite_bind_group)) = composite_bind_group.as_ref() else {
        return;
    };

    if let Some(downsample_pipeline) =
        downsample_pipeline.and_then(|id| pipeline_cache.get_render_pipeline(id))
    {
        let downsampling = RenderPassDescriptor {
            label: Some("glass_downsample"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &blur_target.view,
                depth_slice: None,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Clear(Default::default()),
                    store: StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        };
        let mut render_pass = ctx.command_encoder().begin_render_pass(&downsampling);
        render_pass.set_pipeline(downsample_pipeline);
        render_pass.set_bind_group(0, downsample_bind_group, &[]);
        render_pass.draw(0..3, 0..1);
    }

    let Some(composite_pipeline) =
        composite_pipeline.and_then(|id| pipeline_cache.get_render_pipeline(id))
    else {
        return;
    };
    let pass_descriptor = RenderPassDescriptor {
        label: Some("glass_composite"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: destination,
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(Default::default()),
                store: StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    };
    let mut render_pass = ctx.command_encoder().begin_render_pass(&pass_descriptor);
    render_pass.set_pipeline(composite_pipeline);
    render_pass.set_bind_group(0, composite_bind_group, &[]);
    render_pass.draw(0..3, 0..1);
}

fn pipeline_descriptor(
    layout: &BindGroupLayoutDescriptor,
    shader: &Handle<Shader>,
    fullscreen: &FullscreenShader,
    format: TextureFormat,
    entry_point: &'static str,
) -> RenderPipelineDescriptor {
    RenderPipelineDescriptor {
        label: Some("glass_pipeline".into()),
        layout: vec![layout.clone()],
        immediate_size: 0,
        vertex: fullscreen.to_vertex_state(),
        primitive: default(),
        depth_stencil: None,
        multisample: MultisampleState::default(),
        fragment: Some(FragmentState {
            shader: shader.clone(),
            entry_point: Some(entry_point.into()),
            targets: vec![Some(ColorTargetState {
                format,
                blend: None,
                write_mask: ColorWrites::ALL,
            })],
            ..default()
        }),
        zero_initialize_workgroup_memory: true,
    }
}

/// Adds the frosted-glass pass and the panel collector.
pub struct GlassPlugin;

impl Plugin for GlassPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "glass.wgsl");
        embedded_asset!(app, "glass_downsample.wgsl");
        app.init_resource::<GlassPanels>()
            .add_plugins(ExtractResourcePlugin::<GlassPanels>::default())
            .add_systems(
                PostUpdate,
                collect_glass_panels
                    .in_set(UiSystems::PostLayout)
                    .after(VisibilitySystems::VisibilityPropagate),
            );

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .init_resource::<GlassRenderState>()
            .add_systems(RenderStartup, init_pipeline)
            .add_systems(
                Core2d,
                render_glass
                    .after(tonemapping)
                    .in_set(Core2dSystems::PostProcess),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_uniform_block_matches_the_shader_array() {
        assert_eq!(MAX_PANELS, 16);
        assert_eq!(MAX_PANELS / 4, 4);
        assert_eq!(GlassParams::min_size().get(), 400);
    }
}
