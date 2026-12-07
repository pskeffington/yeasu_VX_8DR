# macOS and Arch Linux — host bring-up
Preferred cable: Valley RPC-Y8R-UF for VX-8R/DR only. Verify model suffix before ordering. Do not use generic 5 V TTL or RS-232 cables. Connect with radio off; follow exact model instructions. No firmware operations.

## macOS
Before and after inserting USB cable (radio disconnected), run:
    sw_vers
    uname -m
    system_profiler SPUSBDataType
    ls /dev/cu.* /dev/tty.*
Expect a new serial device, often /dev/cu.usbserial-*. Use actual observed path; if absent consult official FTDI VCP guidance for OS version; do not install random drivers. Current CHIRP requires Big Sur or later. Close other applications holding the port.

## Arch Linux
    uname -r
    lsusb
    ls -l /dev/ttyUSB* /dev/serial/by-id/
    id
    journalctl -k -n 50
If device group is uucp and user lacks access: sudo usermod -aG uucp "$USER"; log out/in and recheck id. Do not chmod 777 or run radio application as root. Kernel FTDI driver normally binds automatically; inspect logs if missing. Prefer stable by-id link if present.

## Baseline
Use current CHIRP as an independent reference tool, not a runtime dependency. Select exact radio model and observed serial port; follow CHIRP download-from-radio prompts. Manufacturer clone mode uses FW during power-on, BAND for source and MODE for destination. Follow model-specific software prompts; clone TX denotes data transfer. Do not send arbitrary terminal bytes. Save original image privately, record sha256, download twice and compare. Preserve unrelated settings, no PTT or intentional RF transmission. Export channel CSV; check names, frequencies, tones, offsets, modes, banks and skips where supported. No upload before model, backup and offline roundtrip gates plus operator approval.

## Engineering
Native Rust CLI first: list ports, read image, inspect, export CSV, import/diff offline, then guarded upload. Build for both Mac architectures as available and Arch x86_64; actual host tests required. Use integer Hz, model-specific constraints and preserve all non-channel bytes except documented integrity fields. Defer APRS, firmware research and general settings. Treat clone transport as full-image transfer where required, not firmware flashing.

## VX-8DR target lock
User confirmed VX-8DR on 2026-12-03. Other models deferred. RPC-Y8R-UF candidate; physical tests pending. Run `cargo test` and `cargo run -- ports` on both hosts. Enumeration does not open ports or identify the radio. See [architecture](ARCHITECTURE.md) and [bench](BENCH.md).

## CHIRP baseline review — 2026-12-07 (P03-D)

Operator reports programming cable is on the way; delivery and hardware acceptance pending.

- [Official downloads](https://chirpmyradio.com/projects/chirp/wiki/Download): use maintained date-versioned CHIRP, not legacy; macOS Big Sur or newer, Intel and Apple Silicon.
- [Supported radios](https://chirpmyradio.com/projects/chirp/wiki/Supported_Radios): select VX-8DR explicitly, not VX-8R or VX-8GE.
- [Linux installation](https://chirpmyradio.com/projects/chirp/wiki/ChirpOnLinux): official AppImage is now recommended; use matching architecture and exact downloaded filename, record build date. If unavailable, follow documented wheel/pipx method with system-site-packages and distro wxPython. Do not alter system Python with sudo pip.
- [Beginner guide](https://chirpmyradio.com/projects/chirp/wiki/Beginners_Guide): clone workflow reads/writes whole images. CSV is memory interchange, not a complete backup or directly uploadable image. Import into a verified working copy of the DR's own image.
- [Upstream repository](https://github.com/kk7ds/chirp) is GPL-3.0; pinned driver files have GPL-3.0-or-later headers. Treat CHIRP as a standalone reference application; no runtime dependency or code reuse authorized by this review.

### Exact driver review

Upstream master resolved to `6d04bd6e67feb454bb1d8abeaa780889a6aed8dd`. Retrieved [vx8.py](https://github.com/kk7ds/chirp/blob/6d04bd6e67feb454bb1d8abeaa780889a6aed8dd/chirp/drivers/vx8.py) and [yaesu_clone.py](https://github.com/kk7ds/chirp/blob/6d04bd6e67feb454bb1d8abeaa780889a6aed8dd/chirp/drivers/yaesu_clone.py); blob IDs b8c7e4bfef0a14ace57ac14b17ebbfa387feb1e9 and 0b93000e4f299e9548aad22300863e831e1ef444 match P04-A. This verifies those files are unchanged at the inspected ref, not that all upstream dependencies or historical fixes have been reviewed.

Driver anchors: vx8.py 503–512 (38400 baud, 65227 raw bytes, 10-byte header, 65217-byte body, 32-byte chunks); 581–617 (clone prompts, feature declarations); 1483–1486 (DR model signature AH29D). yaesu_clone.py 275–286 (sync and matching). CHIRP filename/metadata overhead can differ from raw payload size. Do not reject a saved image solely by file size or assume CSV includes bank state.

### First-session checklist (not run)

1. Install CHIRP on both hosts and record the exact build date, OS version and architecture. Before radio connection, observe cable USB enumeration and actual serial device; no sudo GUI or broad permission changes.
2. With charged radio off, connect cable. Hold FW during power-on; CLONE should appear. In CHIRP use Radio > Download From Radio, exact Yaesu VX-8DR and observed port. Confirm prompt, then press BAND to initiate the wired transfer. Do not use PTT.
3. Save a private original .img without edits. Repeat download and compare hashes (macOS shasum -a 256, Linux sha256sum); investigate differences rather than silently treating them as volatile. Record build, model, read outcome, image size and hash without uploading actual image or private identifiers.
4. Repeat on second host. Export CSV and inspect names, RX, offset/split, tones, modes, skip, bank membership (separately if export does not retain banks). Keep original unchanged.
5. Offline: import only verified profile rows into a copy of the image; reconcile counts, names, duplicates, frequencies, bank membership and unchanged settings. Existing profiles are not upload-ready.
6. No upload until existing P08 safety gates and operator approval. For subsequent approved upload, power up in clone mode, press MODE to reach WAIT before confirming the CHIRP upload prompt; read back and compare. No RF transmission as part of this programming test.

Known regression risks: FM11 frequency accuracy, FM12 bank activation, FM13 truncation, FM14 unsupported settings, FM15 fractional/odd-split values. Current build behavior and cable communication remain untested. See [forum register](../research/ham_forums.md).
