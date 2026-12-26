use crate::flags::{Xtask, XtaskCmd};
use crate::godot::handle_godot_commands;
use color_eyre::Result;

mod flags;
mod godot;

fn main() -> Result<()> {
    color_eyre::install()?;
    let args = Xtask::from_env_or_exit();

    match &args.subcommand {
        XtaskCmd::Godot(godot) => handle_godot_commands(godot)?,
    }

    Ok(())
}
