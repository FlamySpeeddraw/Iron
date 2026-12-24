mod source;
use crate::{
    EngineError, EngineResult, JobHandle, JobSystem, SampledFormat, ShaderStorageBufferId,
    TextureId,
    backend::{RendererBackend, UploadBackend, UploadData, UploadedResource},
};
use source::Payload;
pub use source::StreamSource;
use std::collections::{HashMap, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamAsset {
    Texture {
        id: TextureId,
        size: [u32; 2],
        levels: u32,
        format: SampledFormat,
    },
    Mesh {
        buffer: ShaderStorageBufferId,
        vertices: usize,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamStatus {
    Queued,
    Loading,
    Uploading,
    Resident,
}

struct Request {
    key: String,
    source: StreamSource,
    priority: i32,
}
struct Resident {
    asset: StreamAsset,
    bytes: u64,
    pinned: bool,
    used: u64,
}
struct Transfer {
    key: String,
    bytes: u64,
    texture: Option<([u32; 2], u32, SampledFormat)>,
}
struct Load {
    key: String,
    job: JobHandle<EngineResult<Payload>>,
}

pub struct AssetStream<'a, B: UploadBackend> {
    backend: &'a mut B,
    jobs: &'a JobSystem,
    budget: u64,
    bytes: u64,
    clock: u64,
    queue: VecDeque<Request>,
    load: Option<Load>,
    transfer: Option<Transfer>,
    cache: HashMap<String, Resident>,
}

fn error(e: impl std::fmt::Display) -> EngineError {
    EngineError(format!("Asset stream: {e}"))
}

impl<'a, B: UploadBackend> AssetStream<'a, B> {
    pub fn new(backend: &'a mut B, jobs: &'a JobSystem, budget: u64) -> Self {
        Self {
            backend,
            jobs,
            budget,
            bytes: 0,
            clock: 0,
            queue: VecDeque::new(),
            load: None,
            transfer: None,
            cache: HashMap::new(),
        }
    }
    pub fn backend(&mut self) -> &mut impl RendererBackend
    where
        B: RendererBackend,
    {
        self.backend
    }
    pub fn resident_bytes(&self) -> u64 {
        self.bytes
    }
    pub fn is_idle(&self) -> bool {
        self.queue.is_empty() && self.load.is_none() && self.transfer.is_none()
    }
    pub fn status(&self, key: &str) -> Option<StreamStatus> {
        if self.cache.contains_key(key) {
            Some(StreamStatus::Resident)
        } else if self.transfer.as_ref().is_some_and(|t| t.key == key) {
            Some(StreamStatus::Uploading)
        } else if self.load.as_ref().is_some_and(|l| l.key == key) {
            Some(StreamStatus::Loading)
        } else {
            self.queue
                .iter()
                .any(|r| r.key == key)
                .then_some(StreamStatus::Queued)
        }
    }
    pub fn request(
        &mut self,
        key: impl Into<String>,
        source: StreamSource,
        priority: i32,
    ) -> EngineResult<()> {
        let key = key.into();
        if key.trim().is_empty() || self.status(&key).is_some() {
            return Err(error(format!("Invalid or duplicate key {key}")));
        }
        let position = self.queue.partition_point(|r| r.priority >= priority);
        self.queue.insert(
            position,
            Request {
                key,
                source,
                priority,
            },
        );
        Ok(())
    }
    pub fn get(&mut self, key: &str) -> Option<StreamAsset> {
        let entry = self.cache.get_mut(key)?;
        self.clock += 1;
        entry.used = self.clock;
        Some(entry.asset)
    }
    pub fn pin(&mut self, key: &str, pinned: bool) -> EngineResult<()> {
        self.cache
            .get_mut(key)
            .ok_or_else(|| error("Asset not resident"))?
            .pinned = pinned;
        Ok(())
    }
    pub fn evict(&mut self, key: &str) -> EngineResult<()> {
        let entry = self
            .cache
            .get(key)
            .ok_or_else(|| error("Asset not resident"))?;
        if entry.pinned {
            return Err(error("Asset pinned"));
        }
        match entry.asset {
            StreamAsset::Mesh { buffer, .. } => self.backend.destroy_storage_buffer(buffer)?,
            StreamAsset::Texture { id, .. } => self.backend.destroy_texture(id)?,
        }
        self.bytes -= entry.bytes;
        self.cache.remove(key);
        Ok(())
    }
    fn reserve(&mut self, bytes: u64) -> EngineResult<()> {
        let limit = self
            .budget
            .checked_sub(bytes)
            .ok_or_else(|| error("Asset exceeds residency budget"))?;
        if self.bytes <= limit {
            return Ok(());
        }
        let mut candidates=self.cache.iter().filter(|(_,r)|!r.pinned && !matches!(r.asset,StreamAsset::Texture{id,..} if self.backend.texture_bound(id))).map(|(key,r)|(r.used,key.clone(),r.bytes)).collect::<Vec<_>>();
        if candidates.iter().map(|(_, _, bytes)| bytes).sum::<u64>() < self.bytes - limit {
            return Err(error("Cannot evict enough resident assets"));
        }
        candidates.sort_unstable();
        for (_, key, _) in candidates {
            self.evict(&key)?;
            if self.bytes <= limit {
                break;
            }
        }
        Ok(())
    }
    fn start(&mut self, key: String, payload: Payload) -> EngineResult<()> {
        let payload = match payload {
            Payload::Texture(image) if !self.backend.supports_sampled_texture(&image) => {
                if image.format() == SampledFormat::Rgba8 {
                    return Err(error(format!("{key}: unsupported RGBA8 texture")));
                }
                let job = self
                    .jobs
                    .submit(move || image.decompress().map(Payload::Texture))
                    .map_err(error)?;
                self.load = Some(Load { key, job });
                return Ok(());
            }
            payload => payload,
        };
        let (data, bytes, texture) = match &payload {
            Payload::Mesh(bytes) => (UploadData::Storage(bytes), bytes.len() as u64, None),
            Payload::Texture(image) => (
                UploadData::Texture(image),
                image.data().len() as u64,
                Some((image.size(), image.levels(), image.format())),
            ),
        };
        self.reserve(bytes)
            .and_then(|()| self.backend.begin_upload(data))
            .map_err(|e| error(format!("{key}: {e}")))?;
        self.transfer = Some(Transfer {
            key,
            bytes,
            texture,
        });
        Ok(())
    }
    pub fn update(&mut self) -> EngineResult<Option<String>> {
        if self.transfer.is_some()
            && let Some(resource) = self.backend.poll_upload()?
        {
            let Transfer {
                key,
                bytes,
                texture,
            } = self.transfer.take().unwrap();
            let asset = match (resource, texture) {
                (UploadedResource::Texture(id), Some((size, levels, format))) => {
                    StreamAsset::Texture {
                        id,
                        size,
                        levels,
                        format,
                    }
                }
                (UploadedResource::Storage(buffer), None) => StreamAsset::Mesh {
                    buffer,
                    vertices: bytes as usize / 24,
                },
                _ => return Err(error("Unexpected upload type")),
            };
            self.clock += 1;
            self.cache.insert(
                key.clone(),
                Resident {
                    asset,
                    bytes,
                    pinned: false,
                    used: self.clock,
                },
            );
            self.bytes += bytes;
            return Ok(Some(key));
        }
        if self.transfer.is_none()
            && let Some(load) = &self.load
        {
            let result = load.job.try_take();
            if !matches!(result, Ok(None)) {
                let key = self.load.take().unwrap().key;
                let payload = result
                    .map_err(error)?
                    .unwrap()
                    .map_err(|e| error(format!("{key}: {e}")))?;
                self.start(key, payload)?;
            }
        }
        if self.load.is_none()
            && let Some(Request { key, source, .. }) = self.queue.pop_front()
        {
            let job = self.jobs.submit(move || source.read()).map_err(error)?;
            self.load = Some(Load { key, job });
        }
        Ok(None)
    }
}
impl<B: UploadBackend> Drop for AssetStream<'_, B> {
    fn drop(&mut self) {
        if self.transfer.is_some() {
            let _ = self.backend.cancel_upload();
        }
        for (_, entry) in self.cache.drain() {
            let _ = match entry.asset {
                StreamAsset::Mesh { buffer, .. } => self.backend.destroy_storage_buffer(buffer),
                StreamAsset::Texture { id, .. } => self.backend.release_stream_texture(id),
            };
        }
    }
}
