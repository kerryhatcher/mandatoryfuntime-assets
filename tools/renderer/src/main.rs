//! Headless Vulkan worker. One device per export, reusable geometry across map blocks.
#![forbid(unsafe_code)]
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::HashMap,
    io::{self, BufRead, Read, Write},
};
use wgpu::{self as gpu, util::DeviceExt};

const FORMAT: gpu::TextureFormat = gpu::TextureFormat::Rgba8Unorm;
const DEPTH: gpu::TextureFormat = gpu::TextureFormat::Depth32Float;
const STRIDE: usize = 24;

struct Renderer {
    device: gpu::Device,
    queue: gpu::Queue,
    thumbnail: gpu::RenderPipeline,
    tile: gpu::RenderPipeline,
    meshes: HashMap<u64, Vec<gpu::Buffer>>,
}

impl Renderer {
    fn new(mode: &str) -> Result<Self> {
        let instance = gpu::Instance::new(&gpu::InstanceDescriptor {
            backends: gpu::Backends::VULKAN,
            ..Default::default()
        });
        ensure!(
            matches!(mode, "cpu" | "gpu" | "auto"),
            "expected cpu, gpu or auto"
        );
        let mut adapters = instance.enumerate_adapters(gpu::Backends::VULKAN);
        adapters.sort_by_key(|a| match a.get_info().device_type {
            gpu::DeviceType::DiscreteGpu => 0,
            gpu::DeviceType::IntegratedGpu => 1,
            gpu::DeviceType::VirtualGpu => 2,
            _ => 3,
        });
        for adapter in adapters {
            let info = adapter.get_info();
            let cpu = info.device_type == gpu::DeviceType::Cpu;
            if (mode == "cpu" && !cpu) || (mode == "gpu" && cpu) {
                continue;
            }
            let Ok((device, queue)) =
                pollster::block_on(adapter.request_device(&Default::default()))
            else {
                continue;
            };
            eprintln!("Vulkan renderer: {} ({:?})", info.name, info.device_type);
            let shader = device.create_shader_module(gpu::include_wgsl!("shader.wgsl"));
            let pipeline = |count| {
                device.create_render_pipeline(&gpu::RenderPipelineDescriptor {
                    label: None,
                    layout: None,
                    cache: None,
                    vertex: gpu::VertexState {
                        module: &shader,
                        entry_point: Some("vertex"),
                        compilation_options: Default::default(),
                        buffers: &[gpu::VertexBufferLayout {
                            array_stride: STRIDE as u64,
                            step_mode: gpu::VertexStepMode::Vertex,
                            attributes: &gpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
                        }],
                    },
                    fragment: Some(gpu::FragmentState {
                        module: &shader,
                        entry_point: Some("fragment"),
                        compilation_options: Default::default(),
                        targets: &[Some(FORMAT.into())],
                    }),
                    primitive: Default::default(),
                    depth_stencil: Some(gpu::DepthStencilState {
                        format: DEPTH,
                        depth_write_enabled: true,
                        depth_compare: gpu::CompareFunction::Less,
                        stencil: Default::default(),
                        bias: Default::default(),
                    }),
                    multisample: gpu::MultisampleState {
                        count,
                        ..Default::default()
                    },
                    multiview: None,
                })
            };
            return Ok(Self {
                thumbnail: pipeline(1),
                tile: pipeline(4),
                device,
                queue,
                meshes: HashMap::new(),
            });
        }
        bail!("No usable {mode} Vulkan device. Install a Vulkan driver or Mesa lavapipe.")
    }

    fn buffer(&self, bytes: &[u8], usage: gpu::BufferUsages) -> gpu::Buffer {
        self.device
            .create_buffer_init(&gpu::util::BufferInitDescriptor {
                label: None,
                contents: bytes,
                usage,
            })
    }

