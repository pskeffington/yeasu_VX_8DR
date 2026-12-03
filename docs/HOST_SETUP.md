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
