use engine::{EngineError, EngineResult, OfflineProcessor};
use std::{env, path::PathBuf, process::ExitCode};

const USAGE: &str = "iron-assets <output-directory> <source>...
Sources: PNG, JPEG, OBJ, glTF, GLB, *.material.json, WGSL";

fn run() -> EngineResult<()> {
    let mut args = env::args_os().skip(1);
    let directory = args.next().ok_or_else(|| EngineError(USAGE.into()))?;
    if directory == "--help" || directory == "-h" {
        println!("{USAGE}");
        return Ok(());
    }
    if args.len() == 0 {
        return Err(EngineError(USAGE.into()));
    }
    let processor = OfflineProcessor::new(directory)?;
    for path in args.map(PathBuf::from) {
        let result = processor
            .process(&path)
            .map_err(|e| EngineError(format!("{}: {e}", path.display())))?;
        let status = if result.cached { "cached" } else { "built" };
        println!(
            "{status} {} ({} bytes)",
            result.output.display(),
            result.bytes
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
