//! Renderer wgpu de la display list con caché de capas: la capa estática
//! se tesela y sube una vez; al girar un knob solo se re-tesela su capa.
//! Sin cambios no hay nada que presentar: la carcasa decide no llamar.

use crate::tessellate::{tessellate, Batch, Mesh};
use crate::vertex::Vertex;
use sinter_kit_ui::display::{DisplayList, Rect, Shape};
use sinter_kit_ui::fingerprint::fingerprint;
use std::collections::HashMap;

/// Estadísticas de un frame, para medir sin inventar fps.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct FrameStats {
    pub layers_total: usize,
    pub layers_retessellated: usize,
    pub vertices: usize,
    pub triangles: usize,
    pub draw_calls: usize,
}

struct CachedLayer {
    hash: u64,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    batches: Vec<Batch>,
    vertices: usize,
    triangles: usize,
}

/// Renderer nativo. La carcasa da device/queue/superficie; esto pinta.
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    format: wgpu::TextureFormat,
    msaa_samples: u32,
    msaa_view: Option<(u32, u32, wgpu::TextureView)>,
    cache: HashMap<String, CachedLayer>,
}

impl Renderer {
    /// `msaa_samples`: 4 para AA en bordes vectoriales, 1 sin MSAA.
    #[must_use]
    pub fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        format: wgpu::TextureFormat,
        msaa_samples: u32,
    ) -> Self {
        let (pipeline, uniform_buffer, bind_group) =
            crate::pipeline::create_pipeline(&device, format, msaa_samples);
        Self {
            device,
            queue,
            pipeline,
            uniform_buffer,
            bind_group,
            format,
            msaa_samples,
            msaa_view: None,
            cache: HashMap::new(),
        }
    }

    /// Device prestado para que la carcasa cree encoders.
    #[must_use]
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }
    /// Queue prestada para que la carcasa envíe y presente.
    #[must_use]
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }
    fn upload(&self, mesh: &Mesh) -> CachedLayer {
        let vertex_bytes = Vertex::bytes(&mesh.vertices);
        let vertex_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sinter-kit-vertices"),
            size: vertex_bytes.len().max(4) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.queue.write_buffer(&vertex_buffer, 0, &vertex_bytes);
        let index_bytes: Vec<u8> = mesh.indices.iter().flat_map(|i| i.to_ne_bytes()).collect();
        let index_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sinter-kit-indices"),
            size: index_bytes.len().max(4) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.queue.write_buffer(&index_buffer, 0, &index_bytes);
        CachedLayer {
            hash: 0,
            vertex_buffer,
            index_buffer,
            batches: mesh.batches.clone(),
            vertices: mesh.vertices.len(),
            triangles: mesh.indices.len() / 3,
        }
    }

    /// Pinta la display list ajustada (contain) al viewport en píxeles.
    /// Devuelve estadísticas; la carcasa presenta la superficie.
    pub fn draw(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        viewport: (u32, u32),
        dl: &DisplayList,
        clear: wgpu::Color,
    ) -> FrameStats {
        let mut stats = FrameStats::default();
        // Capas de primer nivel; sin capas, todo es una capa anónima.
        let mut layers: Vec<(String, &[Shape])> = Vec::new();
        for shape in &dl.shapes {
            match shape {
                Shape::Layer { id, shapes, .. } => layers.push((id.clone(), shapes)),
                other => layers.push((String::new(), std::slice::from_ref(other))),
            }
        }
        for (id, shapes) in &layers {
            stats.layers_total += 1;
            let hash = fingerprint(shapes);
            let stale = self.cache.get(id).is_none_or(|c| c.hash != hash);
            if stale {
                let mesh = tessellate(shapes);
                let mut cached = self.upload(&mesh);
                cached.hash = hash;
                self.cache.insert(id.clone(), cached);
                stats.layers_retessellated += 1;
            }
            let cached = &self.cache[id];
            stats.vertices += cached.vertices;
            stats.triangles += cached.triangles;
            stats.draw_calls += cached.batches.len();
        }
        // Transformación panel→NDC con contain y centrado.
        let (vw, vh) = (viewport.0.max(1) as f32, viewport.1.max(1) as f32);
        let scale = (vw / dl.width).min(vh / dl.height);
        let (pw, ph) = (dl.width * scale, dl.height * scale);
        let (ox, oy) = ((vw - pw) / 2.0, (vh - ph) / 2.0);
        let uniform = [
            2.0 * scale / vw,
            -2.0 * scale / vh,
            -1.0 + 2.0 * ox / vw,
            1.0 - 2.0 * oy / vh,
        ];
        let uniform_bytes: Vec<u8> = uniform.iter().flat_map(|f| f.to_ne_bytes()).collect();
        self.queue
            .write_buffer(&self.uniform_buffer, 0, &uniform_bytes);
        let (attachment, resolve) = self.attachment(target, viewport);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("sinter-kit"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &attachment,
                depth_slice: None,
                resolve_target: resolve.as_ref(),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        for (id, _) in &layers {
            let cached = &self.cache[id];
            pass.set_vertex_buffer(0, cached.vertex_buffer.slice(..));
            pass.set_index_buffer(cached.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
            for batch in &cached.batches {
                set_scissor(&mut pass, batch.clip, scale, ox, oy, viewport);
                pass.draw_indexed(
                    batch.index_start..batch.index_start + batch.index_count,
                    0,
                    0..1,
                );
            }
        }
        drop(pass);
        stats
    }

    fn attachment(
        &mut self,
        target: &wgpu::TextureView,
        viewport: (u32, u32),
    ) -> (wgpu::TextureView, Option<wgpu::TextureView>) {
        if self.msaa_samples <= 1 {
            return (target.clone(), None);
        }
        let stale = self
            .msaa_view
            .as_ref()
            .is_none_or(|(w, h, _)| (*w, *h) != viewport);
        if stale {
            let texture = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("sinter-kit-msaa"),
                size: wgpu::Extent3d {
                    width: viewport.0.max(1),
                    height: viewport.1.max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: self.msaa_samples,
                dimension: wgpu::TextureDimension::D2,
                format: self.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            self.msaa_view = Some((
                viewport.0,
                viewport.1,
                texture.create_view(&wgpu::TextureViewDescriptor::default()),
            ));
        }
        let view = self.msaa_view.as_ref().expect("msaa creado").2.clone();
        (view, Some(target.clone()))
    }
}

fn set_scissor(
    pass: &mut wgpu::RenderPass<'_>,
    clip: Option<Rect>,
    scale: f32,
    ox: f32,
    oy: f32,
    viewport: (u32, u32),
) {
    // Scissor rectangular: las esquinas redondeadas del clip no se recortan
    // (la cara VU ya dibuja su fondo redondeado encima del panel).
    match clip {
        None => pass.set_scissor_rect(0, 0, viewport.0.max(1), viewport.1.max(1)),
        Some(r) => {
            let x = (ox + r.x * scale).floor().max(0.0) as u32;
            let y = (oy + r.y * scale).floor().max(0.0) as u32;
            let w = (r.w * scale).ceil() as u32;
            let h = (r.h * scale).ceil() as u32;
            let w = w.min(viewport.0.saturating_sub(x)).max(1);
            let h = h.min(viewport.1.saturating_sub(y)).max(1);
            pass.set_scissor_rect(x.min(viewport.0 - 1), y.min(viewport.1 - 1), w, h);
        }
    }
}
