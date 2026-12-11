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

## Operator transfer contract — 2026-12-11 (controlling P07 instructions)

The operator has successfully exported a radio memory CSV and explicitly reports that the existing programming workflow expects that same file to be edited for transfer back to the radio. Do not substitute the research profile, generic CHIRP CSV, newly designed schema, or direct serial implementation for this established workflow.

- Canonical immutable baseline: `profiles/radio_exports/VX-8DR-20261210_radio_export_memories.csv` (82 memory rows, 15 columns). Preserve the original revision in Git. On the operator host, edit the actual working export at its existing path and filename after making an immutable backup; do not regenerate it from the master register.
- Exact header: `channel,name,rx_hz,offset_or_split_hz,rx_stored_hz,offset_stored_hz,mode,duplex,step_khz,power,tone_mode,ctcss_hz,dcs_code,flags_hex,label_hex`. Preserve column order, comma delimiter, ASCII/UTF-8 without BOM, LF with terminal newline, empty fields, channel IDs, row order and unedited bytes. Do not round fractional channels or independently guess raw stored frequency, flags, label encoding, tone encoding or split semantics.
- FIRST identify the actual operator-host program, version, invocation, input path, source image and import/write implementation used for the successful export. Inspect its code, help and logs. The current repository Rust CLI only supports port enumeration; no CSV upload command exists in that baseline. CSV is a memory edit artifact, not evidence of a complete binary clone image or a serial wire format.
- Maintain the source-validated master list separately from the radio export. Crosswalk by physical memory slot and full channel semantics, not label alone. A source conflict, duplicate, unavailable mode, missing offset, or unverified encoded-field change must remain pending; never overwrite a slot or alter flags by inference.
- Implement or reuse the actual importer against the original image, if the confirmed tool requires one. Verify untouched CSV roundtrip, byte-identical no-op image roundtrip, one reversible edit in an offline copy, field/byte diff restricted to intended record and necessary integrity bytes, and existing model/checksum/write safety gates. Preserve unrelated settings, masked memories and bank memberships. No speculative codec or new transfer mechanism.
- Stop before radio upload until the exact workflow, backup and offline diff are verified and the operator authorizes a device write. After authorized programming, download/read back and compare edited fields and unrelated settings. No RF transmission during testing. Record commands, tool version, paths (redact private paths as needed), hashes, results and blockers in docs/EVIDENCE.md.
- The master register is not a radio import file. Do not commit private binary clone images or personal APRS identifiers. The user-authorized CSV baseline may remain in Git.

Priority: resolve the real export -> same-file edit -> existing importer -> validated radio write/readback mechanism before expanding native transport, redesigning schemas, or declaring a profile upload-ready.
