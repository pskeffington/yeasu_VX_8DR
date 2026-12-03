# P04-A — VX-8DR protocol research
Date: 2026-12-03. Target VX-8DR only; channel lists; macOS and Arch. Static upstream evidence, not measured hardware behavior.

## Provenance
- [vx8.py](https://github.com/kk7ds/chirp/blob/55d8fd4c0bb17fb1035292b302a5f3589b25181f/chirp/drivers/vx8.py), blob b8c7e4bfef0a14ace57ac14b17ebbfa387feb1e9.
- [yaesu_clone.py](https://github.com/kk7ds/chirp/blob/55d8fd4c0bb17fb1035292b302a5f3589b25181f/chirp/drivers/yaesu_clone.py), blob 0b93000e4f299e9548aad22300863e831e1ef444.
- Both fetched again at immutable commit 55d8fd4c0bb17fb1035292b302a5f3589b25181f; headers GPL-3.0-or-later. No upstream code copied into implementation; review license before adaptation/distribution. Protocol facts and derived arithmetic only.

## Claim register
| ID | Observation | Anchor |
|---|---|---|
| C01 | DR model signature AH29D, inherited base parameters | vx8.py L502-512, L1483 onward |
| C02 | 38400 baud; 65227-byte raw image, 10-byte header then 65217-byte body; 32-byte chunk | vx8.py L505-512 |
| C03 | Header received then ACK 0x06; body read in bounded chunks; 2 s inactivity threshold | yaesu_clone.py L24-110 |
| C04 | Echo handling exists for two-pin cables; actual FTDI behavior unresolved | yaesu_clone.py L27-70 |
| C05 | Match first five bytes and exact image length; validate checksums | yaesu_clone.py L275-286 |
| C06 | Flags 0x2C4A, records 0x328A, 900 each; 32-byte record derived from field widths | vx8.py L141-177 |
| C07 | Banks: status 0x054A, names 0x135A, membership 0x198A, 24 banks x 100 references | vx8.py L76-80, L130-140 |
| C08 | BCD frequency and offset in kHz; corrected fractional step decoding; split offset is absolute frequency | vx8.py L641-685; chirp_common.py L1858 onward |
| C09 | AUTO receive mode mapped to FM by upstream; 6.25 kHz unknown bits noted by upstream | vx8.py L641-735 |
| C10 | Additive checksums, inclusive ranges, stored at end+1 | vx8.py L623-628; yaesu_clone.py L213 onward |

## Derived record offsets (zero-based)
Record start = 0x328A + 32*(channel-1), channel 1..900. Offset 0 unknown/step flags; 1 mode/duplex/step; 2..4 packed BCD frequency; 5 power/tone mode; 6..7 charset metadata; 8..23 label; 24..26 BCD offset; 27 tone; 28 DCS; 29..31 other flags. Preserve unknown and non-channel data. Do not normalize untouched AUTO mode or fractional-step bits. Bank editing deferred: upstream also changes VFO references; requires separate allowlist and tests.

## Integrity
For inclusive byte interval [a,b], checksum = sum(bytes[a..=b]) mod 256, stored at b+1.
Ranges: 064A..06C8 ->06C9; 06CA..0748 ->0749; 074A..07C8 ->07C9; 07CA..0848 ->0849; 0000..FEC9 ->FECA. Global checksum last. Example FF+02=01 modulo 256. Not cryptographic; SHA256 for backup identity separately. Raw image length 0xFECB. Metadata-bearing CHIRP files may differ; reject until format handled.

## Implementation gates
P04 mock-only: await operator, receive exact header, reject wrong model before ACK, handle bounded partial reads, explicit echo policy (never strip arbitrary payload 0x06), body deadline and inactivity limit, reject truncation, verify checksum, no uploads. Serial framing, flow control and actual USB echo behavior require further upstream host configuration review and physical test. Test wrong ID, short header/body, timeout, cancellation, disconnect, checksum corruption, legitimate 0x06 payload, no unintended writes. ACK only permitted after header validation. P05 private bench capture remains blocked. P06 offline fixture parser can proceed independently; synthetic fixtures not hardware evidence. No firmware/APRS changes.
