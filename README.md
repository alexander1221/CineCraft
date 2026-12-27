# CineCraft

[Start here](AGENTS.md) ? [Current work](docs/STATUS.md) ? [Milestone](https://github.com/alexander1221/CineCraft/milestone/1)

A local-first cinematic previsualization and shot planning toolkit for filmmakers, built from scratch in Rust.

## Project status

The experimental prototype can create a scene, position a camera, render a frame and save the project locally.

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

Restart the process and send `{"op":"open","args":{"file":"take.cinecraft"}}`. The output is a binary mask of a cube viewed along its axis. The first frame is intentionally a white square on black. This prototype only supports the reference scene and focal-length changes.

The MCP stdio entry point is `target/debug/cinecraft-mcp --root <existing-directory>` (protocol 2025-03-26). See [commands](specs/001-scene-roundtrip/contracts/commands.md) and [verification](specs/001-scene-roundtrip/verification.md).

### Independent offline acceptance (Linux)

Follow the [acceptance instructions](specs/001-scene-roundtrip/quickstart.md) to run `tools/acceptance.py`. The test uses Python, the MCP SDK, Pillow and libseccomp. These dependencies are only needed for acceptance. The script blocks network socket creation for itself and its children and saves logs and images under `target/acceptance-*`.
