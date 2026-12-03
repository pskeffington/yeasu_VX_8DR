# VX-8DR architecture — P02 draft
User confirmed VX-8DR on 2026-12-03. Other variants deferred. Channel lists only.
Rust std-only bootstrap: host enumeration -> future serial transport -> read-only clone acquisition -> image codec -> typed channel list -> offline diff -> guarded upload. No firmware or APRS operations.
Current CLI ports enumerates candidate paths without opening devices. Names are not proof of cable identity. Future transport requires independently verified model protocol, bounded timeouts and mock tests. No dependencies approved yet. Any new crate requires license and security review.
Threats: wrong serial device, corrupt image, untrusted CSV, accidental upload, private backup leakage. Mitigate with explicit port choice, checksums, model matching, immutable backups, private storage, bounded parsing and write interlock. Never assume a clone image is firmware.
Acceptance: reviewer checks module boundaries and threat model; run cargo test on macOS and Arch, compare unplugged/plugged port lists. Physical clone tests remain blocked pending cable. No device writes implemented.
