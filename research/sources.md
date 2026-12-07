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


## P01-B — VX-8DR manufacturer and programmer crosswalk (2026-12-07)

Baseline main: `d6056dca7600cd2d72b3b796fb5643d4cd529f645e57c1641bba2ca3979b3c24`. Existing S01–S11 and H01–H08 retained. Target DR only; channel-list management, not firmware or APRS.

| ID | Source | Evidence / limitation |
|---|---|---|
| S12 | [Yaesu VX-8DR legacy product page](https://yaesu.com/product-detail.aspx?CatName=Legacy&Model=VX-8DR) | Manufacturer model-specific product record; 16-character memory tags; product feature descriptions are not a serial protocol specification. |
| S13 | [RT Systems ADMS-VX8 software-only documentation](https://www.rtsystemsinc.com/ADMS-VX8-Programming-Software-Only-for-theBr-Yaesu-VX-8-and-VX-8D_p_132.html) | Vendor states its Mac programmer requires USB-59; generic cable guidance for Windows does not establish CHIRP or native Rust compatibility. |
| S14 | [RT Systems USB-59 cable](https://www.rtsystemsinc.com/USB-59-Programming-Cable_p_577.html) | Vendor identifies a proprietary seven-pin plug and Windows/macOS drivers; advertised for ADMS-VX8. Electrical signaling and Arch compatibility not established. |
| S15 | [RT Systems ADMS-VX8 kit](https://www.rtsystemsinc.com/ADMS-VX8-Programming-Software-and-USB-59-cable-for-the-Yaesu-VX-8-and-VX-8D_p_133.html) | Lists DR among supported models, excludes VX-8G, and specifies macOS 10.13.6 or later. Vendor claim only; no installation or purchase. |
| S16 | [CHIRP CableGuide revision 42](https://chirpmyradio.com/projects/chirp/wiki/CableGuide/42/annotate) | Historical version of S04; top screw-on interface and 3.3 V signaling. Not independent of S04; no direct measurement. USB-59 caveat must not be treated as proof of present-day failure. |

### S03 — source-segment matrix (manufacturer manual EH029M259)

PDF page numbers are one-based and printed pages are distinct. Rendered pages 55 and 56 inspected; other rows rely on extracted text. No manual bytes or images copied into Git.

| Segment | Printed / PDF page | Verified observation | Engineering implication | Evidence level |
|---|---|---|---|---|
| S03-A01 | 46 / 48 | [Memory resources](https://yaesu.com/Files/4CB43DCB-1018-01AF-FA59D5B2EDAF2F37/VX-8DR_DE_OM_USA_EXP_EU_ENG_EH029M259.pdf#page=48): 900 standard slots; 99 skip memories; 11 home channels; 50 PMS pairs; 24 banks with up to 100 entries each. | P06/P07: standard memory range 1–900 only; reserve nonstandard classes. Reject bank 25 and member 101. | Extracted text; screenshot unavailable. |
| S03-A02 | 47 / 49 | [Memory storage](https://yaesu.com/Files/4CB43DCB-1018-01AF-FA59D5B2EDAF2F37/VX-8DR_DE_OM_USA_EXP_EU_ENG_EH029M259.pdf#page=49): frequency, tone, repeater offset and power can be stored. | P07: represent separate typed fields; do not silently infer tone or offset. | Extracted text. |
| S03-A03 | 48 / 50 | [Odd splits](https://yaesu.com/Files/4CB43DCB-1018-01AF-FA59D5B2EDAF2F37/VX-8DR_DE_OM_USA_EXP_EU_ENG_EH029M259.pdf#page=50): independent transmit and receive frequencies supported. | P07: distinguish absolute TX frequency from relative offset, corroborates C08. | Extracted text. |
| S03-A04 | 53 / 55 | [Bank assignment](https://yaesu.com/Files/4CB43DCB-1018-01AF-FA59D5B2EDAF2F37/VX-8DR_DE_OM_USA_EXP_EU_ENG_EH029M259.pdf#page=55): a standard channel can belong to several banks; PMS channels excluded. | P07: many-to-many membership, not duplicated channel records; reject PMS membership. | Text and rendered page inspected. |
| S03-A05 | 54 / 56 | [Bank naming and removal](https://yaesu.com/Files/4CB43DCB-1018-01AF-FA59D5B2EDAF2F37/VX-8DR_DE_OM_USA_EXP_EU_ENG_EH029M259.pdf#page=56): names up to 16 characters; bank membership can be removed separately. | P07: reject overlength names and test removal without deleting the underlying memory; actual charset and byte encoding require fixture validation. | Text and rendered page inspected. |
| S03-A06 | 135 / 137 | [Cloning](https://yaesu.com/Files/4CB43DCB-1018-01AF-FA59D5B2EDAF2F37/VX-8DR_DE_OM_USA_EXP_EU_ENG_EH029M259.pdf#page=137): CT-134 connects MIC/SP jacks for radio-to-radio cloning; recipient readiness precedes source transfer; DR-to-DE disallowed. | P03/P04: distinguish clone cable from USB programming cable, model lock, explicit receive readiness, cable/battery troubleshooting. | Extracted text; screenshot unavailable. |
| S03-A07 | 151 / 153 | [Memory protection and scan settings](https://yaesu.com/Files/4CB43DCB-1018-01AF-FA59D5B2EDAF2F37/VX-8DR_DE_OM_USA_EXP_EU_ENG_EH029M259.pdf#page=153): menu items 54–56 describe write protection, scan selection and storage selection. | P07/P08: retain scan flags, do not change global protection automatically; keypad protection is not proven to inhibit cloning. | Extracted text. |

### Reconciliation and pending gates

- Manufacturer memory classes reconcile with C06/C07 of [protocol research](vx8dr_protocol.md); the commercial description of roughly 1000 memories must not expand the standard editor beyond 900 slots.
- S13–S16 distinguish vendor-supported software/cable combinations from general-purpose serial access. RPC-Y8R-UF remains the existing candidate. USB-59 is not established as an interchangeable native-application cable; do not alter FTDI EEPROM or connect 5 V signaling.
- Source-level review only. No controlled host communication, physical pinout, serial framing, radio readback or write-protection behavior established.
- Colt45 guide: targeted search did not establish an attributable VX-8DR source; do not add an unverified URL.
- Local manual archive and SHA-256 remain pending. Preserve the official URL and edition; redistribution permission has not been established.
- Acceptance: five distinct new source IDs and seven unique source segments, each linked to an engineering consequence. No code or radio settings modified.
