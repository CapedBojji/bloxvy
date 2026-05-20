use crate::roblox_dom::instance::RuntimeWorld;
use crate::roblox_dom::properties::PropertyValue;

use super::api;
use super::runtime::LuauRuntime;

/// Find every `Script` instance in the world and execute its `Source`
/// property using a fresh Luau VM with the standard Roblox globals set up.
pub fn run_scripts(world: &RuntimeWorld) -> anyhow::Result<()> {
    let runtime = LuauRuntime::new()?;
    let lua = runtime.lua();

    api::setup_globals(lua, world)?;

    let scripts: Vec<_> = world.find_by_class("Script");

    if scripts.is_empty() {
        tracing::warn!("No Script instances found in place");
        return Ok(());
    }

    for script in scripts {
        // Skip disabled scripts
        if let Some(PropertyValue::Bool(true)) = script.properties.get("Disabled") {
            tracing::info!("Skipping disabled Script: {}", script.name);
            continue;
        }

        let source = match script.properties.get("Source") {
            Some(PropertyValue::String(s)) => s.clone(),
            _ => {
                tracing::warn!("Script '{}' has no Source property, skipping", script.name);
                continue;
            }
        };

        tracing::info!("Running Script: {}", script.name);
        match lua.load(source.as_str()).set_name(&script.name).exec() {
            Ok(()) => tracing::info!("Script '{}' finished", script.name),
            Err(e) => tracing::error!("Script '{}' error: {e}", script.name),
        }
    }

    Ok(())
}
