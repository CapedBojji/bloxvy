use bevy::ecs::message::MessageWriter;
use bevy::prelude::*;

use crate::headless::plugin::HeadlessConfig;
use crate::luau::script_runner;
use crate::roblox_dom::instance::RuntimeWorld;

pub struct RuntimePlugin;

impl Plugin for RuntimePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, run_startup_scripts);
    }
}

pub(crate) fn run_startup_scripts(
    config: Res<HeadlessConfig>,
    world: Res<RuntimeWorld>,
    mut exit: MessageWriter<AppExit>,
) {
    if config.exit_after_startup {
        // HeadlessPlugin already requested early exit; skip scripts.
        exit.write(AppExit::Success);
        return;
    }

    match script_runner::run_scripts(&world) {
        Ok(()) => tracing::info!("All scripts completed successfully"),
        Err(e) => tracing::error!("Script runner error: {e}"),
    }
    exit.write(AppExit::Success);
}
