# Project-local worktrees, 2 December 2026

The user explicitly requested project-local source worktrees. Current paths:

- Implementation: `C:/Users/bjorn/Documents/OpenAEC/Open BIM Drawing/.worktrees/first-floor-plan`, branch `codex/ocs-projection-preview`.
- OCS evaluation checkout: `.worktrees/first-floor-plan-consumers/ocs` under the same main repository.
- Suite reference checkout: `.worktrees/first-floor-plan-consumers/suite`.

The existing worktree was relocated with `git worktree move`; it was not replaced
with a fresh checkout. All three original HEADs, dirty statuses and 17 unique files
matched exactly before the intentional dependency-path update. Consumer source
changes and source pins remain intact. Both old source roots under `.codex` are
absent. Historical verification records keep their original paths as evidence.
The current paths in this record supersede the old retention report's location
and process references. Shared Codex tools and metadata retain their system paths;
only project source was moved.

The main checkout remains on its original design branch, with two small local
commits adding `.worktrees` ignore and the location preference in AGENTS.md.
No merge, push or new implementation checkout was created. Task worktree branch
and unique materials remain for review; other tasks' checkouts were untouched.
The chat attachment now points to the project-local worktree, and its stale
Codex-path attachment was removed without archiving/deleting source.

The own diagnostic request finished normally with confirmed Job drain before
moving source; no queue cancellation or peer process stop was needed. Existing
compiler output moved with the source, without making another cache copy.
The native core cache is retained for this active SampleHouse investigation and
subsequent regression work. The original broad OCS/Suite gates remain OPEN;
OCS compiler cache was already cold after the previously reported cleanup error.
Suite reference cache moved with its checkout and remains available.

The two optional OCS path dependencies now point into the new source location.
The finished viewer bundle was moved intact and served from the new consumer
path. No viewer rebuild was needed. Viewer URL remains
<http://127.0.0.1:8792/app/?embed=1>; current server details are recorded separately.

## SampleHouse diagnosis remains a separate behavior decision

The supplied IFC bytes hash to
`92dac2705dde3663a3f29a8faa21c3f7931efcae144ccf046bfff46509ff861d`.
No copy of the user's IFC file was added to this repository. A native backend
probe reproduces 219 meshes, 25132 triangles, one CSG failure and one affected
product, with no refused inputs or degenerate-triangle drops. Failure category:
`KernelError`, wall STEP #2327, GlobalId `3cUkl32yn9qRSPvBJVyWy4`. IFClite still
returns a mesh for that wall (236 vertices, 193 triangles). The aggregate report
identifies the host and category but does not prove that its returned geometry
represents the intended boolean operation correctly.

The immediate whole-file rejection is the explicitly agreed strict admission
rule in `bim-drawing-ifc::load::validate_backend`, not the 2D projection step.
That rule remains unchanged. Allowing a preview with reported fallback geometry
would be an explicit behavior-policy change; retained mesh output alone does not
establish correctness. No permissive fallback or silent omission was introduced.
Probe source, output and execution receipt are retained. The supplied screenshot
was a WASM run; native counts differ by two vertices while the mesh/triangle and
failure counts agree, so no bit-identical native/WASM claim is made.
