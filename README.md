# Yaesu VX-8 Radio Programming

macOS and Arch Linux radio memory programming, configuration management and backup research for the Yaesu VX-8 family. Proposed native Rust implementation with an offline-first workflow.

## Engineering navigation

- [Engineering task force and Codex instructions](AGENTS.md)
- [Phased implementation roadmap](docs/ROADMAP.md)
- [Engineering evidence register](docs/EVIDENCE.md)

## Project status

Initial planning scaffold. No software implementation or hardware compatibility has been validated. VX-8R, VX-8DR and VX-8GR support must be established separately. Firmware flashing and transmit restriction bypass are outside scope.

## Next pass

P01: establish authoritative model-specific documentation, interface requirements and source provenance before implementing transport or connecting hardware.

## Scope update — 2026-12-03
Channel lists only on macOS and Arch Linux. No firmware work or APRS configuration. See [source register](research/sources.md) and [host setup](docs/HOST_SETUP.md). Preferred cable candidate RPC-Y8R-UF for R/DR only; verify actual model before purchase. Hardware acceptance pending.
