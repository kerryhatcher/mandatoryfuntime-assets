//! Headless Vulkan renderer. One device per export, reusable geometry across map blocks.
#![forbid(unsafe_code)]
use anyhow::{Context, Result, bail, ensure};
use pyo3::{prelude::*, types::PyBytes};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, OnceLock};
use wgpu::{self as gpu, util::DeviceExt};

mod images;
const FORMAT: gpu::TextureFormat = gpu::TextureFormat::Rgba8Unorm;
const DEPTH: gpu::TextureFormat = gpu::TextureFormat::Depth32Float;
const STRIDE: usize = 24;

#[pyclass]
struct Renderer {
    frame: Option<Frame>,
    timing: Option<(gpu::QuerySet, gpu::Buffer)>,
    #[pyo3(get)]
    last_gpu_ms: Option<f64>,
    pending: VecDeque<Pending>,
    device: gpu::Device,
    queue: gpu::Queue,
    thumbnail: gpu::RenderPipeline,
    tile: gpu::RenderPipeline,
    meshes: HashMap<u64, Vec<gpu::Buffer>>,
}

#[pymethods]
impl Renderer {
    #[new]
    fn new(mode: &str) -> Result<Self> {
        let instance = gpu::Instance::new(gpu::InstanceDescriptor {
            backends: gpu::Backends::VULKAN,
            ..gpu::InstanceDescriptor::new_without_display_handle()
        });
        ensure!(
            matches!(mode, "cpu" | "gpu" | "auto"),
            "expected cpu, gpu or auto"
        );
        let mut adapters = pollster::block_on(instance.enumerate_adapters(gpu::Backends::VULKAN));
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
            if ![FORMAT, DEPTH].iter().all(|&format| {
                adapter
                    .get_texture_format_features(format)
                    .flags
                    .sample_count_supported(4)
            }) {
                continue;
            }
            let timestamps = std::env::var("MFT_RENDER_PROFILE").as_deref() == Ok("1")
                && adapter.features().contains(gpu::Features::TIMESTAMP_QUERY);
            let descriptor = gpu::DeviceDescriptor {
                required_features: if timestamps {
                    gpu::Features::TIMESTAMP_QUERY
                } else {
                    gpu::Features::empty()
                },
                ..Default::default()
            };
            let Ok((device, queue)) = pollster::block_on(adapter.request_device(&descriptor))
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
                        buffers: &[Some(gpu::VertexBufferLayout {
                            array_stride: STRIDE as u64,
                            step_mode: gpu::VertexStepMode::Vertex,
                            attributes: &gpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
                        })],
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
                        depth_write_enabled: Some(true),
                        depth_compare: Some(gpu::CompareFunction::Less),
                        stencil: Default::default(),
                        bias: Default::default(),
                    }),
                    multisample: gpu::MultisampleState {
                        count,
                        ..Default::default()
                    },
                    multiview_mask: None,
                })
            };
            let timing = timestamps.then(|| {
                let queries = device.create_query_set(&gpu::QuerySetDescriptor {
                    label: None,
                    ty: gpu::QueryType::Timestamp,
                    count: 2,
                });
                let resolve = device.create_buffer(&gpu::BufferDescriptor {
                    label: None,
                    size: 16,
                    mapped_at_creation: false,
                    usage: gpu::BufferUsages::QUERY_RESOLVE | gpu::BufferUsages::COPY_SRC,
                });
                (queries, resolve)
            });
            return Ok(Self {
                timing,
                last_gpu_ms: None,
                thumbnail: pipeline(1),
                tile: pipeline(4),
                device,
                queue,
                meshes: HashMap::new(),
                frame: None,
                pending: VecDeque::new(),
            });
        }
        bail!("No usable {mode} Vulkan device. Install a Vulkan driver or Mesa lavapipe.")
    }

    fn upload(&mut self, id: u64, vertices: &[u8]) -> Result<()> {
        ensure!(
            !vertices.is_empty() && vertices.len().is_multiple_of(STRIDE * 3),
            "expected complete triangles"
        );
        self.meshes.remove(&id);
        // Keep uploads below device limits even on the largest terrain scenes.
        let chunks = vertices
            .chunks(STRIDE * 3 * 262144)
            .map(|data| Self::buffer(&self.device, data, gpu::BufferUsages::VERTEX))
            .collect();
        self.meshes.insert(id, chunks);
        Ok(())
    }

    fn release(&mut self, id: u64) {
        self.meshes.remove(&id);
    }

    fn draw<'py>(
        &mut self,
        py: Python<'py>,
        size: [u32; 2],
        ids: Vec<u64>,
        tile_view: Option<[f32; 4]>,
    ) -> Result<Bound<'py, PyBytes>> {
        ensure!(
            self.pending.is_empty(),
            "receive pending frames before draw"
        );
        self.submit(size, ids, tile_view)?;
        self.receive(py)
    }

    fn submit(&mut self, size: [u32; 2], ids: Vec<u64>, tile_view: Option<[f32; 4]>) -> Result<()> {
        ensure!(self.pending.len() < 2, "readback queue full");
        let tile = tile_view.is_some();
        let pipeline = if tile { &self.tile } else { &self.thumbnail };
        let view = tile_view.unwrap_or([0., 0., 1., 1.]);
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
        let frame = self
            .frame
            .get_or_insert_with(|| Frame::new(&self.device, extent, tile, pipeline));
        if frame.extent != extent || frame.tile != tile {
            *frame = Frame::new(&self.device, extent, tile, pipeline);
        }
        // Queue writes, draws and copies execute in order. Only the mapped
        // staging buffers need separate storage across in-flight submissions.
        let Frame {
            resolved,
            msaa,
            depth,
            params,
            group,
            ..
        } = &*frame;
        let stride = frame.stride;
        self.queue
            .write_buffer(params, 0, &view.map(f32::to_le_bytes).concat());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&gpu::RenderPassDescriptor {
                timestamp_writes: self.timing.as_ref().map(|(queries, _)| {
                    gpu::RenderPassTimestampWrites {
                        query_set: queries,
                        beginning_of_pass_write_index: Some(0),
                        end_of_pass_write_index: Some(1),
                    }
                }),
                color_attachments: &[Some(gpu::RenderPassColorAttachment {
                    view: msaa.as_ref().unwrap_or(resolved),
                    resolve_target: tile.then_some(resolved),
                    depth_slice: None,
                    ops: gpu::Operations {
                        load: gpu::LoadOp::Clear(gpu::Color::TRANSPARENT),
                        store: if tile {
                            gpu::StoreOp::Discard
                        } else {
                            gpu::StoreOp::Store
                        },
                    },
                })],
                depth_stencil_attachment: Some(gpu::RenderPassDepthStencilAttachment {
                    view: depth,
                    depth_ops: Some(gpu::Operations {
                        load: gpu::LoadOp::Clear(1.),
                        store: gpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &[]);
            for id in &ids {
                for mesh in self.meshes.get(id).context("missing scene buffer")? {
                    pass.set_vertex_buffer(0, mesh.slice(..));
                    pass.draw(0..(mesh.size() / STRIDE as u64) as u32, 0..1);
                }
            }
        }
        let image_len = u64::from(stride) * u64::from(height);
        let read = frame.available.pop().unwrap_or_else(|| {
            self.device.create_buffer(&gpu::BufferDescriptor {
                label: None,
                size: image_len + if self.timing.is_some() { 16 } else { 0 },
                usage: gpu::BufferUsages::MAP_READ | gpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });

        encoder.copy_texture_to_buffer(
            frame.color.as_image_copy(),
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
        if let Some((queries, resolve)) = &self.timing {
            encoder.resolve_query_set(queries, 0..2, resolve, 0);
            encoder.copy_buffer_to_buffer(resolve, 0, &read, image_len, 16);
        }
        let submission = self
            .queue
            .submit([encoder.finish()])
            .context("submission failed")?;
        let status = Arc::new(OnceLock::new());
        let callback = status.clone();
        read.slice(..).map_async(gpu::MapMode::Read, move |result| {
            let _ = callback.set(result);
        });
        self.pending.push_back(Pending {
            read,
            status,
            submission,
            stride,
            extent,
        });
        Ok(())
    }

    fn receive<'py>(&mut self, py: Python<'py>) -> Result<Bound<'py, PyBytes>> {
        let Pending {
            read,
            status,
            submission,
            stride,
            extent,
        } = self.pending.pop_front().context("no pending frame")?;
        let gpu::Extent3d { width, height, .. } = extent;
        py.detach(|| {
            self.device.poll(gpu::PollType::Wait {
                submission_index: Some(submission),
                timeout: None,
            })
        })?;
        status.get().context("incomplete readback")?.clone()?;
        let mapped = read.slice(..).get_mapped_range()?;
        let (pixels, times) = mapped.split_at(stride as usize * height as usize);
        if self.timing.is_some() {
            let begin = u64::from_le_bytes(times[..8].try_into()?);
            let end = u64::from_le_bytes(times[8..].try_into()?);
            self.last_gpu_ms = end
                .checked_sub(begin)
                .map(|ticks| ticks as f64 * f64::from(self.queue.get_timestamp_period()) / 1e6);
        }
        let row_len = width as usize * 4;
        let result = if row_len == stride as usize {
            PyBytes::new(py, pixels)
        } else {
            PyBytes::new_with(py, row_len * height as usize, |dest| {
                for (row, output) in pixels
                    .chunks_exact(stride as usize)
                    .zip(dest.chunks_exact_mut(row_len))
                {
                    output.copy_from_slice(&row[..row_len]);
                }
                Ok(())
            })?
        };
        drop(mapped);
        read.unmap();
        if let Some(frame) = &mut self.frame
            && frame.extent == extent
        {
            frame.available.push(read);
        }
        Ok(result)
    }
}

struct Pending {
    read: gpu::Buffer,
    status: Arc<OnceLock<Result<(), gpu::BufferAsyncError>>>,
    submission: gpu::SubmissionIndex,
    stride: u32,
    extent: gpu::Extent3d,
}

struct Frame {
    extent: gpu::Extent3d,
    tile: bool,
    color: gpu::Texture,
    resolved: gpu::TextureView,
    msaa: Option<gpu::TextureView>,
    depth: gpu::TextureView,
    available: Vec<gpu::Buffer>,
    params: gpu::Buffer,
    group: gpu::BindGroup,
    stride: u32,
}
impl Frame {
    fn new(
        device: &gpu::Device,
        extent: gpu::Extent3d,
        tile: bool,
        pipeline: &gpu::RenderPipeline,
    ) -> Self {
        let gpu::Extent3d { width, .. } = extent;
        let texture = |format, sample_count, usage| {
            device.create_texture(&gpu::TextureDescriptor {
                label: None,
                size: extent,
                mip_level_count: 1,
                sample_count,
                dimension: gpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        let attachment = gpu::TextureUsages::RENDER_ATTACHMENT;
        let color = texture(FORMAT, 1, attachment | gpu::TextureUsages::COPY_SRC);
        let resolved = color.create_view(&Default::default());
        let msaa = tile.then(|| texture(FORMAT, 4, attachment).create_view(&Default::default()));
        let depth =
            texture(DEPTH, if tile { 4 } else { 1 }, attachment).create_view(&Default::default());
        let stride = (width * 4).next_multiple_of(gpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let params = Renderer::buffer(
            device,
            &[0; 16],
            gpu::BufferUsages::UNIFORM | gpu::BufferUsages::COPY_DST,
        );
        let group = device.create_bind_group(&gpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[gpu::BindGroupEntry {
                binding: 0,
                resource: params.as_entire_binding(),
            }],
        });
        Self {
            extent,
            tile,
            color,
            resolved,
            msaa,
            depth,
            available: Vec::new(),
            params,
            group,
            stride,
        }
    }
}

#[pymodule]
fn mft_renderer(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(images::resize, m)?)?;
    m.add_function(wrap_pyfunction!(images::fast_png, m)?)?;
    m.add_class::<Renderer>()
}
impl Renderer {
    fn buffer(device: &gpu::Device, bytes: &[u8], usage: gpu::BufferUsages) -> gpu::Buffer {
        device.create_buffer_init(&gpu::util::BufferInitDescriptor {
            label: None,
            contents: bytes,
            usage,
        })
    }
}
