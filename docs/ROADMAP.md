# Phased engineering roadmap

Statuses: READY, NOT STARTED, BLOCKED, REVIEW, ACCEPTED. Initial state: P01 REVIEW (sources indexed; VX-8DR confirmed; physical cable and local manual archive pending); P02 REVIEW (bootstrap committed, tests pending); P03 REVIEW (checklist drafted, bench pending); P04-P12 NOT STARTED. Every pass records source refs, commands, result and reviewer. Failure stops dependent passes; preserve original images and revert unaccepted code.

| Pass | Owner / reviewer | Deliverable | Acceptance gate |
|---|---|---|---|
| P01 Source survey | ENG-14 / ENG-02 | research/sources.md | Manufacturer manuals and exact model/revision matrix; distinguish documented vs inferred facts; licenses recorded |
| P02 Architecture | ENG-01 / ENG-11 | docs/ARCHITECTURE.md | Rust decision, module contracts, threat model, dependency allowlist, mock strategy |
| P03 Bench interface | ENG-03 / ENG-04 | docs/BENCH.md | Verify cable pinout, voltage and clone procedure from reliable sources before attachment; record OS and hardware |
| P04 Transport | ENG-04 / ENG-13 | crates/transport | Mock tests for short reads, timeout, disconnect, malformed frames; no physical writes |
| P05 Backup | ENG-05 / ENG-13 | crates/image | Read-only acquisition on confirmed model; two consistent dumps or explained volatile bytes; hash and private storage |
| P06 Codec | ENG-05 / ENG-08 | crates/codec | Byte-identical parse/serialize on untouched fixtures; checksums verified; unknown bytes retained |
| P07 Channel editor | ENG-06 / ENG-02 | crates/core and crates/cli | Typed frequencies, modes, names, tones and banks where supported; invalid values rejected |
| P08 Write safety | ENG-11 / ENG-13 | docs/WRITE_GATE.md | Dry-run diff, model match, verified backup, explicit confirmation, validated bounds, recovery plan; bench operator approval |
| P09 Hardware roundtrip | ENG-03 / ENG-13 | local bench report | One reversible memory edit, readback verification and restore under operator supervision; no intentional RF transmission |
| P10 Desktop UI | ENG-07 / ENG-13 | apps/desktop | Import/export, offline editing, diff preview, clear failure messages; writes gated |
| P11 Channel lists and variants | ENG-09 / ENG-10 | docs/COMPATIBILITY.md | Per-model fixture and physical validation; unsupported features disabled; location identifiers private |
| P12 Release | ENG-15 / ENG-12 | release checklist | Clean build, test logs, license/SBOM review, documented supported hardware and limitations |

P01 precedes P02/P03; P04 depends on P02/P03; P05-P09 sequential; P10 may begin offline after P07; P11 requires independent variant evidence; P12 requires accepted scope. No unsupported model write. Never use firmware flashing as a recovery assumption.

## Scope update — 2026-12-03
Channel lists only on macOS and Arch Linux. No firmware work or APRS configuration. See [source register](../research/sources.md) and [host setup](HOST_SETUP.md). Preferred cable candidate RPC-Y8R-UF for R/DR only; verify actual model before purchase. Hardware acceptance pending.

## VX-8DR target lock
User confirmed VX-8DR on 2026-12-03. Other models deferred. RPC-Y8R-UF candidate; physical tests pending. Run `cargo test` and `cargo run -- ports` on both hosts. Enumeration does not open ports or identify the radio. See [architecture](ARCHITECTURE.md) and [bench](BENCH.md).

## P04-B incremental status
REVIEW: `src/lib.rs` offline validator, BCD and mock state machine committed. Run `cargo test` on both targets before acceptance. Physical P03 and P04 transport remain blocked; no timers/echo policy or device access implemented. P06 offline parser work may proceed after mock review, but no hardware claims.

## P07-A independent profile work
REVIEW: source-tracked South Shore CSV and 24 bank definitions in profiles/. P07-A can proceed offline without bypassing P04–P06 gates. Next: validate schema, source references, bank capacity, duplicates and transmit policy; reject incomplete repeaters for hardware export. Verify actual radio receive-only behavior and preserve original image before any writes.
