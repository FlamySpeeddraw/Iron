#[path = "performance/report.rs"]
mod report;
#[path = "performance/scene.rs"]
mod scene;

use engine::{GraphicsQuality, backend::VulkanBackend};
use report::Report;
use std::{
    env, fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const WARMUP: usize = 40;
const SAMPLES: usize = 180;
const SIZE: [u32; 2] = [640, 360];

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let baseline: Option<Report> = match args.as_slice() {
        [cmd] if cmd == "record" => None,
        [cmd, path] if cmd == "check" => Some(serde_json::from_slice(&fs::read(path)?)?),
        _ => return Err("Expected record or check <reference.json>".into()),
    };
    let mut gpu = VulkanBackend::new(SIZE[0], SIZE[1], "Iron | Performance", false)?;
    let report = Report {
        workload: 1,
        platform: format!(
            "{}-{}-Vulkan-{:?}",
            env::consts::OS,
            env::consts::ARCH,
            gpu.window_system()
        ),
        device: gpu.device_name().to_owned(),
        validation: gpu.validation_enabled(),
        debug: cfg!(debug_assertions),
        size: SIZE,
        warmup: WARMUP,
        samples: SAMPLES,
        scenes: [
            scene::measure(&mut gpu, GraphicsQuality::Low, 64)?,
            scene::measure(&mut gpu, GraphicsQuality::Medium, 24)?,
        ],
    };
    report.validate()?;
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/iron-performance");
    fs::create_dir_all(&dir)?;
    let path = dir.join(format!(
        "{}.json",
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    serde_json::to_writer_pretty(fs::File::create_new(&path)?, &report)?;
    println!("{}", path.display());
    for scene in &report.scenes {
        println!("{scene:?}");
    }
    if let Some(reference) = baseline {
        report.check(&reference)?;
        println!("Performance check passed");
    }
    Ok(())
}
