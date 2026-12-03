# CSG warnings in the OCS evaluation viewer

User approved continuing with visible warnings on 2 December 2026. Execute inline.
Keep ordinary load_ifc strict; add explicit Reject/Warn CSG policy on a separate
loader entry point, preserve invalid units/input/buffer rejection, capture policy
in preparation revision, retain returned meshes and affected-object diagnostics.
OCS opt-in preview selects Warn; default OCS stays unchanged. Present a short
localized warning before generation and preserve details in command history/logs.
Reserve status space while loading so warning does not hide the generate button.

1. Observe failing reader policy/context/real SampleHouse tests, implement and
   run reader tests/Clippy/WASM library check via shared runner.
2. Test/install adapter and localized bounded UI status area; verify native
   warning layout/ready action and existing reader/CAD/XREF invariants.
3. One fresh final review before actual viewer rebuild. Do not copy user's IFC
   into repo. Preserve current dist and server until replacement qualifies.
4. Cold OCS WASM build with honest16GiB peak estimate (prior full-tree measured
   12.37GiB commit, with25%+256MiB margin), existing target/profiles/tools/hooks,
   stage dist-warnings/app. Test hidden browser warning+actual SampleHouse drawing.
5. Record results/current source and runtime paths; preserve caches for active
   qualification. No broad cache cleanup, production default switch or publishing.

App workdir banner is resolved. Thread metadata now points to the project-local
worktree. The obsolete compatibility junction was verified and removed without
touching the real source worktree.

Qualification update, 3 December: validate the actual delivered WASM target with
its full build and hidden-browser SampleHouse load/warning/generation. Avoid an
additional cold full native UI graph solely for duplicate simulator validation.
Native UI simulator/CAD adapter tests remain OPEN (authored, unexecuted); no
production/native integration claim. Reader tests, external SampleHouse
projection and Clippy remain required. Chat cwd is now confirmed project-local;
the obsolete compatibility junction was safely removed after target checks.
