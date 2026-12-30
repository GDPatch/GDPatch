# `gdpatch-godot` integration tests

Harness and custom Godot engine module for comparing the results of `gdpatch-godot` to the upstream implementation.

## Usage

The `xtask` crate in this repository has convenient aliases for building and testing Godot versions with this tool. For detailed documentation, run `cargo godot --help`, but `cargo godot test build-and-run <tag>` should work for most use cases. 