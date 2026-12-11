# Programming memories and using banks

[Return to the practical user guide](../README.md) | [Computer setup and backup](HOST_SETUP.md)

This chapter covers standard memory operation on the VX-8DR. Use the radio's own verified backup as the starting point for computer programming. The procedures are documented by the manufacturer; physical testing in this project remains pending.

## 1. Understand a memory record

| Field | What to enter or verify |
| --- | --- |
| Location | Existing or genuinely unused standard slot, 1–900 |
| Name | Short recognizable label, up to 16 supported characters |
| Frequency | Receive frequency, in MHz in CHIRP |
| Mode | Appropriate AM, FM or supported narrowband mode for the service |
| Duplex | Simplex, positive/negative offset or independent transmit frequency as appropriate |
| Offset | Magnitude in MHz for +/-; absolute transmit frequency for split |
| Tone Mode | None, Tone (TX CTCSS), TSQL (TX/RX CTCSS), or DTCS where supported |
| Tone / ToneSql | CTCSS frequency in Hz, in the field used by the selected tone mode |
| DTCS Code | Digital squelch code; verify polarity and supported settings |
| Tuning Step | Correct channel spacing, not an arbitrary rounding of frequency |
| Skip | Normal scanning, skip or preferential selection as supported |
| Bank | One or more groups referencing the same stored memory |

