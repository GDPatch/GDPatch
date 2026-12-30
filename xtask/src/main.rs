use crate::flags::{Xtask, XtaskCmd};
use crate::godot::handle_godot_commands;
use clap::Parser;
use color_eyre::Result;

mod flags;
mod godot;

fn main() -> Result<()> {
    color_eyre::install()?;
    let args = Xtask::parse();

    match &args.subcommand {
        XtaskCmd::Godot(godot) => handle_godot_commands(godot)?,
    }

    Ok(())
}
