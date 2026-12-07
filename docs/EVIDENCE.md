# Engineering evidence register

Initial state: fresh repository; no code, protocol captures, hardware tests or validated compatibility. Documentation scaffold does not establish radio operability.

| Pass | Status | Evidence | Blocker |
|---|---|---|---|
| P01 | REVIEW | research/sources.md and docs/HOST_SETUP.md committed; sources indexed | VX-8DR confirmed by user; physical cable and local PDF archive pending |
| P02 | REVIEW | Cargo.toml, src/main.rs, docs/ARCHITECTURE.md committed | Compilation and host tests pending |
| P03 | REVIEW | docs/BENCH.md checklist | Physical cable, manual archive and bench evidence pending |
| P04-B | REVIEW | src/lib.rs: offline validator and simulated receiver; 14 new tests authored | Rust toolchain unavailable in current execution environment; tests not run; physical transport pending |
| P05-P12 | NOT STARTED | None | Prerequisite gates |

For each pass append date, commit, scope, source URL and pinpoint, command, observed result, fixture hash where appropriate, reviewer, defects and acceptance decision. Keep actual radio dumps and personal identifiers out of Git.

## Scope update — 2026-12-03
Channel lists only on macOS and Arch Linux. No firmware work or APRS configuration. See [source register](../research/sources.md) and [host setup](HOST_SETUP.md). Preferred cable candidate RPC-Y8R-UF for R/DR only; verify actual model before purchase. Hardware acceptance pending.

## VX-8DR target lock
User confirmed VX-8DR on 2026-12-03. Other models deferred. RPC-Y8R-UF candidate; physical tests pending. Run `cargo test` and `cargo run -- ports` on both hosts. Enumeration does not open ports or identify the radio. See [architecture](ARCHITECTURE.md) and [bench](BENCH.md).

## P03-A community review — REVIEW
Eight source records and ten failure modes crosswalked in [research/ham_forums.md](../research/ham_forums.md), commit `420e0d5dc6aa0ece5f413df735dca81066d32cec4eb607160a2af67e10793306`. Historical anecdotal evidence only; one mailing-list thread accessible only via indexed excerpt. No physical validation or Arch-specific successful clone established.

## P04-A — static protocol review
Pinned upstream commit 55d8fd4c0bb17fb1035292b302a5f3589b25181f. Ten claims crosswalked in [research/vx8dr_protocol.md](../research/vx8dr_protocol.md). P04 transport implementation and hardware gates remain pending; license review and serial framing verification required.

## P04-B implementation
Commit fd29cf00da0069fbf1d8d4b103d5fee2f62a12081d1797b9c8c1f39ccc8bb50c. No dependencies added. `command -v cargo; command -v rustc` returned exit 1 with no output. Compilation and test execution remain pending. Receiver is mock-only, no serial I/O, no upload, no real timers or echo handling. Stored Hz is raw BCD kHz multiplied by 1000, not corrected fractional channel spacing. Next: run cargo test and review on both target hosts; verify serial framing and deadline/echo policies before physical transport. 

## P07-A — independent channel profile research (REVIEW)
31 candidate records, 31 distinct receive frequencies, 24 bank definitions. Source register in [profiles/README.md](../profiles/README.md). 17 documented and 14 operator-pending rows. No radio import or write performed. All repeater operating status and missing offsets require confirmation. Receive-only policy is not a validated radio inhibit. P04–P06 hardware gates remain unchanged.

## P01-B — manufacturer and programmer literature expansion (2026-12-07, REVIEW)
Source matrix commit `c32810008fab44fd7f96a803876ba68573632aede0c695fa470240eeca247c45`. Five new source records S12–S16 and seven source segments S03-A01–A07 in [research/sources.md](../research/sources.md); existing community records preserved. Readback verified 23 unique source/segment identifiers. Manual archive, full rendered-page verification, Colt45 attribution, serial framing and physical bench remain pending. No code, device changes or hardware tests.

## P03-B — Owner feedback and programmer regressions (2026-12-07, REVIEW)
Commit `28979ae6e0bc2aaa3281b054734dd55ab9d972c89c331d28341e08083423b016`: [research/ham_forums.md](../research/ham_forums.md) expanded by H09–H20 and FM11–FM18. Readback confirmed 20 unique source IDs and eight new proposed cases. Duplicate reports and related-model evidence labeled; two direct thread access failures; no independent Arch success or verified Colt45 guide. No code, driver changes, radio image acquisition or hardware execution. Next: upstream fix provenance and synthetic regression fixtures. P03/P04 physical gate and all write gates unchanged.

## P03-C — Memory lifecycle and scan organization (2026-12-07, REVIEW)
Commit `ef32ed972a794af6308b877272400622b86c2fff0022c832eeab60bfc9fc1224`: [forum matrix](../research/ham_forums.md) extended with H21–H27 (six new URLs, one additional review segment) and FM19–FM24. Readback confirmed 27 unique evidence IDs and 14 unique tabulated regression cases (FM11–FM24). Manual masking page rendered and inspected; two screenshots unavailable. GPS serial experiment is not clone validation. No code changes, binary acquisition or hardware tests. Modern host clone validation, Colt45 attribution, patch provenance and hardware/write gates remain pending.

## P03-D — CHIRP baseline (2026-12-07, REVIEW)
Commit `815dd3e234e163b54f8d7d543f05d7b45475cb0b56f7ac5bca99ccd2d3a3bd07`; [host setup](HOST_SETUP.md) reviewed and read back. CHIRP official support, Linux AppImage and clone workflow verified from project documentation. Upstream ref `6d04bd6e67feb454bb1d8abeaa780889a6aed8dd`: both driver blobs match P04-A. Operator reports cable in transit. No CHIRP installation, serial enumeration, hardware testing, code reuse or upload performed. P03/P04/P08 gates remain unchanged.

## P07-B — Practical memory programming guide (2026-12-07, REVIEW)
Baseline `9d4df7bbb537dd434661f5a077cb7db77bb48fe7ca48097b53d9bda81d38699a`; chapter commit `432cd91c30951eefcfe527801d7cd6a2e01abc460be61c6eb523f74e9fc51e17`. [Memory programming guide](MEMORY_PROGRAMMING.md) adds keypad storage, CHIRP field semantics, bank operation, scan selection and offline profile review. Manual mirror rendered pp. 47, 54, 64; p. 53 screenshot unavailable, extracted text/indexed descriptions used. Static CSV inspection: 31 candidates, 17 documented, 14 pending, 13 receive-only, 12 amateur rows missing offset; two weather channels also belong to PRIORITY. No dataset changes, hardware tests or export; write gates unchanged.
