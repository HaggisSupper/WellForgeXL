# WellForge BHA v12 shadow validation

The v11.1 workbook remains authoritative. Preserve the original XLSX. No worksheet is deleted or replaced. This branch adds the sweep-v12 subcommand to the existing wellforge-bha binary. It leaves the released static and modal commands in place.

## Verification

The Windows Actions job builds the locked Rust workspace on a hosted runner, tests the static and CLI crates and invokes the built executable on the synthetic fixture. Require passing jobs and inspect report.json and cases.tsv before using the artifact. A commit or a test definition alone is insufficient.

For a local Windows Excel check, save the workbook containing Sweep Codex. Extract the complete hosted artifact. Supply the SHA256 independently verified against the accepted build. Use PowerShell 7 with the actual local paths:

    ./v12/Install-Shadow.ps1 -Workbook $BaselinePath -Engine ./engine/target/release/wellforge-bha.exe -EngineSha256 $VerifiedDigest

The script requires Excel desktop, trusted VBA import access and a macro policy permitting the module. It does not modify security settings. It writes a separate XLSM directory, checks the initial batch, rejects negative WOB, verifies the previous table survived, reruns, saves and reopens. Treat a directory without acceptance.json as incomplete. Retain the original. The per-run request, reference, table and report remain in a unique local temporary directory. Archive successful evidence before cleanup. RunSweepV12 performs subsequent comparisons. Hash verification binds the engine to the digest supplied at installation, not to a publisher certificate.

## Numerical scope

This mode accepts the v11.1 200 ft clamp-local mesh and bore in ft and klbf. Do not feed SI values to this versioned compatibility boundary. The Excel bridge exports data, with no engineering equations. The shared geometry uses Long Coarse Grid and Long Fine Grid columns D,E,G,H,I,J,K,L,M,T,AA,AB. Each element has end position, length, hole ID, OD, EI, two rest curvatures, two loads, constraint radius and two bore center coordinates. The bore array contains 2,001 XY/radius records from Sweep Geometry Z11:AB2011. The orthonormal frame is axial, high-side and right. WOB A, B and C map to H21, B4, H22. Limits are gap in inches, force in lbf, mesh difference in inches, angle in degrees, bit support in lbf and minimum pivot.

Reuse the parent beam elastic and compressive matrices. Remove the two clamp degrees of freedom in each plane. Rotate the rest moment, retain external load direction, solve with nalgebra Cholesky and enforce disk constraints using 180 scaled dual updates. Evaluate Hermite profiles, combine sample and node clearance, integrate the bit arc and fit a signed circle through three surface points. The geometric result has no formation calibration. Free and penalized systems must be positive definite. This compatibility mode retains fixed legacy iterations, static loading and eight rotations per WOB. It does not qualify shared mesh generation, the physical gauge, dynamic contact or a denser sweep.

## Data contract

    wellforge-bha.exe sweep-v12 --input input.json --reference reference.json --output report.json --table cases.tsv

Use fresh output paths. The CLI returns exit code 2 on error. The separate oracle never enters the solution algorithm. Each of 24 rows is ordered by load then 0 through 315 degrees in 45 degree steps. For the synthetic fixture there are 439 scalars per case. The absolute comparison limit is 1e-6 per native scalar unit. This is a regression criterion separate from the workbook convergence controls.

1. Mesh difference (in), angle (deg), coarse and fine minimum clearance (in), primal gap (in), force residual (lbf), coarse and fine bit support (lbf), arc X/Y (in), DLS, signed build and turn (deg/100 ft).
2. Fine X/Y and coarse X/Y in ft at 50, 100, 150 and 200 ft.
3. For each mesh, coarse first, append X/Y displacements in ft then X/Y slopes for every free node, followed by that mesh's normal reactions in lbf.

The TSV contains ordinal, WOB, rotation and the first 13 numerical fields. The JSON report includes all compared fields and SHA256 bindings for input, reference and TSV. Excel stages all rows before committing B62:G85. H62:H85 is a live subset check. Changes elsewhere require a fresh full run. The Codex snapshot is independent JavaScript evidence only.

Retirement requires a verified Windows build, all 24 cases, integration and failure recovery on a disposable copy, independent geometry validation and review of all dependent charts. No retirement is automated.
