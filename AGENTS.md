# Radio programming engineering task force

Objective: native macOS and Arch Linux, offline-capable Yaesu VX-8DR memory programming and backup. Rust is the proposed implementation language, subject to architecture review. Do not assume VX-8R, VX-8DR and VX-8GR interchangeability. No firmware flashing or transmit restriction bypass in scope.

## Roles and ownership
- ENG-01 Chief systems engineer: architecture, integration and interface contracts.
- ENG-02 RF engineer: supported bands, modes, channel semantics and regulatory constraints.
- ENG-03 Embedded engineer: model identification, cable electrical compatibility and hardware bench.
- ENG-04 Serial engineer: transport abstraction, timeouts, framing, mock device.
- ENG-05 Protocol analyst: source-linked clone format, checksums, byte-level fixtures.
- ENG-06 Rust engineer: core library and CLI.
- ENG-07 Desktop engineer: memory grid, validation and diff preview.
- ENG-08 Data engineer: typed channel schema, CSV, backups and manifests.
- ENG-09 Channel-list specialist: bank management and CSV interoperability; APRS deferred.
- ENG-10 Compatibility engineer: model-specific memory layouts only; firmware research excluded.
- ENG-11 Security engineer: untrusted input, write interlocks, threat model.
- ENG-12 Compliance engineer: SPDX, dependency inventory, source provenance.
- ENG-13 QA engineer: fixtures, negative tests, bench evidence and acceptance.
- ENG-14 Documentation engineer: manuals and traceability.
- ENG-15 Project director: roadmap, evidence register and handoffs.

## Codex contract
Read docs/ROADMAP.md first. Execute one ready pass at a time. Record commands, actual results, commit, limitations and status in docs/EVIDENCE.md. Never report hardware validation from simulated tests. Preserve unknown bytes. No device write until model identity, backup integrity, offline roundtrip and human approval gates pass. Do not transmit during programming tests. Do not upload private radio images or APRS identifiers. Prefer minimal dependencies; audit licenses before adoption. Independent review is required before enabling writes. Do not claim independent agents ran unless their outputs exist.

## Scope update — 2026-12-03
Channel lists only on macOS and Arch Linux. No firmware work or APRS configuration. See [source register](research/sources.md) and [host setup](docs/HOST_SETUP.md). Preferred cable candidate RPC-Y8R-UF for R/DR only; verify actual model before purchase. Hardware acceptance pending.

## VX-8DR target lock
User confirmed VX-8DR on 2026-12-03. Other models deferred. RPC-Y8R-UF candidate; physical tests pending. Run `cargo test` and `cargo run -- ports` on both hosts. Enumeration does not open ports or identify the radio. See [architecture](docs/ARCHITECTURE.md) and [bench](docs/BENCH.md).

## Standing channel-plan requirement — 2026-12-07
User-directed policy: catalog all civilian communication channels with complete RX/TX frequency definitions, including amateur, GMRS, FRS, MURS and applicable repeater channels. Default to RX/TX where equipment authorization, operator privileges, band/mode limits and net permissions permit, including amateur emergency networks. Do not impose unnecessary transmit restrictions on authorized channels. Keep aviation, military, public safety, weather broadcasts and other unauthorized services receive-only in the VX-8DR profile. Service-level frequency definitions are independent of equipment-specific transmit eligibility; civilian use alone does not establish authorization. Preserve factory transmit boundaries and existing hardware/write acceptance gates. No firmware modification or transmit restriction bypass. This policy is a documentation requirement, not evidence of hardware validation.
