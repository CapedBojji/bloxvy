use std::path::PathBuf;

use clap::{Parser, ValueEnum};

#[derive(Parser, Debug)]
#[command(name = "rox-runtime", about = "Roblox headless runtime")]
pub struct Args {
    /// Path to the .rbxl or .rbxm place/model file
    #[arg(long)]
    pub place: PathBuf,

    /// Runtime mode
    #[arg(long, value_enum, default_value = "headless")]
    pub mode: RuntimeMode,

    /// Exit immediately after startup systems run (skips script execution)
    #[arg(long, default_value_t = false)]
    pub exit_after_startup: bool,
}

/// Runtime execution mode. Only headless is supported in this MVP.
/// Additional modes (e.g. Graphics) can be added later.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum RuntimeMode {
    Headless,
}
