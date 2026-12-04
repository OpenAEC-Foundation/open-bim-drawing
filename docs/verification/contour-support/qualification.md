# Contour support probe qualification record

## Executed gates

All compiling commands used the existing target/profile/cache through the shared
Windows runner, wait 3600, compiler jobs 1, honest explicit 4 GiB estimate. Rustc
1.98.0 (`88d9e12ae`), Cargo 1.98.0 (`797e8a9bc`), Windows MSVC host. These are
ordinary coordinated checks, not isolated performance benchmarks.

| Check | Result | Receipt request |
| --- | --- | --- |
| `cargo test --workspace --locked` | 149 passed, 4 ignored | `006b7cdf30b74efe8d5b1bd5781cbdfa` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 | `c91a0b9898cf408d83354bc7a881059f` |
| Frozen IFC producer, explicit ignored test | 1 passed | `4cd12935ccdc4e6190c22c08b695298f` |
| Frozen actual core consumer, explicit ignored test | 1 passed | `780d3bdb64c340a09090e0360b1d2e2b` |
| Python integrity verifier tests | 10 passed | lightweight, no compilation |
| `cargo fmt --all -- --check`; `git diff --check` | passed | lightweight |
| Freeze/packet checks and final acceptance | 24 cases accepted | [accepted.json](evidence/accepted.json) |
| Committed Git-blob freeze + 24 packet hashes | exact match | checked against manifest SHA256 |

Each heavy receipt records admission, exit 0 and confirmed Job drain. The initial
sandbox-denied workspace attempt did not run and is not included as a successful
gate. Prototype runs A/B predate final review corrections and are not the final evidence.
Run C froze source at `1c53a3c8361904e08ae0580c7360d1775db1d6ad` before producing
or consuming anything. Subsequent documentation and byte-preservation changes
did not change those frozen inputs. Strict Clippy and workspace gates tested
those same source bytes before the frozen handoff.

Runner-reported peak commit was about 0.039 GiB for the producer, 0.254 GiB for
the consumer, 1.120 GiB for the workspace check and 0.307 GiB for Clippy. These
small warm runs do not establish cold-build estimates or a performance speedup.
The separately recorded workspace peak working set was about 1.416 GiB; commit
and resident working set are different measurements.

## Development and acceptance corrections

Catalogue and support recovery assertions were first run against incomplete
implementations and observed failing. The named invariants cover scope/dedup,
placement and clipped-parent barycentrics; variable-depth ramps and interior
nearest switches; ties, retessellation, exact/near edge-on handling; real gaps,
rebasing, mixed groups, limits and cap-less shells. Packet/actual visibility
controls then exercised original scene coordinates, self/other occluders and
depth certificates. See the committed tests rather than treating line counts
as geometric truth.

Three additional acceptance defects were reproduced and corrected:

- Dropping all certified candidates could look like empty work. The core now
  requires exact candidate/span handoff; `missing_certified_candidates_cannot_be_accepted_as_empty`
  fails before the correction and passes after it.
- Required visibility could be skipped while the integrity wrapper still
  accepted the run. Fixture-authored expected helper/recovery classes and
  required consumer status now reject unexpected `NotAttempted` results.
- Per-candidate tolerance could become arbitrarily permissive under subdivision.
  `subdivision_cannot_relax_visibility_acceptance` demonstrates that a missing
  0.5 m shadow split into 200 pieces still fails the contour-edge boundary-band
  comparison. Candidate splits no longer buy extra geometric error budget.

Separately, Git's global JSON line-ending rule normalized the archived freeze
bytes, breaking its hash after checkout. A Git-blob hash check reproduced this;
scoped `-text` attributes preserve exact evidence bytes and all archive hashes
now match. This was an artifact correction, not a new geometric run.

## Review and decisions

One fresh read-only whole-branch review covered `83f3fe7..6d96f1e`. Its six
Important findings were reproduced and corrected in one fix pass, followed by
the full green suite, strict Clippy and a fresh frozen producer/consumer run C:

| Review finding | Verified correction |
| --- | --- |
| Rounded nearby front plane displaced exact support by 2 m | Measured nonzero-conversion regression in both orderings; corrected nearest versus a competing depth is unresolved |
| Partial recovery removed its own expected domain | Full nominal-edge interval union required; independent hole/gap rings checked even if a whole ring disappears |
| Results lacked actual input-byte and roster binding | Fixed roster frozen before production; each evaluated packet's exact UTF-8 bytes retained and SHA256-checked at acceptance; manifest/result versions and each row's run ID checked |
| Empty/refused work claimed zero error and valid certificate | Unmeasured certificate/UV error are null; authored failure and uncertainty classes enforced |
| Revision, duplicate declarations or tied supports could be omitted | Exact source revision, complete applicable declaration sets and complete tied-nearest sets required |
| Subpixel flag bypassed unrelated visibility failure | Exception requires an actually subpixel occluder in the original fixture scene; the ordinary boundary comparison must still pass for RasterLimit |

Rust regressions were observed failing before the fix. Python's new packet,
roster, hole, failure, row/schema and subpixel guards also failed as assertions
before passing. No second reviewer or production change was introduced. The
IFC fixture-scope clarification was treated as important documentation accuracy:
these four adapted object fixtures do not test sibling occluders from full IFCs.

