# Yaesu VX-8 Radio Programming

macOS and Arch Linux radio memory programming, configuration management and backup research for the Yaesu VX-8DR. Proposed native Rust implementation with an offline-first workflow.

## Engineering navigation

- [Engineering task force and Codex instructions](AGENTS.md)
- [Phased implementation roadmap](docs/ROADMAP.md)
- [Engineering evidence register](docs/EVIDENCE.md)

## Project status

Rust port-enumeration bootstrap committed; build and hardware validation pending. VX-8R, VX-8DR and VX-8GR support must be established separately. Firmware flashing and transmit restriction bypass are outside scope.

## Next pass

P02: compile and test the read-only port enumeration bootstrap on macOS and Arch; P03 physical cable checks remain pending.

## Scope update — 2026-12-03
Channel lists only on macOS and Arch Linux. No firmware work or APRS configuration. See [source register](research/sources.md) and [host setup](docs/HOST_SETUP.md). Preferred cable candidate RPC-Y8R-UF for R/DR only; verify actual model before purchase. Hardware acceptance pending.

## VX-8DR target lock
User confirmed VX-8DR on 2026-12-03. Other models deferred. RPC-Y8R-UF candidate; physical tests pending. Run `cargo test` and `cargo run -- ports` on both hosts. Enumeration does not open ports or identify the radio. See [architecture](docs/ARCHITECTURE.md) and [bench](docs/BENCH.md).

- [Amateur radio forum evidence and troubleshooting crosswalk](research/ham_forums.md)

## Channel profiles
[Massachusetts South Shore research profile](profiles/README.md) — source-tracked offline dataset, not upload-ready.
