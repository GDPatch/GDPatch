use std::path::PathBuf;

xflags::xflags! {
    cmd xtask {
        /// Manages Godot worktrees.
        cmd godot {
            /// Path to the Git tree. Defaults to the current directory.
            optional --path path: PathBuf

            /// Updates/clones Godot worktrees, applying source patches if needed.
            cmd pull {
                /// A URL to clone from.
                optional --remote remote: String

                /// The tags to update. Leave empty to update all tags.
                repeated tag: String
            }

            /// Compares two Godot revisions for relevant changes using `// DIFF` comments.
            cmd diff {
                /// Revisions to compare in Git format (e.g. `4.0-stable..4.1-stable`).
                required revisions: String
            }
        }
    }
}
