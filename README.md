# Yaesu VX-8DR — Practical User Guide

A practical guide to setting up, programming, backing up and organizing memories on the Yaesu VX-8DR handheld transceiver using macOS or Arch Linux. Start with CHIRP and a compatible USB cable. Native Rust programming tools in this repository are under development.

## Start here

| Task | Instructions |
| --- | --- |
| Learn the radio controls and memory functions | [VX-8DR operating manual (Yaesu)](https://yaesu.com/Files/4CB43DCB-1018-01AF-FA59D5B2EDAF2F37/VX-8DR_DE_OM_USA_EXP_EU_ENG_EH029M259.pdf) |
| Connect the radio to a computer | [Hardware and host setup](docs/HOST_SETUP.md) |
| Install programming software | [CHIRP downloads](https://chirpmyradio.com/projects/chirp/wiki/Download) |
| Back up and verify the radio | [Connection and bench checklist](docs/BENCH.md) |
| Program memories, banks and scans | [Memory programming guide](docs/MEMORY_PROGRAMMING.md) |
| Organize local frequencies | [Channel profiles](profiles/README.md) |
| Diagnose programming and memory problems | [Troubleshooting and owner reports](research/ham_forums.md) |

## 1. Equipment

| Required item | Description |
| --- | --- |
| Radio | Yaesu VX-8DR; verify the model label and regional variant |
| Programming cable | [RPC-Y8R-UF](https://shop.valley-ent.com/yaesu-usb-ftdi-radio-programming-cable-vx-8r-and-vx-8dr.html), FTDI USB-to-serial cable specified for the VX-8R/DR |
| Computer | macOS Big Sur or later, or a compatible Arch Linux system |
| Software | Maintained CHIRP release with VX-8DR support |
| Power | Adequately charged radio battery |
| USB adapter | Data-capable USB-C adapter if required by the computer |

The programming cable connects to the threaded seven-pin MIC/SP accessory connector on top of the radio. Do not substitute a generic 3.5 mm, 5 V TTL or RS-232 cable. The CT-134 is a radio-to-radio cloning cable, not the USB programming cable. Cable selection is documented; physical compatibility has not yet been verified by this project.

## 2. Install CHIRP

[Download CHIRP](https://chirpmyradio.com/projects/chirp/wiki/Download) and check the [supported radio list](https://chirpmyradio.com/projects/chirp/wiki/Supported_Radios).

- **macOS:** Install the appropriate maintained macOS build. Consult the [FTDI VCP driver guidance](https://ftdichip.com/drivers/vcp-drivers/) only if the serial port does not appear.
- **Arch Linux:** Follow the [CHIRP Linux installation guide](https://chirpmyradio.com/projects/chirp/wiki/ChirpOnLinux). Use the official AppImage for the host architecture where available; do not modify system Python with sudo pip.

Connect the USB cable to the computer before connecting it to the radio. Compare available device paths before and after insertion.

**macOS**

```sh
system_profiler SPUSBDataType
ls /dev/cu.*
```

Look for a new serial port, typically `/dev/cu.usbserial-*`.

**Arch Linux**

```sh
lsusb
ls -l /dev/ttyUSB* /dev/serial/by-id/
id
```

If the device belongs to the `uucp` group and the account lacks access, follow the [host setup instructions](docs/HOST_SETUP.md). Do not run CHIRP as root or grant unrestricted device permissions.

## 3. Download and back up the radio

1. Switch the radio off and attach the programming cable.
2. Hold **FW** while switching the radio on. Confirm that the display shows **CLONE**.
3. Open CHIRP and select **Radio > Download From Radio**.
4. Select the observed serial port, **Yaesu**, and **VX-8DR**.
5. Follow the CHIRP prompt, then press **BAND** to initiate the wired memory transfer.
6. Save the unmodified image locally as `vx8dr-original.img`.
7. Repeat the download and save a second copy as `vx8dr-backup-2.img`.

Compare the files before editing:

```sh
# macOS
shasum -a 256 vx8dr-original.img vx8dr-backup-2.img

# Arch Linux
sha256sum vx8dr-original.img vx8dr-backup-2.img
```

Investigate differences before proceeding. A completed progress bar alone does not establish a valid backup. Keep the original image private and unchanged. A CHIRP CSV is not a complete radio backup.

See the manufacturer's cloning procedure (printed page 135), the [CHIRP beginner guide](https://chirpmyradio.com/projects/chirp/wiki/Beginners_Guide) and the [host setup guide](docs/HOST_SETUP.md).

## 4. Organize memory channels

| Memory feature | VX-8DR capacity |
| --- | ---: |
| Standard memories | 900 |
| Memory banks | 24 |
| Entries per bank | 100 |
| Channel and bank names | Up to 16 characters |
| Programmable memory scan | 50 pairs |

A standard channel can belong to several banks. Removing a bank membership does not delete the underlying memory. Masking a memory is distinct from erasing it; channel 1 cannot be masked. See the operating manual, printed pages 46–54.

Edit a working copy of the downloaded image. Check each channel's receive frequency, mode, duplex or split, offset, tone settings, label, scan/skip state and bank membership. Do not infer missing repeater parameters. Keep continuously transmitting weather channels out of routine mixed scans.

See the [memory programming and scanning guide](docs/MEMORY_PROGRAMMING.md) for keypad operation, CHIRP field definitions, bank recall and profile review.

### Channel profiles

The [Massachusetts South Shore profile](profiles/README.md) contains source-tracked candidate frequencies and bank definitions for offline review:

- [Candidate memories](profiles/ma_south_shore.csv)
- [Bank definitions](profiles/banks.csv)

These are research datasets, not directly importable CHIRP files or validated upload-ready images. Verify repeater information, operating permissions and receive-only behavior before use. Transmit only within applicable licensing and frequency restrictions.

## 5. Verify changes before programming

- Preserve the two original backups and work only on a separate copy.
- Compare edited channels against the original and verify bank membership, scan flags and unrelated settings.
- Use the correct VX-8DR model and regional image.
- Do not upload until the [bench checklist](docs/BENCH.md) and [write-safety requirements](docs/ROADMAP.md) have been satisfied.

For an authorized, validated upload, the manufacturer documents **MODE** in clone mode to place the radio in **WAIT**. Follow CHIRP's **Upload To Radio** prompts. Read the radio back after programming and verify the intended change. Do not transmit RF during programming tests.

This project has not yet completed physical memory download, upload or readback testing.

## 6. Troubleshooting

| Symptom | Check |
| --- | --- |
| No serial port appears | USB data connection, FTDI driver, direct USB port and cable identity |
| Permission denied on Arch | Device ownership and account group membership |
| Radio does not respond | Correct model and port, charged battery, seated connector, CLONE display and receive-before-BAND sequence |
| Transfer finishes but image is incomplete | Stop; preserve existing backup and investigate transfer length and integrity |
| Banks are not selectable | Membership, bank activation and selected receive side |
| Scan fails or stops repeatedly | Skip flags, empty selections and continuously active channels |
| Memory Name menu is missing | Review Extended Menu item 35 and Memory Name item 53 in the manual |

Do not factory-reset the radio or reprogram the cable to troubleshoot a failed connection. Consult the [community evidence register](research/ham_forums.md) for historical reports, fixes and limitations.

## 7. Native programming tools

The Rust prototype provides candidate serial-port enumeration, an offline image validator and a simulated receiver. It does not implement physical serial communication or radio uploads.

With a Rust toolchain installed, run from the repository root:

```sh
cargo test
cargo run -- ports
```

Port enumeration does not open a device or prove radio connectivity. Compilation, test execution and physical acceptance on macOS and Arch remain unverified. CHIRP is the independent reference programmer, not a runtime dependency.

## Reference and development documentation

| Resource | Contents |
| --- | --- |
| [Technical sources](research/sources.md) | Manufacturer documents, software and hardware references |
| [Forum research](research/ham_forums.md) | Owner experiences, programming issues and regression cases |
| [VX-8DR protocol](research/vx8dr_protocol.md) | Source-linked clone format and integrity checks |
| [Architecture](docs/ARCHITECTURE.md) | Native programmer design |
| [Development roadmap](docs/ROADMAP.md) | Implementation and acceptance gates |
| [Evidence register](docs/EVIDENCE.md) | Verified results and remaining limitations |
| [Engineering instructions](AGENTS.md) | Repository development requirements |

Scope: memory programming, backup, channel lists and troubleshooting for the VX-8DR. Firmware flashing, transmit restriction bypass, APRS configuration and other VX-8 variants are excluded.