Deferred minor: the private packet field `prepared_footprint_area` currently
measures **helper ring area**. Its 1.0 m² value is reproducible; separate #10/#19
prepared-geometry measurements establish the source distortion. Renaming that
field is deferred; it must not be read as a new independent mesh-area measurement.

Decisions made during execution:

- Exact edge-on lifting controls remain distinct from real helper contours:
  the helper returns Empty there, so the successful isolated mathematics does
  not count as end-to-end generation. Cost: this probe establishes no usable
  contour route for those inputs.
- Expected recovery/status classes are authored with each fixture rather than
  inferred from observed output. Cost: a new fixture needs an explicit reviewed
  expectation; unexpected missing work fails qualification rather than being
  silently accepted.

The reviewer explicitly set aside these workstreams; those boundaries stand:

- Production backend/profile selection and OCS/Suite rollout need a separate
  production design. Cost: this task delivers no application feature rollout.
- Persistent correspondence and causal overlay provenance need additional
  information. Cost: geometric support here cannot establish either property.
- Caps, IFC preparation repair and replacing raster visibility are separate
  changes; only their observed limitations are assessed here. Cost: the recorded
  cap-less, source-precision and subpixel limitations remain in production.
- Performance, arbitrary frames and unrestricted model sizes exceed this probe.
  Cost: measurements do not establish scalability or general section support.

## Sources, worktrees, pins and cleanup audit

The root checkout is on `main`, initially `83f3fe7`, matching remote main before
this integration. The historical root `docs/projection-input-design` branch was
previously removed after its unique-content/policy audit; the older #10 record's
root retention entry describes that earlier state, not the current checkout.
Own task branch is `contour-support-probe`; no remote task branch was created.
It is removed after verified fast-forward integration and push. The retained
task worktree contains unique untracked `outputs/` explainers and remains this
chat's working directory; do not force-remove it. Its existing `target/` remains
for the next focused kernel qualification; no new cache/profile variants exist.

The OCS checkout at `.worktrees/first-floor-plan-consumers/ocs` is clean at
`0e7faabcd4aad019db0a32d39609c2e0933908ff`, branch `codex/use-open-bim-drawing`.
Upstream [PR #4146](https://github.com/HakanSeven12/OpenCADStudio/pull/4146)
is still open/unmerged. The user explicitly allowed that existing branch name
until merge. Its core and IFC dependencies pin
`ebd7900cfc43a042a75a3447d309b2c12f3a895a`, verified reachable from main.
The local `codex/shared-projection-preview` at `b81c9602d` retains the qualified
prototype runtime/source; this is not browser qualification of the new probe.

The Suite checkout at `.worktrees/first-floor-plan-consumers/suite` remains at
`50bae3d24f4df55fe47ed739ac4cf4d2c826fa96`, branch
`codex/shared-floor-plan-reference`, with unique uncommitted `src/drawing.rs`
and `src/drawing/`. Preserve these; the user wants to wait for the next more
modular Suite release before integration builds. No OCS or Suite build or pin
change is part of this probe.

Known other tasks' fork refs in `BjornFidder/OpenCADStudio`, re-read during this
task, are retained pending their owners' active-work/unique-material/pin audit
and the explicit other-task deletion authorization required by AGENTS.md:

| Ref | Commit | Known status / blocker |
| --- | --- | --- |
| `plotting-scale-pdf` | `8be4b35f8de51c8674a66cab371ce1e63c75f49a` | PR #3245 previously verified merged; owner-use qualification missing |
| `shared-file-sources` | `e9eade00844ea4d4a2d689e7558856afe2a84ac9` | PR #3967 previously verified merged; related peer work/use not qualified for deletion here |
| `shared-mline-ocs` | `1d3c1da70cd790b1fab4306243cb0d854c225191` | PR #2957 previously verified merged; owner-use qualification missing |
| `instance-clips` | `337b202586a735a8e5d214ba0735c8d6b14987b1` | other task; integration, working checkout and unique/pinned material not qualified here |

No other task's worktree, branch, cache or runtime is removed. The plan's own
temporary renderer, PNGs, briefs and ledger are deleted only after their useful
decisions and selected evidence are preserved in this record and the review is
resolved. Compiler logs are not committed; bounded run JSON/SVG/receipts are.

## Integration record

Source and final evidence were fast-forward integrated in root `main` and pushed
as `38937ae457b160e3e2402ea766ace8a23da314fb`; `ls-remote` confirmed that exact
remote main. This final record changes documentation only; the verified source
bytes are reused, with no new consumer or compiler configuration.

Issues #2, #8, #11, #12 and #19 were updated with immutable report links and
case-specific findings, then read back; all remain open. Completed #10 remains
the first experiment's record. Own task commits are reachable from main and no
consumer pins this disposable branch. The final cleanup detaches the retained
worktree and deletes only `contour-support-probe`; unique explainers, consumer
sources/pins and the existing core cache for the next #2/#12 contour-candidate
qualification are retained. The final run C and receipts remain bounded local
verification evidence; superseded run A/B payloads and this plan's renderer/
temporary workspace are removed after the exact-path check.
