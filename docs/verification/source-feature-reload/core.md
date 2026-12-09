# Bounded source features — core qualification

9 December 2026. This is additive to the unchanged-visible-line comparison;
frozen OCS projection profiles are unchanged. See
[the contract](../../design/source-feature-comparison.md) and
[the implementation plan](../../superpowers/plans/2026-12-08-source-feature-reload.md).

Executed through the shared Windows runner, existing target, compiler1:

- `cargo test --workspace --locked`: exit0, confirmed Job drain.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: exit0,
  confirmed Job drain.
- `cargo fmt --all -- --check`: exit0.
- Nine focused core correspondence tests and five real IFC feature-producer
  tests pass within that workspace gate. Normal explicit research/local-file
  probes remain ignored; no skipped probe is claimed as executed.

The independent whole-change review found that product placement alone missed
profile/solid rotations. Real 90/180 degree representation-rotation and parallel
frame tests first failed, then passed after the producer certified the applicable
strict product, solid and profile frames. Unsupported representations continue
to project but do not acquire this optional proof. No source geometry is repaired
to obtain a certificate.

The corresponding final-baseline OCS IO tests passed31 cases, with two explicit
probes ignored. This is consumer contract evidence, not a desktop/web application
acceptance claim. The actual native application, immutable dependency pin and
interactive review remain separate gates; the user's next review is desktop
first. OCS draft4380 remains unpublished for these local changes until acceptance.
