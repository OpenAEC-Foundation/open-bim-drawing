# Retention and cleanup at handoff

2 December 2026. Runtime and selected evidence are separate from compiler caches.

## Runtime and source

- Retain `C:/Users/bjorn/.codex/worktrees/first-floor-plan-consumers/ocs/dist-prepared`
  for the active viewer, server PID 50904, port 8792. It contains complete app and
  worker files. Old server 18384 and its replaced `ocs/dist` were removed only
  after actual new-viewer qualification. No visible embedded browser was left.
- Retain this linked source worktree and `codex/ocs-projection-preview`: local
  unmerged implementation and documentation, plus its `outputs/` conversation
  explainers (untracked, untouched). Local source implementation ends at d530385;
  a later documentation-only handoff commit records runtime evidence.
- Retain original `C:/Users/bjorn/Documents/OpenAEC/Open BIM Drawing`, branch
  `docs/projection-input-design` at ea024af: original design checkout/material.
- Retain local `feat/first-floor-plan` at fba669c while original broad consumer
  qualification/integration remains OPEN. It is an ancestor reference of current
  work, not a claim that the work is merged into main.
- Retain own OCS clone on `codex/shared-projection-preview` at f50150bf4 with the
  uncommitted evaluation patch. `codex/shared-floor-plan-reference` preserves the
  same original producer pin. Installer/templates and frozen inputs capture the
  reviewable patch; no consumer commit or upstream publication is claimed.
- Retain own Suite reference clone/branch at 50bae3d and its `target/debug` for
  original still-OPEN reference qualification. No new Suite build was performed.
- Core/OCS/Suite recorded remote task refs: none beyond their tracked origin main
  refs. No fetch/remote deletion or assumption of upstream integration was made.

Other-task worktrees were audited read-only and retained: IFCCAD `.worktrees/ocs-ifc2plan`
at d550d12cc has many unique modifications; `selection-ray-xline-studio` at
a29fddd86 has modified Cargo config/lock; `xref-placement-studio` at e9eade008 is
clean but integration/PR/dependency-pin status is unverified. These are blockers
to classifying/removing them; no other owner's checkout or branch was deleted.

## Compiler output and operational correction

All cleanup steps ran as separate finite jobs through the common runner using
its chain, 3600-second admission bounds and a 0.5 GiB honest cleanup estimate.
Before each selected scope, paths were resolved inside the explicitly named own
checkout, processes/reparse points/tracked files/cachelocks were checked. Source,
new runtime, evidence and shared existing web tools were preserved.

The own core `target` was intentionally released: Cargo reported 5707 files,
2.7 GiB. No further source checks require it; selected actual receipts remain.

**The OCS cleanup was broader than intended.** `cargo clean --target
wasm32-unknown-unknown` removed the entire own OCS `target`, including native host
debug output intended for the old OPEN broad checks. Cargo reported 37894 files,
47.4 GiB; the preflight had measured only the selected WASM subtree, so that scope
measurement is not the total deletion. A following release clean removed zero
files because Cargo had already removed them. Post-check confirmed OCS `target`
absent. This was the implementer's operational mistake, explicitly reported to
the user and build/storage coordinator. It did not delete source, test evidence,
the new runtime, shared tools or any other checkout. Old broad OCS checks remain
OPEN and will need a cold build. No unnecessary cache rebuild was launched.

The replaced old web bundle was separately removed (35 files, 492401163 logical
bytes). Temporary wasm-bindgen output had already disappeared with Cargo's wider
clean. Final new runtime assets still returned HTTP 200. Root and OCS target
absence was verified; Suite debug cache remains. Recorded free C: space rose from
about 333.98 to 381.32 GiB across cleanup; this is an observed volume delta with
possible other activity, not an isolated deletion-size measurement.

Do not treat Cargo's `--target` clean option as a guaranteed filesystem-subtree
boundary in future cleanup. Use exact verified artifact paths when preserving
host caches is required. The cleanup chain is completed, not a future scheduled
operation. Its receipts and scope records are retained with this report.
`implementation-progress.txt` and `performed-cleanup-script.txt` preserve the complete historical plan ledger and exact performed cleanup script as inert evidence. The script documents the Cargo cleanup mistake; it is not a reusable maintenance recommendation. These two files were the entire temporary plan workspace; the approved design and plan remain separately versioned under docs/superpowers.
