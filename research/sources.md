# Technical source register — 2026-12-03
Scope: channel-list programming only; macOS and Arch Linux. Firmware modification excluded.

| ID | Source | Evidence / limitation |
|---|---|---|
| S01 | [Yaesu VX-8R official product and manual index](https://yaesu.com/product-detail.aspx?CatName=Legacy&Model=VX-8R) | Manufacturer source |
| S02 | [VX-8R manual mirror](https://www.rigpix.com/yaesu/vx8r_manual.pdf#page=137) | Printed p135: clone procedure |
| S03 | [Yaesu VX-8DR/DE manual](https://yaesu.com/Files/4CB43DCB-1018-01AF-FA59D5B2EDAF2F37/VX-8DR_DE_OM_USA_EXP_EU_ENG_EH029M259.pdf) | Printed p135: cloning; cross-region cloning prohibited; indexed page inspected, PDF retrieval/screenshot unavailable |
| S04 | [CHIRP cable guide](https://chirpmyradio.com/projects/chirp/wiki/CableGuide) | VX-8R/DR 3.3 V signaling, proprietary connector; GR different |
| S05 | [Valley RPC-Y8R-UF](https://shop.valley-ent.com/yaesu-usb-ftdi-radio-programming-cable-vx-8r-and-vx-8dr.html) | FTDI VCP, R/DR only, $37.99 listed; bench verification pending |
| S06 | [RT Systems VX-8/D](https://www.rtsystemsinc.com/VX-8D_c_123.html) | USB-59 alternative; CHIRP caveat per S04 |
| S07 | [CHIRP VX8 driver](https://github.com/kk7ds/chirp/blob/master/chirp/drivers/vx8.py) | Reference implementation; mutable branch, pin commit and audit license before reuse |
| S08 | [CHIRP supported radios](https://chirpmyradio.com/projects/chirp/wiki/Supported_Radios) | R/DR listed |
| S09 | [CHIRP downloads](https://chirpmyradio.com/projects/chirp/wiki/Download) | macOS Big Sur+ and Linux |
| S10 | [FTDI VCP](https://ftdichip.com/drivers/vcp-drivers/) | Linux kernel driver; Mac driver if needed |
| S11 | [ArchWiki serial access](https://wiki.archlinux.org/title/Working_with_the_serial_console) | uucp group guidance |

Acquire manuals locally from manufacturer or mirror; record SHA256 and exact edition; do not redistribute copyrighted PDFs without permission. No binary downloads were performed in this pass. Verify model label before cable purchase. Do not infer GR compatibility.

## VX-8DR target lock
User confirmed VX-8DR on 2026-12-03. Other models deferred. RPC-Y8R-UF candidate; physical tests pending. Run `cargo test` and `cargo run -- ports` on both hosts. Enumeration does not open ports or identify the radio. See [architecture](docs/ARCHITECTURE.md) and [bench](docs/BENCH.md).
