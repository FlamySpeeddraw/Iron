use super::*;
use engine::{AssetStream, JobSystem, StreamAsset, StreamSource, StreamStatus, TextureAsset};

fn next(stream: &mut AssetStream<'_, VulkanBackend>) -> EngineResult<String> {
    let deadline = Instant::now() + std::time::Duration::from_secs(10);
    while Instant::now() < deadline && !stream.is_idle() {
        if let Some(key) = stream.update()? {
            return Ok(key);
        }
        std::thread::yield_now()
    }
    Err(BackendError("Streaming timeout or empty queue".into()))
}

pub fn check(gpu: &mut VulkanBackend) -> EngineResult<()> {
    let jobs = JobSystem::new(1).map_err(|e| BackendError(e.to_string()))?;
    let root = std::env::temp_dir().join(format!("iron-stream-{}", std::process::id()));
    std::fs::create_dir_all(&root).map_err(|e| BackendError(e.to_string()))?;
    let mesh = root.join("triangle.obj");
    let image = root.join("green.irtx");
    std::fs::write(&mesh, "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n")
        .map_err(|e| BackendError(e.to_string()))?;
    let texture = TextureAsset::from_rgba8([9, 8], [0, 255, 0, 255].repeat(72))?.compress(true)?;
    texture.save(&image)?;
    let bytes = if gpu.supports_sampled_texture(&texture) {
        texture.data().len()
    } else {
        texture.decompress()?.data().len()
    } as u64;
    let before = gpu.device().resource_statistics();
    {
        let mut stream = AssetStream::new(gpu, &jobs, bytes + 72);
        stream.request("mesh", StreamSource::Obj(mesh.clone()), 1)?;
        stream.request("green", StreamSource::Texture(image.clone()), 2)?;
        assert!(
            stream
                .request("mesh", StreamSource::Obj(mesh.clone()), 2)
                .is_err()
        );
        assert_eq!(stream.update()?, None);
        assert_eq!(stream.status("green"), Some(StreamStatus::Loading));
        jobs.wait_idle();
        stream.update()?;
        if stream.status("green") == Some(StreamStatus::Loading) {
            jobs.wait_idle();
            stream.update()?;
        }
        assert_eq!(stream.status("green"), Some(StreamStatus::Uploading));
        assert_eq!(stream.status("mesh"), Some(StreamStatus::Loading));
        assert_eq!(
            stream
                .backend()
                .device()
                .resource_statistics()
                .estimated_gpu_bytes,
            before.estimated_gpu_bytes + 2 * bytes
        );
        assert_eq!(next(&mut stream)?, "green");
        assert_eq!(next(&mut stream)?, "mesh");
        let Some(StreamAsset::Mesh { buffer, vertices }) = stream.get("mesh") else {
            panic!()
        };
        assert_eq!(vertices, 3);
        let mut data = [0; 72];
        stream.backend().read_storage_buffer(buffer, &mut data)?;
        assert_eq!(&data[24..28], &1f32.to_ne_bytes());
        let Some(StreamAsset::Texture { id, .. }) = stream.get("green") else {
            panic!()
        };
        stream.backend().bind_sampled_texture(Some(id))?;
        let pixel = stream.backend().submit_sample()?.unwrap();
        assert!(pixel[1] > 200, "{pixel:?}");
        stream.pin("mesh", true)?;
        stream.request("other", StreamSource::Obj(mesh.clone()), 1)?;
        assert!(next(&mut stream).is_err());
        assert!(stream.is_idle());
        assert_eq!(stream.resident_bytes(), bytes + 72);
        stream.pin("mesh", false)?;
        stream.request("other", StreamSource::Obj(mesh.clone()), 1)?;
        assert_eq!(next(&mut stream)?, "other");
        assert!(stream.get("mesh").is_none());
        assert!(
            stream
                .backend()
                .read_storage_buffer(buffer, &mut data)
                .is_err()
        );
        stream.request("missing", StreamSource::Obj(root.join("missing.obj")), 1)?;
        assert!(next(&mut stream).is_err());
        assert!(stream.is_idle());
        stream.request("cancel", StreamSource::Obj(mesh.clone()), 1)?;
        stream.update()?;
        jobs.wait_idle();
        stream.update()?;
        assert_eq!(stream.status("cancel"), Some(StreamStatus::Uploading));
    }
    assert_eq!(gpu.device().resource_statistics(), before);
    {
        let mut stream = AssetStream::new(gpu, &jobs, 144);
        for key in ["first", "second", "third"] {
            stream.request(key, StreamSource::Obj(mesh.clone()), 0)?;
        }
        assert_eq!(next(&mut stream)?, "first");
        assert_eq!(next(&mut stream)?, "second");
        assert!(stream.get("first").is_some());
        assert_eq!(next(&mut stream)?, "third");
        assert_eq!(stream.status("second"), None);
        assert_eq!(stream.status("first"), Some(StreamStatus::Resident));
        assert_eq!(stream.resident_bytes(), 144);
    }
    {
        let mut stream = AssetStream::new(gpu, &jobs, 71);
        stream.request("oversized", StreamSource::Obj(mesh.clone()), 0)?;
        assert!(
            next(&mut stream)
                .unwrap_err()
                .0
                .contains("exceeds residency budget")
        );
        assert_eq!(stream.resident_bytes(), 0);
    }
    assert_eq!(gpu.device().resource_statistics(), before);
    for file in [mesh, image] {
        std::fs::remove_file(file).map_err(|e| BackendError(e.to_string()))?;
    }
    std::fs::remove_dir(root).map_err(|e| BackendError(e.to_string()))?;
    Ok(())
}