Source: [CHIRP memory editor columns](https://chirpmyradio.com/projects/chirp/wiki/memoryeditorcolumns), and the [VX-8DR protocol notes](../research/vx8dr_protocol.md). CHIRP's general field documentation includes options that may not be available on every model. In particular, a blank duplex field is simplex, not a transmit inhibit. Do not assume that selecting an off setting in software establishes hardware transmit inhibition.

## 2. Store and recall a memory using the keypad

After obtaining a backup, select VFO mode with **V/M** and tune the required receive frequency. Establish the appropriate mode, offset and tone settings before saving. Hold **FW** for about half a second, use **DIAL** within five seconds to select a known unused slot, then tap **FW** to save. The hold duration can be changed in Set Mode item 36; confirm the configured value if the radio behaves differently.

For recall, enter memory mode with **V/M** and turn **DIAL** to the saved channel. A brief **FW** press followed by turning the dial provides faster channel stepping. To label the memory, use Set Mode item 53 (MEMORY NAME); consult the manual for character entry and saving. Item 35 (Extended Menu) can hide that setting. If a save shows PROTECT, review item 54 (MEMORY PROTECT) before deliberately changing any protection setting.

Manual: printed pp. 47–50, 148, 151; see also [forum evidence H21](../research/ham_forums.md).

## 3. Program a working image in CHIRP

**Operator-confirmed workflow (2026-12-11):** CHIRP handles radio transfer. Use the existing downloaded VX-8DR image, not a new blank image. Preserve the original [uploaded CSV](../profiles/radio_exports/VX-8DR-20261210_radio_export_memories.csv) and edit the same working filename from the [master channel register](../profiles/local_channel_master.csv). Its custom 15-column header is not the standard CHIRP generic CSV header. If the existing exporter/importer accepts the file, use that established path; otherwise apply only the validated field changes to the corresponding slots in CHIRP's radio-specific memory grid. Do not import the research master directly. CHIRP cannot upload CSV directly: it uploads the model-specific image. See [CHIRP CSV HowTo](https://chirpmyradio.com/projects/chirp/wiki/CSV_HowTo) and [Beginners Guide](https://chirpmyradio.com/projects/chirp/wiki/Beginners_Guide). No new programmer is required.

1. Open the verified original DR image and save a separate working copy.
2. Review occupied and masked slots before choosing the destination. Do not overwrite a hidden memory.
3. Enter or edit only the intended channel fields. CHIRP uses MHz for frequencies and offsets; the repository profile uses integer Hz. Divide Hz by 1,000,000. CTCSS tenths-of-Hz values must be divided by 10.
4. Review the working copy's bank editor and check the intended membership. A CSV alone is not a reliable record of banks or all device settings.
5. Save the working image and compare channel data, membership and unrelated settings with the original. Keep the original untouched.
6. Follow the existing [write acceptance gates](ROADMAP.md) before uploading. Readback is required after an authorized write.

Example conversion from the research profile: 146520000 Hz becomes 146.520000 MHz; a zero offset with documented simplex operation is distinct from an unknown or blank offset. These conversions illustrate data entry, not authorization to transmit.

## 4. Organize and recall memory banks

A bank is a group of references to stored channels, not a separate copy of each channel. The same standard memory can appear in multiple banks. The radio supports 24 banks, with up to 100 entries per bank. PMS limit memories cannot be assigned to banks.

For manual assignment, recall the intended standard memory, hold FW, select the bank number with DIAL (bank selections precede slot 1), then follow the assignment procedure on printed p. 53 of the manual. Confirm that the channel appears in the intended bank.

To browse an existing bank:

- In memory recall mode (MR), tap **BAND** (SC-MB/DN BAND) to activate bank mode.
- Tap **FW**, then **BAND**; use **DIAL** to choose the desired bank, then confirm with **BAND**.
- Turn **DIAL** to browse that bank. Tap **BAND** to return to normal memory recall without deleting memberships.

Use Set Mode item 8 (BANK NAME) to rename a bank. For removal, select the channel inside the intended bank, then follow the removal procedure on printed p. 54. Do not confuse that operation with masking or overwriting a memory. Confirm the slot is still available in normal MR and in any other assigned bank.

Manual: printed pp. 52–55. H09/H10 in the [forum register](../research/ham_forums.md) document historical bank activation problems; verify actual recall rather than assuming a populated list is active.

## 5. Configure scanning

In MR mode, hold **BAND** and turn the dial to select the scan mode, then release BAND. Use **V/M** to cancel a normal memory scan rather than PTT during non-transmitting checks.

| Selection | Purpose |
| --- | --- |
| ALL CHANNEL | General memory scan |
| TAG1 / TAG2 | Match the first one or two label characters of the starting channel |
| BAND | Channels on the starting channel's operating band |
| PMS-X | Scan within a programmed frequency-limit pair |
| Memory bank / linked banks | Scan a selected group or configured linked groups; see manual p. 67 |

Set Mode item 55 (MEMORY SKIP) controls scan eligibility: OFF for normal participation, SKIP to omit a memory from routine scanning, ONLY for preferential scanning. Skipped memories remain available for direct recall. A scan can fail when its selected set has no eligible channels. Keep continuous-carrier weather broadcasts in dedicated groups or mark them for exclusion from routine scans. The manufacturer also provides factory weather and marine memories; check these before adding duplicates.

Manual: printed pp. 56–57, 64–67 and 151. For bank link setup, preferential scan and special memory modes, follow the complete manual; the controls are not identical to general memory scan.

## 6. Plan a local channel list offline

Use the [South Shore profile](../profiles/README.md) as a candidate list. It is not a CHIRP import file.

| Review step | Acceptance |
| --- | --- |
| Standard memory location | Map candidate IDs to confirmed available slots in the actual backup |
| Repeater information | Verify current frequency, offset/split, tone type and mode with the repeater operator or directory |
| Receive-only services | Establish permitted receive operation and independently verify transmit restrictions; no transmit testing in this workflow |
| Scan organization | Separate routine local, weather, marine and aviation groups; avoid continuous carriers in mixed scans |
| Membership | Confirm all IDs refer to existing banks and each bank stays within capacity |
| Export | Do not export incomplete records or unresolved transmit configurations as a hardware-ready image |

### Profile observations (static review, 2026-12-07)

- 31 candidate records: 17 marked documented and 14 operator-pending.
- 13 receive-only candidate rows; the label expresses policy rather than a validated hardware inhibit.
- 12 amateur candidate rows have no offset value; retain them as unresolved rather than interpreting them as simplex.
- WX BOSTON and WX HYANNIS are assigned to both PRIORITY and NOAA WX; review scan eligibility before programming a routine priority bank.
- Unused bank definitions are reserved groups, not active scan lists.

No frequency, bank assignment or verification status has been changed during this review.

## Source and verification notes

- [Yaesu VX-8DR/DE operating manual, EH029M259](https://yaesu.com/Files/4CB43DCB-1018-01AF-FA59D5B2EDAF2F37/VX-8DR_DE_OM_USA_EXP_EU_ENG_EH029M259.pdf) (S03). [Same-edition mirror](https://rigreference.com/storage/manuals/yaesu/VX-8DR_DE_OM_USA_EXP_EU_ENG_EH029M259.pdf--5f3ae9052a7712.68177861.pdf): printed pp. 47, 54 and 64 inspected as rendered pages; printed p. 53 screenshot failed, extracted text and indexed key descriptions used for recall. Printed page numbers are two less than one-based PDF pages. Other manual details draw on the existing source register and indexed excerpts.
- [CHIRP column reference](https://chirpmyradio.com/projects/chirp/wiki/memoryeditorcolumns) and [revision 24](https://chirpmyradio.com/projects/chirp/wiki/MemoryEditorColumns/24/annotate) distinguish frequency, offset, split, tone and skip fields.
- [Technical source register](../research/sources.md), [community reports](../research/ham_forums.md) and [bench checklist](BENCH.md) retain limitations and regression cases.

No radio operation, software installation, profile export, image upload or physical verification was performed for this documentation pass.
