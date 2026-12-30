use crate::godot::find_build_godot_binary;
use clap::{Args, Parser, Subcommand, ValueHint};
use color_eyre::Result;
use std::path::{Path, PathBuf};

#[derive(Debug, Parser)]
#[command(
    name = "xtask",
    subcommand_required = true,
    arg_required_else_help = true
)]
pub struct Xtask {
    #[command(subcommand)]
    pub subcommand: XtaskCmd,
}

#[derive(Debug, Subcommand)]
pub enum XtaskCmd {
    /// Manages Godot worktrees.
    Godot(GodotArgs),
}

#[derive(Debug, Args)]
#[command(subcommand_required = true, arg_required_else_help = true)]
pub struct GodotArgs {
    /// Path to the Git tree.
    #[arg(
        long,
        global = true,
        value_hint = ValueHint::DirPath,
        default_value = ".",
    )]
    pub path: PathBuf,

    #[command(subcommand)]
    pub subcommand: GodotCmd,
}

#[derive(Debug, Subcommand)]
pub enum GodotCmd {
    /// Updates/clones Godot worktrees, applying source patches if needed.
    #[clap(alias = "p")]
    Pull(PullArgs),

    /// Compares two Godot revisions for relevant changes using `// DIFF` comments.
    #[clap(alias = "d")]
    Diff(DiffArgs),

    /// Runs the `gdpatch-godot` comparison test suite.
    #[clap(alias = "t")]
    Test(TestArgs),
}

#[derive(Debug, Args)]
pub struct PullArgs {
    /// A URL to clone from.
    #[arg(short, long)]
    pub remote: Option<String>,

    /// The tags to update. Leave empty to update all tags.
    pub tag: Vec<String>,
}

#[derive(Debug, Args)]
pub struct DiffArgs {
    /// Revisions to compare in Git format (e.g. `4.0-stable..4.1-stable`).
    pub revisions: String,
}

#[derive(Debug, Args)]
pub struct TestArgs {
    #[command(subcommand)]
    pub subcommand: TestCmd,
}

#[derive(Debug, Args)]
pub struct BuildAndRunArgs {
    #[clap(flatten)]
    pub build: SharedBuildArgs,

    #[clap(flatten)]
    pub run: SharedRunArgs,

    /// The tag to test.
    pub tag: String,

    /// Additional arguments to pass to `cargo test`.
    #[arg(last = true)]
    pub extra_arguments: Vec<String>,
}

#[derive(Debug, Subcommand)]
pub enum TestCmd {
    /// Runs the test suite.
    #[clap(alias = "r")]
    Run(RunArgs),

    /// Builds a minimal Godot engine build to do a test run with.
    #[clap(alias = "b")]
    Build(BuildArgs),

    /// Builds a Godot binary and runs the test suite with it.
    #[clap(alias = "br")]
    BuildAndRun(BuildAndRunArgs),
}

#[derive(Debug, Args)]
pub struct SharedRunArgs {
    /// Overrides the test corpus. Defaults to the included corpus.
    #[arg(long, value_hint = ValueHint::DirPath)]
    pub test_corpus: Option<PathBuf>,

    /// Runs coverage testing with `cargo llvm-cov`. Requires installing `cargo-llvm-cov` to be
    /// installed.
    #[arg(long)]
    pub coverage: bool,
}

#[derive(Debug, Args)]
pub struct RunArgs {
    #[clap(flatten)]
    pub shared: SharedRunArgs,

    /// The Godot binary to run.
    #[clap(flatten)]
    pub godot: RunGodotArgs,

    /// Additional arguments to pass to `cargo test`.
    #[arg(last = true)]
    pub extra_arguments: Vec<String>,
}

#[derive(Debug, Args)]
#[command(group = clap::ArgGroup::new("godot").multiple(false).required(true))]
pub struct RunGodotArgs {
    /// Path to a Godot binary.
    #[arg(long = "godot", group = "godot", conflicts_with = "tag", value_hint = ValueHint::ExecutablePath)]
    pub binary_path: Option<PathBuf>,

    /// Overrides the suffix used to find the binary.
    #[arg(long, default_value_t = String::from("gdpatch-test"), requires = "tag")]
    pub build_suffix: String,

    /// The tag to run.
    #[arg(group = "godot")]
    pub tag: Option<String>,
}

impl RunGodotArgs {
    pub fn find(&self, repo_root: &Path) -> Result<PathBuf> {
        match (&self.binary_path, &self.tag) {
            (Some(path), None) => Ok(path.clone()),
            (None, Some(tag)) => find_build_godot_binary(repo_root, tag, &self.build_suffix),
            _ => unreachable!(), // clap should prevent this
        }
    }
}

#[derive(Debug, Args)]
pub struct SharedBuildArgs {
    /// Sets the linker used to build Godot.
    #[arg(long)]
    pub linker: Option<String>,

    /// Specifies a path (relative to the Godot checkout) to store the SConstruct
    /// build cache.
    #[arg(long, value_hint = ValueHint::DirPath, default_value = "cache")]
    pub cache: PathBuf,

    /// Disables SConstruct build caching.
    #[arg(long, conflicts_with = "cache")]
    pub no_cache: bool,

    /// Overrides the suffix applied to built binaries/objects.
    #[arg(long, default_value_t = String::from("gdpatch-test"))]
    pub build_suffix: String,
}

#[derive(Debug, Args)]
pub struct BuildArgs {
    #[clap(flatten)]
    pub shared: SharedBuildArgs,

    /// The tag to build.
    pub tag: String,

    /// Any additional arguments to pass to the build.
    #[arg(last = true)]
    pub extra_arguments: Vec<String>,
}
