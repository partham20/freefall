# Work log (Windows Drive mode)

Times IST.

## 2026-12-18
- 11:40 Found upstream at github.com/walidboulanouar/freefall, v0.3.0 (MIT). Made private copy partham20/freefall (main = upstream 6557f21), branch `windows-drive`.
- 11:40 Finding: the Windows client already has real click/type code (SendInput drive backend, UI Automation background backend, Esc-twice hooks). What blocks it: the runner refuses `--mode drive` (no consent flow), drive_consent is never sent, and the Start menu launcher runs every task in dry-run. Background mode already works in 0.3.0 via `--mode background --private APP`.
- 11:50 Design by Fable: DESIGN.md. Decisions: consent per run, typed `drive` or `--drive-consent`, never saved, `--yes` never grants it; Linux keeps refusing; no brain change; add `--display N`; DPI-awareness check; launcher mode picker; no change to keys.rs mapping (checked correct).
