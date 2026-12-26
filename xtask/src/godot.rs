use crate::flags;
use crate::flags::GodotCmd;
use color_eyre::Result;
use color_eyre::eyre::{OptionExt, bail};
use std::borrow::Cow;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use xshell::{Shell, cmd};

const DEFAULT_REMOTE: &str = "https://github.com/godotengine/godot";

pub fn handle_godot_commands(flag: &flags::Godot) -> Result<()> {
    let path = flag.path.clone().unwrap_or_else(|| PathBuf::from("."));

    match &flag.subcommand {
        GodotCmd::Pull(pull) => handle_pull(&path, &pull.tag, pull.remote.as_deref())?,
        GodotCmd::Diff(diff) => handle_diff(&path, &diff.revisions)?,
    }

    Ok(())
}

fn patches_for_tag(tag: &str) -> Result<Vec<&'static str>> {
    let version = tag.strip_suffix("-stable").unwrap_or(tag);

    // parse version number
    let mut parts = version.split('.');
    let major = parts
        .next()
        .ok_or_eyre("missing major version")?
        .parse::<u32>()?;

    let minor = parts
        .next()
        .ok_or_eyre("missing major version")?
        .parse::<u32>()?;

    let patch = parts.next().unwrap_or("0").parse::<u32>()?;

    let mut patches = Vec::new();

    if major == 4 {
        if minor == 0 {
            patches.push("pre-4.1")
        } else if minor == 1 && patch < 4 {
            patches.push("pre-4.1.4")
        }
    }

    Ok(patches)
}

fn handle_pull(path: &Path, tags: &[String], remote: Option<&str>) -> Result<()> {
    let sh = Shell::new()?;
    sh.change_dir(path);

    // clone or fetch the remote
    let expected_git_directory = path.join(".git");
    if expected_git_directory.is_dir() {
        if remote.is_some() {
            bail!("`--remote` cannot be used with an existing tree");
        }

        cmd!(sh, "git fetch --tags").run()?;
    } else {
        let remote = remote.unwrap_or(DEFAULT_REMOTE);
        sh.create_dir(path)?;
        cmd!(sh, "git clone --bare {remote} {expected_git_directory}").run()?;
        cmd!(sh, "git switch --orphan gdpatch-empty").run()?;
    }

    // collect a list of tags to update
    let tags = if tags.is_empty() {
        let mut all_tags = Vec::new();

        let tag_output = cmd!(sh, "git tag").read()?;
        for tag in tag_output.lines() {
            let tag = tag.trim();

            if !tag.starts_with("4.") {
                continue;
            }

            all_tags.push(tag.to_string());
        }

        Cow::Owned(all_tags)
    } else {
        Cow::Borrowed(tags)
    };

    // checkout all the tags we want
    let patch_base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("godot_patches");
    for tag in &*tags {
        if path.join(tag).exists() {
            // revert worktree to tag
            cmd!(sh, "git -C {tag} reset --hard {tag}").run()?;
        } else {
            // checkout new worktree
            cmd!(sh, "git worktree add -fd -- {tag} {tag}").run()?;
        }

        // apply patches if needed
        let patches = patches_for_tag(tag)?;

        for patch in patches {
            let patch_path = patch_base.join(format!("{patch}.patch"));
            cmd!(sh, "git -C {tag} apply {patch_path}").run()?;
        }
    }

    Ok(())
}

#[derive(Debug, Clone)]
struct Commit {
    hash: String,
    timestamp: u64,
    message: String,
    files_changed: Vec<String>,
}

fn collect_diffs(
    sh: &Shell,
    revisions: &str,
    repo_file_to_local_files: HashMap<String, HashSet<PathBuf>>,
) -> Result<HashMap<PathBuf, Vec<Commit>>> {
    // collect commits that change files we care about, recording their hash
    let mut commits_by_local_files: HashMap<PathBuf, HashMap<String, Commit>> = HashMap::new();

    for (repo_path, local_paths) in repo_file_to_local_files {
        let output = cmd!(
            sh,
            "git log --format='%h %ct %s' --abbrev-commit --abbrev=12 {revisions} -- {repo_path}"
        )
        .read()?;

        if output.trim().is_empty() {
            continue;
        }

        for local_path in &local_paths {
            let commits = commits_by_local_files
                .entry(local_path.clone())
                .or_default();

            for line in output.lines() {
                let mut parts = line.splitn(3, ' ');
                let hash = parts
                    .next()
                    .ok_or_eyre("git changed output format")?
                    .to_string();

                match commits.entry(line.to_owned()) {
                    Entry::Occupied(mut entry) => {
                        entry.get_mut().files_changed.push(repo_path.clone());
                    }
                    Entry::Vacant(entry) => {
                        let timestamp = parts
                            .next()
                            .ok_or_eyre("git changed output format")?
                            .parse::<u64>()?;

                        let message = parts
                            .next()
                            .ok_or_eyre("git changed output format")?
                            .to_string();

                        entry.insert(Commit {
                            hash,
                            timestamp,
                            message,
                            files_changed: vec![repo_path.clone()],
                        });
                    }
                }
            }
        }
    }

    Ok(commits_by_local_files
        .into_iter()
        .map(|(path, commits)| {
            // drop hash key and sort by timestamp
            let mut commits = commits.into_values().collect::<Vec<_>>();
            commits.sort_by_key(|commit| commit.timestamp);
            (path, commits)
        })
        .collect::<HashMap<PathBuf, Vec<Commit>>>())
}

const DIFF_COMMENT: &str = "// DIFF: ";
fn handle_diff(path: &Path, revisions: &str) -> Result<()> {
    let sh = Shell::new()?;
    sh.change_dir(path);

    // collect all DIFF comments
    let repo_base_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let main_path = repo_base_path.join("crates");

    let mut remote_path_to_local_paths: HashMap<String, HashSet<PathBuf>> = HashMap::new();

    for entry in WalkDir::new(&main_path) {
        let entry = entry?;

        if !entry.file_type().is_file() {
            continue;
        }

        let extension = entry.path().extension().and_then(|os| os.to_str());
        if extension != Some("rs") {
            continue;
        }

        // collect all `// DIFF` comments in the file to see what files we need to check
        let file = BufReader::new(File::open(entry.path())?);

        for line in file.lines() {
            let line = line?;

            let Some(stripped) = line.strip_prefix(DIFF_COMMENT) else {
                continue;
            };

            for remote_path in stripped.split_whitespace() {
                if remote_path.is_empty() {
                    continue;
                }

                remote_path_to_local_paths
                    .entry(remote_path.to_owned())
                    .or_default()
                    .insert(entry.path().to_owned());
            }
        }
    }

    let local_path_to_commits = collect_diffs(&sh, revisions, remote_path_to_local_paths)?;

    // format output nicely
    for (i, (local_path, commits)) in local_path_to_commits.into_iter().enumerate() {
        if i != 0 {
            println!();
        }

        let relative_path = local_path.strip_prefix(&repo_base_path)?;
        println!("{}", relative_path.display());

        for commit in commits {
            let files_changed = commit.files_changed.join(", ");
            println!("    {} {} ({})", commit.hash, commit.message, files_changed);
        }
    }

    Ok(())
}
