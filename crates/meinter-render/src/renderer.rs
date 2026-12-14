use meinter_core::Document;
use wgpu::{self as gpu, util::DeviceExt};

use crate::{
    interaction::Layout,
    scene::{build_instances, Instance, OverlayState},
};

pub struct Renderer<'surface> {
    surface: gpu::Surface<'surface>,
    device: gpu::Device,
    queue: gpu::Queue,
    config: gpu::SurfaceConfiguration,
    pipeline: gpu::RenderPipeline,
    globals: gpu::Buffer,
    bindings: gpu::BindGroup,
    buffer: gpu::Buffer,
    instances: Vec<Instance>,
    viewport: Option<(u32, u32, f32)>,
    backend: &'static str,
}

#[cfg(target_arch = "wasm32")]
impl Renderer<'static> {
    pub const BROWSER_BACKENDS: gpu::Backends =
        gpu::Backends::BROWSER_WEBGPU.union(gpu::Backends::GL);

    pub async fn browser(
        canvas: web_sys::HtmlCanvasElement,
        webgl_only: bool,
    ) -> Result<Self, String> {
        let backends = if webgl_only {
            gpu::Backends::GL
        } else {
            Self::BROWSER_BACKENDS
        };
        let instance = gpu::Instance::new(&gpu::InstanceDescriptor {
            backends,
            ..Default::default()
        });
        // WebGL2 requires a compatible surface at adapter selection.
        if webgl_only {
            let surface = instance
                .create_surface(gpu::SurfaceTarget::Canvas(canvas))
                .map_err(message)?;
            return Self::from_surface(&instance, surface).await;
        }

        // Request the WebGPU adapter before claiming the canvas context. A
        // separate GL-only instance is required if navigator.gpu has no adapter.
        let adapter = instance
            .request_adapter(&gpu::RequestAdapterOptions::default())
            .await
            .ok_or("WebGPU adapter unavailable")?;
        if adapter.get_info().backend != gpu::Backend::BrowserWebGpu {
            return Err("WebGPU adapter unavailable".into());
        }
        let surface = instance
            .create_surface(gpu::SurfaceTarget::Canvas(canvas))
            .map_err(message)?;
        Self::from_adapter(surface, adapter).await
    }
}

