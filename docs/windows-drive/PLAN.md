# Windows Drive mode: plan

Goal: Freefall on Windows actually clicks and types (Drive mode), with typed consent per run.
Design: [DESIGN.md](DESIGN.md). Branch: `windows-drive` in partham20/freefall (private copy of walidboulanouar/freefall v0.3.0, MIT).

## Steps
- [x] 1. Private copy of upstream v0.3.0, branch `windows-drive`
- [x] 2. Design (DESIGN.md)
- [x] 3. Core: `consent::drive`, `parse_args_for` + `Caps`, `--drive-consent`, `RunHooks.drive_consent`, config plumbing, USAGE, TODO comment
- [ ] 4. Core: `--display N` for full screen, session display rotation for any scope
- [ ] 5. Windows: drive gate in `main` before brain start, unowned-brain message, disclosure names display, DPI-awareness check in `win::init`
- [ ] 6. Launcher `freefall.cmd`: mode picker (dry-run / background / drive), `%SystemRoot%\System32\timeout.exe` with ping fallback, `--seconds 300` for acting modes
- [ ] 7. Tests: runner, consent, session_fake, launcher pytest; gates `make test-windows`, `make check-windows`, clippy `-D warnings`, `make test-clients`
- [ ] 8. Docs: clients/windows/README.md "Drive mode (experimental)", clients/README.md modes, release-notes Unreleased entry
- [ ] 9. PR into `main` of partham20/freefall (not upstream). No merge, no release.

## How to test on Windows (once built)
1. Build: `pwsh clients/windows/packaging/build-msi.ps1 -HostPython python`, install the MSI.
2. Safest first run: `freefall-windows --mode drive --private notepad --text "type hello"` (input stays on Notepad), type `drive` at the prompt.
3. Then full screen from the Start menu entry: type `mode`, pick 3, type `drive`.
