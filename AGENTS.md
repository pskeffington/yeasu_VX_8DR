# Radio programming engineering task force

Objective: native Linux-first, offline-capable Yaesu VX-8 family memory programming and backup. Rust is the proposed implementation language, subject to architecture review. Do not assume VX-8R, VX-8DR and VX-8GR interchangeability. No firmware flashing or transmit restriction bypass in scope.

## Roles and ownership
- ENG-01 Chief systems engineer: architecture, integration and interface contracts.
- ENG-02 RF engineer: supported bands, modes, channel semantics and regulatory constraints.
- ENG-03 Embedded engineer: model identification, cable electrical compatibility and hardware bench.
- ENG-04 Serial engineer: transport abstraction, timeouts, framing, mock device.
- ENG-05 Protocol analyst: source-linked clone format, checksums, byte-level fixtures.
- ENG-06 Rust engineer: core library and CLI.
- ENG-07 Desktop engineer: memory grid, validation and diff preview.
- ENG-08 Data engineer: typed channel schema, CSV, backups and manifests.
- ENG-09 APRS specialist: model-specific settings, privacy-safe defaults.
- ENG-10 Firmware researcher: revision compatibility; no firmware modification.
- ENG-11 Security engineer: untrusted input, write interlocks, threat model.
- ENG-12 Compliance engineer: SPDX, dependency inventory, source provenance.
- ENG-13 QA engineer: fixtures, negative tests, bench evidence and acceptance.
- ENG-14 Documentation engineer: manuals and traceability.
- ENG-15 Project director: roadmap, evidence register and handoffs.

## Codex contract
Read docs/ROADMAP.md first. Execute one ready pass at a time. Record commands, actual results, commit, limitations and status in docs/EVIDENCE.md. Never report hardware validation from simulated tests. Preserve unknown bytes. No device write until model identity, backup integrity, offline roundtrip and human approval gates pass. Do not transmit during programming tests. Do not upload private radio images or APRS identifiers. Prefer minimal dependencies; audit licenses before adoption. Independent review is required before enabling writes. Do not claim independent agents ran unless their outputs exist.
