# Executed comparison measurements

Raw coverage measures projected candidates before visibility and without cuts. Visible direct/baseline coverage includes existing cuts; helper visible coverage is contours only. Values compare independently authored line carriers, not equivalent solid operations. n/a means not measured. Depth surplus is a separate affine-fixture oracle; correct source support does not prove nearest visible depth. Timings remain indicative, not a benchmark.

| Case | Direct status | Candidates | Direct raw | Direct visible | Baseline raw | Baseline visible | Helper recovered raw | Helper visible | Depth surplus m | Depth status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| box-clipped-no-caps | Computed | 0 | 0.0 | 1.0 | 0.0 | 1.0 | 0.0 | n/a | n/a | NotMeasured |
| box-whole-band | Computed | 0 | 0.0 | 1.0 | 0.0 | 1.0 | 1.0 | 1.0 | n/a | NotMeasured |
| coplanar-contact | Computed | 4 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | n/a | NotMeasured |
| crossing | Computed | 8 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 2.0 | KnownRasterLeak |
| edge-on-control | Computed | 2 | 1.0 | 1.0 | 1.0 | 1.0 | 0.0 | n/a | 2.0 | KnownRasterLeak |
| equal-id-two-sources | Computed | 8 | 1.0 | 1.0 | 0.0 | 0.0 | 1.0 | 1.0 | n/a | NotMeasured |
| horizontal-cylinder-24 | Computed | 50 | 1.0 | 1.0 | 0.4 | 0.4 | 1.0 | 1.0 | n/a | NotMeasured |
| ifc-millimetre-walls-40 | Computed | 8 | n/a | n/a | n/a | n/a | n/a | n/a | n/a | NotMeasured |
| ifc-placed-walls-40 | Computed | 8 | n/a | n/a | n/a | n/a | n/a | n/a | n/a | NotMeasured |
| ifc-placed-walls-41 | Computed | 8 | n/a | n/a | n/a | n/a | n/a | n/a | n/a | NotMeasured |
| ifc-wall-with-opening-41 | Computed | 16 | n/a | n/a | n/a | n/a | n/a | n/a | n/a | NotMeasured |
| mm-rebased | Computed | 4 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 0.0 | WithinRecordedBias |
| near-edge-on-control | Computed | 2 | 1.0 | 1.0 | 1.0 | 1.0 | 0.0 | n/a | n/a | NotMeasured |
| occluder | Computed | 8 | 1.0 | 0.9998816287878788 | 1.0 | 0.9998816287878788 | 1.0 | 0.9998816287878788 | 2.0 | KnownRasterLeak |
| ramp | Computed | 4 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 0.0 | WithinRecordedBias |
| ramp-clipped | Computed | 3 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 0.0 | WithinRecordedBias |
| real-1mm-gap | Computed | 8 | 0.9999999701976776 | 0.9999999701976776 | 0.9999999701976776 | 0.9999999701976776 | 0.9999999701976776 | 0.9999999701976776 | n/a | NotMeasured |
| repeated-placements | Computed | 8 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | n/a | NotMeasured |
| ring-hole | Computed | 8 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | n/a | NotMeasured |
| roof-interior-ridge | Computed | 7 | 1.0 | 1.0 | 1.0 | 1.0 | 0.75 | 0.75 | n/a | NotMeasured |
| self-occluder | Computed | 8 | 1.0 | 0.9998816287878788 | 1.0 | 0.9998816287878788 | 1.0 | 0.9998816287878788 | 2.0 | KnownRasterLeak |
| stacked-surfaces | Computed | 8 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 2.0 | KnownRasterLeak |
| subpixel-occluder | Computed | 8 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 2.0 | KnownRasterLeak |
| tied-surfaces | Unsupported | n/a | n/a | n/a | 0.0 | 0.0 | 1.0 | 1.0 | n/a | NotComputed |

For tied-surfaces the direct method refuses ambiguous topology. Baseline coverage 0 and helper coverage 1 remain measured independently; refusal does not erase their outcomes. In equal-id-two-sources each object/source independently covers 100% of its expected perimeter. Helper outline-only metrics, support details, timings, boundary errors and work counts remain in the full JSON.
