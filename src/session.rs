use std::path::Path;

use eyre::Result;
use ort::session::builder::GraphOptimizationLevel;
use ort::session::Session;

pub fn create_session<P: AsRef<Path>>(path: P) -> Result<Session> {
    // ort 2.0.0-rc.12+ : `ort::Error<SessionBuilder>` carries the
    // `SessionBuilder` payload, which contains non-`Send`/`Sync` types
    // (`MemoryInfo`, `OperatorDomain`). `eyre::Result` requires the
    // error to be `Send + Sync`, so a bare `?` no longer compiles.
    // Lower the builder errors to a flat string before lifting into
    // `eyre::Report` — we only need the error message here.
    let session = Session::builder()
        .map_err(|e| eyre::eyre!("ort Session::builder failed: {e}"))?
        .with_optimization_level(GraphOptimizationLevel::Level3)
        .map_err(|e| eyre::eyre!("ort with_optimization_level failed: {e}"))?
        .with_intra_threads(1)
        .map_err(|e| eyre::eyre!("ort with_intra_threads failed: {e}"))?
        .with_inter_threads(1)
        .map_err(|e| eyre::eyre!("ort with_inter_threads failed: {e}"))?
        .commit_from_file(path.as_ref())?;
    Ok(session)
}
