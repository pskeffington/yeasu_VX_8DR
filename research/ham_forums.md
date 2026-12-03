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
