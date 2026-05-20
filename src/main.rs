use bevy::prelude::*;
use clap::Parser;

mod app;
mod cli;
mod headless;
mod luau;
mod roblox_dom;

use cli::Args;

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let args = Args::parse();
    let runtime_world = roblox_dom::load_place::load_runtime_world(&args.place)?;

    App::new()
        .add_plugins(MinimalPlugins)
        .insert_resource(runtime_world)
        .insert_resource(headless::plugin::HeadlessConfig {
            exit_after_startup: args.exit_after_startup,
        })
        .add_plugins(headless::plugin::HeadlessPlugin)
        .add_plugins(app::runtime_plugin::RuntimePlugin)
        .run();

    Ok(())
}
