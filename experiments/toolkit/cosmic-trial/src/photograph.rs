//! The picture as a GPU texture of its own.
//!
//! libcosmic's image widget leaves a picture larger than 2 MB out of the frames drawn while a worker thread uploads it,
//! so a preview that changes with every movement of a slider keeps vanishing. This widget uploads before drawing.

use crate::Message;
use cosmic::iced::wgpu;
use cosmic::iced::widget::shader::{self, Viewport};
use cosmic::iced::{Rectangle, mouse};
use std::sync::Arc;

/// Copies texture pixels to screen pixels one to one, from the given corner.
const SHADER: &str = "
struct Place { corner: vec2<i32>, size: vec2<i32> }
@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var<uniform> place: Place;

@vertex fn corners(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

@fragment fn copy(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let pixel = clamp(vec2<i32>(floor(at.xy)) - place.corner, vec2(0), place.size - 1);
    return textureLoad(picture, pixel, 0);
}
";

/// One rendering of the picture, shared with the GPU side without copies.
#[derive(Clone, Debug)]
pub struct Photograph {
    pub width: u32,
    pub height: u32,
    pub rgba: Arc<Vec<u8>>,
    /// Changes with the content, so that an unchanged picture is not uploaded again.
    pub serial: u64,
}

impl shader::Program<Message> for Photograph {
    type State = ();
    type Primitive = Photograph;

    fn draw(&self, _: &(), _: mouse::Cursor, _: Rectangle) -> Photograph {
        self.clone()
    }
}

/// The GPU objects that outlive a frame.
pub struct Pipeline {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    place: wgpu::Buffer,
    texture_format: wgpu::TextureFormat,
    shown: Option<Shown>,
}

struct Shown {
    serial: u64,
    texture: wgpu::Texture,
    group: wgpu::BindGroup,
}

impl shader::Pipeline for Pipeline {
    fn new(device: &wgpu::Device, _: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("photograph"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("photograph"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("photograph"),
            bind_group_layouts: &[&layout],
            ..Default::default()
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("photograph"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("corners"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("copy"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let place = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("photograph"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        // An sRGB target encodes what the shader returns, so the texture must then decode: the two cancel out.
        let texture_format = if format.is_srgb() {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        };
        Pipeline {
            pipeline,
            layout,
            place,
            texture_format,
            shown: None,
        }
    }
}

impl shader::Primitive for Photograph {
    type Pipeline = Pipeline;

    fn prepare(
        &self,
        gpu: &mut Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bounds: &Rectangle,
        viewport: &Viewport,
    ) {
        let scale = viewport.scale_factor() as f32;
        let place = [
            (bounds.x * scale).round() as i32,
            (bounds.y * scale).round() as i32,
            self.width as i32,
            self.height as i32,
        ];
        let bytes: Vec<u8> = place.iter().flat_map(|v| v.to_ne_bytes()).collect();
        queue.write_buffer(&gpu.place, 0, &bytes);

        let size = wgpu::Extent3d {
            width: self.width,
            height: self.height,
            depth_or_array_layers: 1,
        };
        if gpu
            .shown
            .as_ref()
            .is_none_or(|shown| shown.texture.size() != size)
        {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("photograph"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: gpu.texture_format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("photograph"),
                layout: &gpu.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(
                            &texture.create_view(&Default::default()),
                        ),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: gpu.place.as_entire_binding(),
                    },
                ],
            });
            gpu.shown = Some(Shown {
                serial: self.serial.wrapping_sub(1),
                texture,
                group,
            });
        }
        if let Some(shown) = gpu
            .shown
            .as_mut()
            .filter(|shown| shown.serial != self.serial)
        {
            let rows = wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(self.width * 4),
                rows_per_image: None,
            };
            queue.write_texture(shown.texture.as_image_copy(), &self.rgba, rows, size);
            shown.serial = self.serial;
        }
    }

    fn draw(&self, gpu: &Pipeline, pass: &mut wgpu::RenderPass<'_>) -> bool {
        if let Some(shown) = &gpu.shown {
            pass.set_pipeline(&gpu.pipeline);
            pass.set_bind_group(0, &shown.group, &[]);
            pass.draw(0..3, 0..1);
        }
        true
    }
}
