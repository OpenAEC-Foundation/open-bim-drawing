# Contour surface/depth probe — producer measurements

IFClite30.0.0; geometric support, not causal overlay provenance. Positive depth is away from the view. Original scene and recovered view coordinates are separate. Tests use epsilonUV0.1mm and epsilonDepth0.01mm. This packet/report stage does not by itself qualify actual core visibility. Single timings include catalogue/recovery and are indicative, not a speedup benchmark.

| Case | Input | Mode | Helper | Source triangles / helper triangles | Lifted spans / alternatives | Unresolved intervals | Max UV residual m | Independent depth error m | Membership certificate | Work pairs / depth pairs | Indicative ms |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [ramp](ramp.svg) | "IFCliteContours" | "WholeObject" | "Contours" | 2 / 2 | 4 / 4 | 0 | 0.0 | 0.0 | true | 8 / 0 | 0.5205000000000001 |
| [crossing](crossing.svg) | "IFCliteContours" | "WholeObject" | "Contours" | 4 / 4 | 6 / 8 | 0 | 0.0 | 0.0 | true | 16 / 4 | 0.4861 |
| [occluder](occluder.svg) | "IFCliteContours" | "WholeObject" | "Contours" | 4 / 4 | 6 / 8 | 0 | 0.0 | 0.0 | true | 16 / 4 | 0.6377 |
| self-occluder | "IFCliteContours" | "WholeObject" | "Contours" | 4 / 4 | 6 / 8 | 0 | 0.0 | 0.0 | true | 16 / 4 | 0.5386 |
| subpixel-occluder | "IFCliteContours" | "WholeObject" | "Contours" | 4 / 4 | 6 / 8 | 0 | 0.0 | 0.0 | true | 16 / 4 | 0.4758 |
| tied-surfaces | "IFCliteContours" | "WholeObject" | "Contours" | 4 / 4 | 4 / 8 | 0 | 0.0 | 0.0 | true | 16 / 4 | 0.7066 |
| stacked-surfaces | "IFCliteContours" | "WholeObject" | "Contours" | 4 / 4 | 4 / 8 | 0 | 0.0 | 0.0 | true | 16 / 4 | 0.5588000000000001 |
| [horizontal-cylinder-24](horizontal-cylinder-24.svg) | "IFCliteContours" | "WholeObject" | "Contours" | 92 / 92 | 26 / 141 | 0 | 1.3438650559921133e-15 | 5.2261996064117966e-8 | true | 368 / 4626 | 6.6778 |
| [ring-hole](ring-hole.svg) | "IFCliteContours" | "WholeObject" | "Contours" | 8 / 8 | 8 / 8 | 0 | 0.0 | 0.0 | true | 64 / 0 | 0.7441 |
| real-1mm-gap | "IFCliteContours" | "WholeObject" | "Contours" | 4 / 4 | 8 / 8 | 0 | 0.0 | 0.0 | true | 32 / 0 | 0.5344 |
| roof-interior-ridge | "IFCliteContours" | "WholeObject" | "Contours" | 4 / 4 | 6 / 6 | 0 | 0.0 | 0.0 | true | 16 / 2 | 0.4185 |
| ramp-clipped | "IFCliteContours" | "ClippedShell" | "Contours" | 2 / 3 | 5 / 5 | 0 | 0.0 | 0.0 | true | 8 / 1 | 0.4061 |
| [box-whole-band](box-whole-band.svg) | "IFCliteContours" | "WholeObject" | "Contours" | 12 / 12 | 12 / 16 | 0 | 0.0 | 0.0 | true | 48 / 24 | 0.8893 |
| [box-clipped-no-caps](box-clipped-no-caps.svg) | "IFCliteContours" | "ClippedShell" | "Empty" | 12 / 16 | 0 / 0 | 0 | null | null | null | 0 / 0 | 0.4093 |
| coplanar-contact | "IFCliteContours" | "WholeObject" | "Contours" | 2 / 2 | 4 / 4 | 0 | 0.0 | 0.0 | true | 8 / 0 | 0.44089999999999996 |
| [edge-on-control](edge-on-control.svg) | "DirectLiftingControl" | "WholeObject" | "Empty" | 1 / 1 | 1 / 1 | 0 | 0.0 | 0.0 | true | 1 / 0 | 0.20359999999999998 |
| near-edge-on-control | "DirectLiftingControl" | "WholeObject" | "Empty" | 1 / 1 | 0 / 0 | 1 | null | null | null | 1 / 0 | 0.21489999999999998 |
| mm-rebased | "IFCliteContours" | "WholeObject" | "Contours" | 2 / 2 | 4 / 4 | 0 | 0.0 | 0.0 | true | 8 / 0 | 0.42979999999999996 |
| repeated-placements | "IFCliteContours" | "WholeObject" | "Contours" | 4 / 4 | 8 / 8 | 0 | 0.0 | 0.0 | true | 32 / 0 | 0.6003000000000001 |
| equal-id-two-sources | "IFCliteContours" | "WholeObject" | "Contours" | 2 / 2 | 4 / 4 | 0 | 0.0 | 0.0 | true | 8 / 0 | 0.36450000000000005 |
| [ifc-placed-walls-40](ifc-placed-walls-40.svg) | "IFCliteContours" | "WholeObject" | "Contours" | 12 / 12 | 4 / 16 | 0 | 0.0 | 0.0 | true | 48 / 24 | 0.9356 |
| ifc-placed-walls-41 | "IFCliteContours" | "WholeObject" | "Contours" | 12 / 12 | 4 / 16 | 0 | 0.0 | 0.0 | true | 48 / 24 | 0.9375 |
| ifc-millimetre-walls-40 | "IFCliteContours" | "WholeObject" | "Contours" | 12 / 12 | 4 / 16 | 0 | 0.0 | 0.0 | true | 48 / 24 | 0.8874 |
| ifc-wall-with-opening-41 | "IFCliteContours" | "WholeObject" | "Contours" | 28 / 28 | 8 / 32 | 0 | 5.551115123125783e-16 | 0.0 | true | 112 / 144 | 1.7195 |

## Interpretation

Support alternatives and unresolved reasons are retained per interval in the corresponding JSON packets. DirectLiftingControl rows exercise isolated edge-on mathematics separately; helper Empty remains NoContour. Whole-object contour support in a band does not prove complete band contours; clipped shells can lose all projected area without caps. No source deletion, persistent identity, material join or public backend change is inferred. The source-fidelity fields compare existing IFC dimensions independently: accurate lifting of an already distorted mesh does not repair IFC preparation (#19).
