# Progress

Done: steps 1-9; PR #4 merged (cea386c); PR #5 merged (015605e): CI keeps the tested MSI as a download.
Round 2 (DESIGN-2.md, PLAN.md R1-R9) on branch windows-drive-round2: confirm box, own-terminal guard, keys from user env.
- R1 done: core ask seam (`Confirmer`, `confirm_timeout`, session asks without blocking; no confirmer set yet, behaviour unchanged).
- R2 done: `RunHooks.confirmer` (to the session) and `RunHooks.before_capture` (after consent, before the first frame); Linux and tests pass None and a no-op.
- R3 done: pure `confirm.rs` (box title and text) and `ownterm.rs` (`Own`, `ancestors`, `launch_window`, `require_not_own`); not called yet.
Next: R4 (own-terminal guard in Drive: detect, minimize, refuse, flush).