impl<'surface> Renderer<'surface> {
    pub async fn from_surface(
        instance: &gpu::Instance,
        surface: gpu::Surface<'surface>,
    ) -> Result<Self, String> {
        let adapter = instance
            .request_adapter(&gpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .ok_or("No compatible GPU adapter")?;
        Self::from_adapter(surface, adapter).await
    }

    async fn from_adapter(
        surface: gpu::Surface<'surface>,
        adapter: gpu::Adapter,
    ) -> Result<Self, String> {
        let adapter_backend = adapter.get_info().backend;
        let backend = match adapter_backend {
            gpu::Backend::BrowserWebGpu => "webgpu",
            gpu::Backend::Gl if cfg!(target_arch = "wasm32") => "webgl2",
            _ => "native",
        };
        let limits = if adapter_backend == gpu::Backend::Gl {
            gpu::Limits::downlevel_webgl2_defaults()
        } else {
            gpu::Limits::downlevel_defaults()
        }
        .using_resolution(adapter.limits());
        let (device, queue) = adapter
            .request_device(
                &gpu::DeviceDescriptor {
                    label: Some("meInter canvas"),
                    required_limits: limits,
                    ..Default::default()
                },
                None,
            )
            .await
            .map_err(message)?;
        let mut config = surface
            .get_default_config(&adapter, 1, 1)
            .ok_or("Unsupported canvas surface")?;
        config.present_mode = gpu::PresentMode::Fifo;
        device.push_error_scope(gpu::ErrorFilter::Validation);
        let shader = device.create_shader_module(gpu::ShaderModuleDescriptor {
            label: Some("meInter SDF"),
            source: gpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let bindings_layout = device.create_bind_group_layout(&gpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[gpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: gpu::ShaderStages::VERTEX_FRAGMENT,
                ty: gpu::BindingType::Buffer {
                    ty: gpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: gpu::BufferSize::new(32),
                },
                count: None,
            }],
        });
        let layout = device.create_pipeline_layout(&gpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&bindings_layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&gpu::RenderPipelineDescriptor {
            label: Some("meInter instanced canvas"),
            layout: Some(&layout),
            vertex: gpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[gpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Instance>() as u64,
                    step_mode: gpu::VertexStepMode::Instance,
                    attributes: &gpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4],
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(gpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(gpu::ColorTargetState {
                    format: config.format,
                    blend: Some(gpu::BlendState::ALPHA_BLENDING),
                    write_mask: gpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        if let Some(error) = device.pop_error_scope().await {
            return Err(error.to_string());
        }
        let globals = device.create_buffer_init(&gpu::util::BufferInitDescriptor {
            label: Some("Canvas view"),
            contents: &[0; 32],
            usage: gpu::BufferUsages::UNIFORM | gpu::BufferUsages::COPY_DST,
        });
        let bindings = device.create_bind_group(&gpu::BindGroupDescriptor {
            label: None,
            layout: &bindings_layout,
            entries: &[gpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });
        let buffer = instance_buffer(&device, 4096);
        Ok(Self {
            surface,
            device,
            queue,
            config,
            pipeline,
            globals,
            bindings,
            buffer,
            instances: Vec::new(),
            viewport: None,
            backend,
        })
    }

    pub fn backend_name(&self) -> &'static str {
        self.backend
    }

    /// Width and height are logical CSS pixels. The surface backing uses DPR.
    pub fn resize(&mut self, width: u32, height: u32, dpr: f32) {
        if width == 0 || height == 0 {
            self.viewport = None;
            return;
        }
        let limit = self.device.limits().max_texture_dimension_2d;
        let dpr = if dpr.is_finite() && dpr > 0.0 {
            dpr
        } else {
            1.0
        };
        let dpr = dpr.min(limit as f32 / width.max(height) as f32);
        let size = [width, height].map(|axis| ((axis as f32 * dpr).round() as u32).clamp(1, limit));
        if self.viewport.is_none() || size != [self.config.width, self.config.height] {
            [self.config.width, self.config.height] = size;
            self.surface.configure(&self.device, &self.config);
        }
        self.viewport = Some((width, height, dpr));
    }

    pub fn render(
        &mut self,
        doc: &Document,
        layout: &Layout,
        overlay: &OverlayState,
    ) -> Result<(), String> {
        let Some((width, height, dpr)) = self.viewport else {
            return Ok(());
        };
        let camera = overlay.camera;
        if !camera.pan_x.is_finite()
            || !camera.pan_y.is_finite()
            || !(crate::camera::Camera::MIN_ZOOM..=crate::camera::Camera::MAX_ZOOM)
                .contains(&camera.zoom)
        {
            return Err("Invalid canvas camera".into());
        }
        let frame = match self.surface.get_current_texture() {
            Err(gpu::SurfaceError::Lost | gpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                self.surface.get_current_texture()
            }
            result => result,
        };
        let frame = match frame {
            Err(gpu::SurfaceError::Timeout) => return Ok(()),
            result => result.map_err(message)?,
        };
        self.instances.clear();
        self.instances.push(Instance::grid(
            overlay.theme,
            camera,
            width as f32,
            height as f32,
        ));
        build_instances(doc, layout, overlay, &mut self.instances);
        let data = bytemuck::cast_slice(&self.instances);
        let needed = data.len() as u64;
        let max = self.device.limits().max_buffer_size;
        if needed > max {
            return Err("Canvas scene exceeds the GPU instance buffer limit".into());
        }
        if needed > self.buffer.size() {
            self.buffer = instance_buffer(&self.device, needed.next_power_of_two().min(max));
        }
        self.queue.write_buffer(&self.buffer, 0, data);
        let view = [
            width as f32,
            height as f32,
            camera.pan_x,
            camera.pan_y,
            camera.zoom,
            (camera.zoom * dpr).recip(),
            if self.config.format.is_srgb() {
                1.0
            } else {
                0.0
            },
            0.0,
        ];
        self.queue
            .write_buffer(&self.globals, 0, bytemuck::cast_slice(&view));
        let target = frame.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&gpu::RenderPassDescriptor {
                label: Some("Canvas"),
                color_attachments: &[Some(gpu::RenderPassColorAttachment {
                    view: &target,
                    resolve_target: None,
                    ops: gpu::Operations {
                        load: gpu::LoadOp::Clear(gpu::Color::BLACK),
                        store: gpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.set_vertex_buffer(0, self.buffer.slice(..needed));
            pass.draw(0..6, 0..self.instances.len() as u32);
        }
        self.queue.submit([encoder.finish()]);
        frame.present();
        Ok(())
    }
}

fn instance_buffer(device: &gpu::Device, size: u64) -> gpu::Buffer {
    device.create_buffer(&gpu::BufferDescriptor {
        label: Some("Canvas instances"),
        size,
        usage: gpu::BufferUsages::VERTEX | gpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn message(error: impl std::fmt::Display) -> String {
    error.to_string()
}
