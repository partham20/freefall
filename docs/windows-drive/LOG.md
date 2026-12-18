# Work log (Windows Drive mode)

Times IST.

## 2026-12-18
- 11:40 Found upstream at github.com/walidboulanouar/freefall, v0.3.0 (MIT). Made private copy partham20/freefall (main = upstream 6557f21), branch `windows-drive`.
- 11:40 Finding: the Windows client already has real click/type code (SendInput drive backend, UI Automation background backend, Esc-twice hooks). What blocks it: the runner refuses `--mode drive` (no consent flow), drive_consent is never sent, and the Start menu launcher runs every task in dry-run. Background mode already works in 0.3.0 via `--mode background --private APP`.
- 11:50 Design by Fable: DESIGN.md. Decisions: consent per run, typed `drive` or `--drive-consent`, never saved, `--yes` never grants it; Linux keeps refusing; no brain change; add `--display N`; DPI-awareness check; launcher mode picker; no change to keys.rs mapping (checked correct).
- 11:51 Step 3 done (Opus): `consent::drive` (typed `drive` or `--drive-consent`, never saved, `--yes` no part), `runner::parse_args_for` + `Caps { drive }` (`parse_args` still refuses drive: Linux unchanged), `--drive-consent` (usage error without `--mode drive`), `RunHooks.drive_consent` (a Drive run without it fails before connecting; it alone sets `drive_consent` in session.create), USAGE, TODO(drive) comment now says condition 1 met, 2 open. Deviation: added `consent::drive_terminal(flag, notice)` instead of making `ask_terminal` `pub(crate)`: the Windows crate needs the terminal ask and `pub(crate)` cannot cross crates. Tests: core lib 65 pass; whole workspace `cargo test` pass; clippy `-D warnings` host and windows target clean.
