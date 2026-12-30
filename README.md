# CineCraft

[Start here](AGENTS.md) ? [Current work](docs/STATUS.md) ? [Milestone](https://github.com/alexander1221/CineCraft/milestone/2)

A local-first cinematic previsualization and shot planning toolkit for filmmakers, built from scratch in Rust.

## Project status

The experimental prototype can create the reference scene, change camera focal length, render a frame and save the project locally.

## Project documents

- [Product](PRODUCT.md) ? [Roadmap](ROADMAP.md) ? [Draft constitution](.specify/memory/constitution.md)
- [SPEC-001](specs/001-scene-roundtrip/spec.md) ? [Acceptance checklist](specs/001-scene-roundtrip/checklists/requirements.md) ? [Proposed reference scene](specs/001-scene-roundtrip/mathematics.md)
## Headless prototype (SPEC-001)

Run from the workspace with Rust 2024 edition support:

~~~sh
cargo build --workspace --locked
cargo test --workspace --locked
~~~

Start `target/debug/cinecraft-cli --root <existing-directory>` with one JSON object per line on stdin. Use an empty local output folder on a filesystem supporting hard links. Existing files are never replaced.

~~~json
{"op":"create","args":{}}
{"op":"inspect","args":{}}
{"op":"render","args":{"file":"first.png"}}
{"op":"save","args":{"file":"take.cinecraft"}}
~~~

Restart the process and send `{"op":"open","args":{"file":"take.cinecraft"}}`. The output is a binary mask of a cube viewed along its axis. The first frame is intentionally a white square on black. The default profile supports the reference scene and focal-length changes.

The MCP stdio entry point is `target/debug/cinecraft-mcp --root <existing-directory>` (protocol 2025-03-26). See [commands](specs/001-scene-roundtrip/contracts/commands.md) and [verification](specs/001-scene-roundtrip/verification.md).

### Scene Core preview (SPEC-002)

Append `--scene-core` to either startup command to enable 13 operations, including groups, multiple cubes, local transforms, reparenting, undo and redo. Use `inspect` to read history availability. The first spatial change switches the project to v2. Use the same flag to reopen v2 copies. History lasts for one document session.

See the [CLI and MCP walkthrough](specs/002-scene-core/quickstart.md) and [operation contracts](specs/002-scene-core/contracts/commands.md).

### PowerShell 7 quickstart

After the debug build, run this command from the repository root with the default Cargo target directory.

~~~powershell
pwsh -NoProfile -File ./tools/quickstart.ps1
~~~

The script runs the example above and the [restart scenario](specs/001-scene-roundtrip/quickstart.md) in separate directories. It checks that an invalid edit returns exit code 1 and leaves the scene unchanged. The script itself exits with 0 on success. Windows also checks every pixel using System.Drawing. This check does not enforce network isolation.

### Independent offline acceptance (Linux)

Follow the [acceptance instructions](specs/001-scene-roundtrip/quickstart.md) to run `tools/acceptance.py`. The test uses Python, the MCP SDK, Pillow and libseccomp. These dependencies are only needed for acceptance. The script blocks network socket creation for itself and its children and saves logs and images under `target/acceptance-*`.