    fn draw(
        &self,
        size: [u32; 2],
        view: [f32; 4],
        ids: &[u64],
        tile: bool,
        out: &mut impl Write,
    ) -> Result<()> {
        let [width, height] = size;
        ensure!(
            size.iter().all(|&n| (1..=4096).contains(&n)),
            "invalid frame dimensions"
        );
        let extent = gpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let texture = |format, sample_count, usage| {
            self.device.create_texture(&gpu::TextureDescriptor {
                label: None,
                size: extent,
                mip_level_count: 1,
                sample_count,
                dimension: gpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
        };
        let attachment = gpu::TextureUsages::RENDER_ATTACHMENT;
        let color = texture(FORMAT, 1, attachment | gpu::TextureUsages::COPY_SRC);
        let resolved = color.create_view(&Default::default());
        let msaa = tile.then(|| texture(FORMAT, 4, attachment).create_view(&Default::default()));
        let depth =
            texture(DEPTH, if tile { 4 } else { 1 }, attachment).create_view(&Default::default());
        let pipeline = if tile { &self.tile } else { &self.thumbnail };
        let params = self.buffer(
            &view.map(f32::to_le_bytes).concat(),
            gpu::BufferUsages::UNIFORM,
        );
        let group = self.device.create_bind_group(&gpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[gpu::BindGroupEntry {
                binding: 0,
                resource: params.as_entire_binding(),
            }],
        });
        let stride = (width * 4).next_multiple_of(gpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let read = self.device.create_buffer(&gpu::BufferDescriptor {
            label: None,
            size: u64::from(stride) * u64::from(height),
            usage: gpu::BufferUsages::MAP_READ | gpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&gpu::RenderPassDescriptor {
                color_attachments: &[Some(gpu::RenderPassColorAttachment {
                    view: msaa.as_ref().unwrap_or(&resolved),
                    resolve_target: tile.then_some(&resolved),
                    ops: gpu::Operations {
                        load: gpu::LoadOp::Clear(gpu::Color::TRANSPARENT),
                        store: gpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(gpu::RenderPassDepthStencilAttachment {
                    view: &depth,
                    depth_ops: Some(gpu::Operations {
                        load: gpu::LoadOp::Clear(1.),
                        store: gpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &group, &[]);
            for id in ids {
                for mesh in self.meshes.get(id).context("missing scene buffer")? {
                    pass.set_vertex_buffer(0, mesh.slice(..));
                    pass.draw(0..(mesh.size() / STRIDE as u64) as u32, 0..1);
                }
            }
        }
        encoder.copy_texture_to_buffer(
            color.as_image_copy(),
            gpu::TexelCopyBufferInfo {
                buffer: &read,
                layout: gpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: None,
                },
            },
            extent,
        );
        self.queue.submit([encoder.finish()]);
        let (send, recv) = std::sync::mpsc::channel();
        read.slice(..).map_async(gpu::MapMode::Read, move |result| {
            let _ = send.send(result);
        });
        self.device.poll(gpu::PollType::Wait)?;
        recv.recv()??;
        for row in read
            .slice(..)
            .get_mapped_range()
            .chunks_exact(stride as usize)
        {
            out.write_all(&row[..width as usize * 4])?;
        }
        out.flush()?;
        Ok(())
    }
}

fn main() -> Result<()> {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "auto".into());
    let mut renderer = Renderer::new(&mode)?;
    let mut input = io::stdin().lock();
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "ready")?;
    out.flush()?;
    let mut line = String::new();
    loop {
        line.clear();
        if input.read_line(&mut line)? == 0 {
            return Ok(());
        }
        let request: serde_json::Value = serde_json::from_str(&line)?;
        match request["op"].as_str() {
            Some("upload") => {
                let id = request["id"].as_u64().context("missing id")?;
                let mut left = request["bytes"].as_u64().context("missing size")? as usize;
                ensure!(
                    left > 0 && left.is_multiple_of(STRIDE * 3),
                    "expected complete triangles"
                );
                renderer.meshes.remove(&id);
                let mut chunks = Vec::new();
                // Keep uploads below device limits even on the largest terrain scenes.
                while left > 0 {
                    let mut data = vec![0; left.min(STRIDE * 3 * 262144)];
                    input.read_exact(&mut data)?;
                    chunks.push(renderer.buffer(&data, gpu::BufferUsages::VERTEX));
                    left -= data.len();
                }
                renderer.meshes.insert(id, chunks);
            }
            Some("drop") => {
                renderer
                    .meshes
                    .remove(&request["id"].as_u64().context("missing id")?);
            }
            Some("thumbnail" | "tile") => renderer.draw(
                serde_json::from_value(request["size"].clone())?,
                serde_json::from_value(request["view"].clone())?,
                &serde_json::from_value::<Vec<u64>>(request["ids"].clone())?,
                request["op"] == "tile",
                &mut out,
            )?,
            _ => bail!("unknown render request"),
        }
    }
}
