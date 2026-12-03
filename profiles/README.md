# VX-8DR channel profile — Massachusetts South Shore
P07-A research dataset, not an upload-ready radio image or CHIRP CSV. 31 unique candidate memories. All transmit authorization is unresolved; receive_only is a software policy field, not proof of radio-level TX inhibit. No binary writes or export for hardware until model-specific inhibit behavior is established; never bypass transmit limits. Amateur licensing and local coordination apply. Blank offsets mean unknown, never simplex by default. Repeater status and offsets require operator verification. Emergency nets are not guaranteed monitored. Use 911 or appropriate distress equipment for urgent emergencies.
Sources checked 2026-12-03:
- S1 https://www.arrl.org/band-plan (6m primary FM simplex, 2m and UHF calling, 223.4–223.52 simplex range)
- S2 https://navcen.uscg.gov/us-vhf-channel-information (marine channels 06, 13, 16, 1022)
- S3 https://www.faa.gov/air_traffic/publications/media/atpb_feb_2023.pdf (indexed text, February 2023, guard frequencies; rendered page not inspected)
- S4 https://www.weather.gov/box/nwr and https://www.weather.gov/marine/wxradio (seven frequencies, local transmitter names)
- S5 https://ema.arrl.org/races/races-frequencies-and-sectors/
- S6 https://ema.arrl.org/public-service/skywarn/
- S7 https://www.repeaterbook.com/repeaters/location_search.php?loc=Plymouth&state_id=25&type=county
- S8 https://www.repeaterbook.com/repeaters/details.php?ID=3304&state_id=25 (updated 2025-07-01)
- S9 https://www.repeaterbook.com/repeaters/location_search.php?loc=Plymouth&state_id=25&type=city
- Operational protocol: https://ema.arrl.org/ma-emergency-frequency-protocol-2/
No claim of live signal reception. 243 MHz AM compatibility requires model bench check. Weather broadcasts should be excluded from normal mixed scanning to avoid continuous carrier capture; use dedicated weather mode or bank. Factory weather/marine memories may make duplicate entries unnecessary. No automatic fallback transmissions.
Schema: integer Hz; CTCSS in tenths of Hz; signed offset; semicolon-separated bank and source IDs; verification documented or operator_pending. No independent hardware acceptance. Target scan banks <=25 routine entries where practical; hard cap 100 per bank, 900 standard memories. Deduplicate by full channel semantics (same frequency can have different tones/duplex); retain source IDs and bank membership. Bank changes require VFO-reference codec validation.
