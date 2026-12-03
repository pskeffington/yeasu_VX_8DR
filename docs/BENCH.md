# VX-8DR bench checklist
Target: Yaesu VX-8DR. Cable candidate: Valley RPC-Y8R-UF, seven-pin MIC/SP to USB-A, FTDI. Vendor compatibility documented in source register; actual cable not yet tested.
1. Inspect model label and regional version; record without serial number.
2. With radio disconnected, enumerate USB before and after connecting cable. Run cargo test and cargo run -- ports.
3. Record OS version, architecture, USB VID/PID and observed path; redact serial numbers. Confirm actual cable identity by unplug/replug. No device opens in bootstrap.
4. Before attaching radio, verify exact VX-8DR manual clone instructions and cable vendor guidance; do not probe pins or apply external voltage. Radio off when attaching cable.
5. Establish read-only CHIRP baseline after protocol and bench gates; save private original image and hash. No upload until separate write gate.
Acceptance: macOS and Arch each detect same cable consistently; physical communication is separate. Record actual output in evidence register. If missing port, inspect driver and permissions, stop before radio attachment.

## Community-derived negative checks
See [forum crosswalk](../research/ham_forums.md). Distinguish absent cable, access denied and radio timeout. Test a direct USB port before hubs, inspect battery and connector, and start host receive before radio clone-out. Do not factory reset or reprogram USB chips to troubleshoot. Record actual results.
