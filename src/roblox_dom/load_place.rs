use std::path::Path;

use anyhow::Context;

use super::convert::convert_dom;
use super::instance::RuntimeWorld;

/// Load a binary `.rbxl` or `.rbxm` file and convert it into a `RuntimeWorld`.
pub fn load_runtime_world(path: &Path) -> anyhow::Result<RuntimeWorld> {
    let file = std::fs::File::open(path)
        .with_context(|| format!("Failed to open place file: {}", path.display()))?;

    let dom = rbx_binary::from_reader(file)
        .with_context(|| format!("Failed to parse place file: {}", path.display()))?;

    let world = convert_dom(dom)
        .with_context(|| "Failed to convert rbx DOM to RuntimeWorld")?;

    tracing::info!(
        "Loaded place: {} instances",
        world.instances.len()
    );

    Ok(world)
}
