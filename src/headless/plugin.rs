use bevy::prelude::*;

/// Configuration passed to `HeadlessPlugin`.
#[derive(Resource)]
pub struct HeadlessConfig {
    /// When true, the app exits immediately after the `Startup` schedule runs,
    /// before scripts execute.  Useful for smoke-testing that the place file
    /// loads without running any Luau.
    pub exit_after_startup: bool,
}

pub struct HeadlessPlugin;

impl Plugin for HeadlessPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, headless_startup);
    }
}

pub(crate) fn headless_startup(config: Res<HeadlessConfig>) {
    tracing::info!(
        exit_after_startup = config.exit_after_startup,
        "Headless runtime starting"
    );
}
