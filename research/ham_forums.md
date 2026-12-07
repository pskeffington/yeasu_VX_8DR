# P03-A — VX-8DR community evidence review
Reviewed 2026-12-03. Scope: memory lists on macOS and Arch only. Community anecdotes are not bench validation.

| ID | Source / date | Observation | Confidence and limitation |
|---|---|---|---|
| H01 | [CHIRP users: VX-8DR won't communicate](https://lists.chirpmyradio.com/hyperkitty/list/users%40lists.chirpmyradio.com/thread/CXB6MG6QFQFJ4L2R42B44FEJSHHMLQGF/) 2017-12-28 | No response with both Prolific and Valley FTDI cables | Indexed excerpt only; full thread unavailable; resolution unknown |
| H02 | [CHIRP issue 7205](https://chirpmyradio.com/issues/7205) 2019-11-04 | RT Systems cable on Windows 10 yielded no transfer activity | Full issue inspected, description and notes 1-5; closed due to no feedback, no demonstrated repair |
| H03 | [eHam CHIRP reviews](https://www.eham.net/reviews/view-product/10078?page=5) 2012-01-22 | VX-8DR programming successful on Mac with particular USB hub | Historical single report; old Python/X11 setup not current requirement |
| H04 | [eHam VX-8DR reviews](https://www.eham.net/reviews/view-product/8761) 2015-09-19 | Computer programming preferred to keypad | User experience, not protocol evidence |
| H05 | [eHam VX-8DR reviews](https://www.eham.net/reviews/view-product/9029) 2018-11-23 | Owner reports no conventional CAT interface | Anecdote; focus on documented clone workflow |
| H06 | [CHIRP cable guide](https://www.chirpmyradio.com/projects/chirp/wiki/CableGuide) | Top screw-on multi-pin connector, 3.3 V signaling | Project documentation, not physical measurement |
| H07 | [CHIRP FAQ](https://www.chirpmyradio.com/projects/chirp/wiki/FAQ) | Host must wait before initiating older Yaesu clone download | General project guidance; verify model-specific prompts |
| H08 | [VX-8DR manual text](https://manualzz.com/doc/8774021/yaesu-vx-8dr-submersible-transceiver-operating-manual) printed p135 | Cable and battery checks after clone error; VX-8R/DR cloning incompatible | Manufacturer manual text mirror; rendered page not inspected |

## Engineering test crosswalk
- FM01-03: absent cable, inaccessible port, detected cable but no response: distinct diagnostic states. Enumerate before/after plugging directly into host; no root escalation.
- FM04: host receive readiness before operator starts clone; bounded timeout; never auto-retry writes.
- FM05: VX-8DR model lock; reject wrong model/region image.
- FM06: RPC-Y8R-UF remains candidate, not guaranteed working; actual VID/PID and serial path recorded at bench; no chip reprogramming.
- FM07-08: inspect connector and battery per manual; avoid factory reset as a diagnostic.
- FM09-10: incomplete/malformed image rejected; hash original, compare repeat read and preserve unknown bytes; no uploads until write gate.

## Next
Pin exact upstream driver revision and license, derive a model-specific transport state machine and mock tests. No firmware work, no CAT remote control, no APRS editing. Hardware gate remains blocked pending cable and host tests. Forum search was targeted, not exhaustive; no controlled Arch-specific success report established.


## P03-B — Owner feedback, programmer regressions and operating notes (2026-12-07)

Baseline main: `e2d3315d12e5c4824d3c26c0014484a514e32b294c44fbecd9239bd0fc25e08f`. Preserve H01–H08. Scope: VX-8DR channel lists on macOS/Arch. Related-model reports are explicitly labeled and do not establish hardware compatibility.

| ID | Source / date / locator | Owner or developer observation | Evidence classification and limit |
|---|---|---|---|
| H09 | [CHIRP #409](https://chirpmyradio.com/issues/409), 2013-01-08, description and notes 1–5 | Named banks with memberships were not selectable; owner had to browse 300 memories. Developer later reported successful operation on DR. | Full issue reviewed; historical defect, closed; duplicate relationship H10. |
| H10 | [CHIRP #415](https://chirpmyradio.com/issues/415), 2013-01-08, description and note 1 | Owner isolated bank creation on an uninitialized image versus previously configured banks; A/B VFO activation differed. | Full issue reviewed; proposed enable-bit explanation is not a verified layout; duplicate of H09, not independent incidence. |
| H11 | [CHIRP #1511](https://chirpmyradio.com/issues/1511), 2014-03-22, description and notes 1–3 | Clone progress reached completion despite incomplete image; DR owner reported intermittent success on Linux following a reset-associated failure. | Full issue opened; uncontrolled historical report; no Arch version or reproducible cable identified; closure does not establish a fix. |
| H12 | [CHIRP #1735](https://chirpmyradio.com/issues/1735), 2014-07-04, description, notes 19–20, 28–35, 37 | DR owners reported roughly 6 kHz operating-frequency discrepancy despite correct display; developers investigated keypad-versus-CSV images and reported a fix. | Full issue inspected; historical defect, closed; test artifacts listed but not downloaded or independently verified. |
| H13 | [CHIRP #9101](https://chirpmyradio.com/issues/9101), 2021-06-03, description, notes 2, 7, 10, 12–13 | Channel and bank views worked while settings failed; user reported FTBVX8 read/write success. Model metadata was initially suspect, but out-of-range setting values were also implicated; user confirmed temporary driver fix and patch accepted. | Full issue reviewed; settings/APRS editing excluded here; evidence supports isolation of channel parsing. |
| H14 | [CHIRP #12649](https://chirpmyradio.com/issues/12649), 2026-10-24, description and notes 4–6 | Keypad-created AUTO receive mode and off-grid split values triggered row errors, omissions and bank-editor problems. Maintainer disputed extent of bank failure; issue records fix 01b292646ecc3680445871d3c001660f1d97f577. | Indexed issue excerpt only; direct open unavailable. Actual fixture is VX-8GE, not DR; reporter asserts shared driver impact. Treat as candidate regression, not DR-confirmed. |
| H15 | [CHIRP #4883](https://chirpmyradio.com/issues/4883), 2017-06-05, description and notes 1–2 | Wrong model-specific class caused settings parsing errors on stock VX-8R; patch reported. | Indexed issue excerpt; related model R, not DR. Do not import cross-model layouts. |
| H16 | [WorldwideDX: Yaesu VX-8DR Review](https://www.worldwidedx.com/threads/yaesu-vx-8dr-review.159255/), 2013-09-09, post 1 | Owner reported programming 80 frequencies using RT Systems software/cable; favored bulk computer entry but found individual keypad storage manageable. Also reported memory tags visible in single-receive mode rather than dual-receive. | Full forum post inspected; self-report, OS and cable SKU not specified; display behavior requires manual/bench check. |
| H17 | [Reddit: Opinions on the Yaesu vx-8r](https://www.reddit.com/r/amateurradio/comments/1dtgl7y), 2024-07-02, DR owner replies | Owners describe complex front-panel menus and awkward tone/volume controls, including concerns about accessibility. | User feedback only; do not treat remembered button sequences as authoritative. |
| H18 | [Reddit: Holy CHIRP bugs, Batman!](https://www.reddit.com/r/amateurradio/comments/12980ho), 2023-04-02, original post | DR owner reports lingering effect of old programming, points to historical off-frequency bug and half-deviation handling. | Anecdote corroborates H12 symptom; no independent measurement reviewed here; half-deviation interpretation requires pinned code/manual review. |
| H19 | [Holland Amateur Radio Club: Experience with Yaesu VX-8DR?](https://k8daa.groups.io/g/k8daa/topic/harc_experience_with_yaesu/17602420), date not independently verified, indexed reply by Jared Luellen | Club member reports manual odd-split programming success after consulting manual p48 but no response in CHIRP clone mode. | Indexed excerpt only, full thread inaccessible; resolution and cable/host unknown. |
| H20 | [CHIRP FTDI OEM cable notes](https://chirpmyradio.com/projects/chirp/wiki/CableGuide_FTDI_OEM_Cables), undated, Linux section | Community documentation identifies historical RT Systems VX-8 cable VID/PID 2100:9e50 and suggests driver binding. | Indexed project documentation; historical configuration syntax not validated on modern Arch; no chip modification or module unloading authorized. |

### Regression and operator acceptance crosswalk

These are proposed acceptance cases, not executed tests.

| Case | Priority / gate | Source | Expected behavior |
|---|---|---|---|
| FM11 | Critical / P06-P09 | H12, H18 | Compare keypad-created and software-edited images; preserve unexplained bytes; require separate approved RF bench verification before transmit-enabled release. A correct display or checksum alone is insufficient. No intentional RF transmission during current programming tests. |
| FM12 | High / P07-P09 | H09, H10 | Verify new and existing bank membership, activation and A/B recall independently; no bank modification until layout and write allowlist accepted. |
| FM13 | High / P04-P05 | H11 | A 100% progress indicator must not override byte count, model and checksum validation; reject incomplete captures without replacing backup. |
| FM14 | High / P06-P07 | H13, H15 | Unsupported non-channel values and conflicting metadata must be explicitly reported; preserve bytes, never reinterpret model or edit APRS to repair channel parsing. |
| FM15 | High / P06-P07 | H14 | Exercise synthetic AUTO-mode and off-grid split records; preserve raw values and report unsupported interpretation; no silent omissions on CSV export. Block upload when ambiguous. |
| FM16 | Medium / P07-P10 | H16, H17 | Accessible keyboard-first grid, bulk channel entry, clear save/preview/commit states; distinguish memory slots from banks. Use manual for keypad sequences. |
| FM17 | High / P03-P04 | H19, H20, H01-H03 | Capture actual VID/PID, OS/kernel, device node, permissions, selected DR profile and clone state before diagnosing. No unverified persistent host changes. |
| FM18 | Medium / P07-P10 | H16, H19 | Explicit separate RX/TX/offset fields and single/dual-receive label guidance; verify display behavior locally. |

### Practical programming notes

- Start with an unchanged backup from the actual DR, not a blank synthetic image or R/GE export. Keep original bytes and metadata locally; compare repeated reads. Factory reset is not a troubleshooting prerequisite.
- CHIRP progress is transport feedback, not proof of integrity. Record byte count and checksum status separately.
- Bulk editing is a strong owner use case. Require preview, row-level errors, clear skip/tone/offset semantics and readable export reconciliation.
- Model lock and preservation of non-channel settings remain mandatory. Existing bank definitions in profiles are not proof of radio bank activation.
- H16 is a positive historical RT Systems software/cable report; H02 is a CHIRP failure with an RT Systems cable. They concern different programmer stacks and do not conflict. Neither establishes the RPC-Y8R-UF on our target hosts.
- Keep the current preference for the RPC-Y8R-UF; no cable purchase, driver configuration or EEPROM change performed.

### Evidence boundaries / next research

Twelve source records added; H09/H10 explicitly linked as duplicate reports, H14/H15 are related-model evidence. No public radio-image files copied to Git, no private identifiers harvested, no physical tests or code changes. Two community threads (H14/H19) could not be opened directly. No controlled current Arch success, exact cable SKU for H16, or verified Colt45 guide established. Next: pin the upstream #1735/#12649 fixes and compare against the existing protocol crosswalk, then catalog privacy-safe synthetic fixture requirements. Hardware and write gates remain blocked.
