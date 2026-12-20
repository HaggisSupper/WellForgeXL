# BHA v12 • 200 ft synthetic reference • 2026-12-20

[Hosted build 50696783042](https://github.com/HaggisSupper/WellForgeXL/actions/runs/50696783042) passed both jobs at [48f3f79](https://github.com/HaggisSupper/WellForgeXL/commit/48f3f79e25e5ea328e44b59ae768ac8d949c963c). [Windows artifact](https://github.com/HaggisSupper/WellForgeXL/actions/runs/50696783042/artifacts/17394124328). [Contract and installer](BHA_V12.md).

The compiled Windows EXE matched 24/24 cases and 10,536/10,536 scalar references at an absolute threshold of 1e-6 per native unit. Both runs use identical exported mesh geometry and bore samples. This tests numerical reproduction only. Keep the worksheet solver until desktop Excel integration and recovery are demonstrated. The hosted run parsed the installer and checked case order. It did not execute the VBA module.

- ZIP SHA256 `1a92078ef3bf4d9229eb1636a5e2807be2bf4a195f789ccedd618b7c919a8a3a`
- EXE SHA256 `571995e1860c031d0be12c8c9b9fbd9c4df683d2ee5dbc2057670ba0ca786d73`
- TSV SHA256 `13a8a7c3d4e85759f86115faaddf84aa2ea558b7f7cc850e6e6aea4617366c10`
- The negative tests cover a changed final reaction, missing case, tight force threshold, invalid element and reversed stations.
- Maximum absolute difference across the 439 outputs in each row is reported in the unit of the governing field. Reaction and DLS columns report absolute errors.

| Case | WOB klbf | Arc X in | Arc Y in | DLS °/100 ft | DLS error | Maximum reaction error lbf | Maximum error | Checks passed |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| A TF 000 | 0.25 | -0.0222242 | -0.0081792 | 5.1721915 | 1.0383e-12 | 1.0702e-8 | 1.0702e-8 | 439 |
| A TF 045 | 0.25 | -0.0276530 | 0.0050306 | 5.1771524 | 9.0150e-13 | 1.0705e-8 | 1.0705e-8 | 439 |
| A TF 090 | 0.25 | -0.0406877 | 0.0105264 | 5.1984154 | 9.1482e-14 | 1.0730e-8 | 1.0730e-8 | 439 |
| A TF 135 | 0.25 | -0.0536994 | 0.0050917 | 5.2235632 | 6.4659e-13 | 1.0765e-8 | 1.0765e-8 | 439 |
| A TF 180 | 0.25 | -0.0590645 | -0.0080822 | 5.2378477 | 1.0116e-12 | 1.0778e-8 | 1.0778e-8 | 439 |
| A TF 225 | 0.25 | -0.0536346 | -0.0212804 | 5.2328643 | 8.6509e-13 | 1.0776e-8 | 1.0776e-8 | 439 |
| A TF 270 | 0.25 | -0.0405909 | -0.0267791 | 5.2115473 | 3.0731e-13 | 1.0748e-8 | 1.0748e-8 | 439 |
| A TF 315 | 0.25 | -0.0275803 | -0.0213559 | 5.1864216 | 4.3521e-13 | 1.0716e-8 | 1.0716e-8 | 439 |
| TF 000 | 0.50 | -0.0214685 | -0.0080582 | 5.1700508 | 3.4710e-12 | 1.5514e-8 | 1.5514e-8 | 439 |
| TF 045 | 0.50 | -0.0269255 | 0.0052607 | 5.1752599 | 2.7978e-12 | 1.5507e-8 | 1.5507e-8 | 439 |
| TF 090 | 0.50 | -0.0400007 | 0.0108091 | 5.1976396 | 2.2826e-13 | 1.5503e-8 | 1.5503e-8 | 439 |
| TF 135 | 0.50 | -0.0530460 | 0.0053418 | 5.2242021 | 1.9567e-12 | 1.5496e-8 | 1.5496e-8 | 439 |
| TF 180 | 0.50 | -0.0584173 | -0.0079250 | 5.2393274 | 2.8724e-12 | 1.5489e-8 | 1.5489e-8 | 439 |
| TF 225 | 0.50 | -0.0529584 | -0.0212240 | 5.2340479 | 2.5970e-12 | 1.5494e-8 | 1.5494e-8 | 439 |
| TF 270 | 0.50 | -0.0398680 | -0.0267774 | 5.2114990 | 1.0214e-12 | 1.5494e-8 | 1.5494e-8 | 439 |
| TF 315 | 0.50 | -0.0268245 | -0.0213300 | 5.1850059 | 1.6218e-12 | 1.5502e-8 | 1.5502e-8 | 439 |
| C TF 000 | 0.75 | -0.0207425 | -0.0079504 | 5.1679478 | 4.6594e-12 | 1.9596e-8 | 1.9596e-8 | 439 |
| C TF 045 | 0.75 | -0.0262302 | 0.0055046 | 5.1733840 | 3.3662e-12 | 1.9569e-8 | 1.9569e-8 | 439 |
| C TF 090 | 0.75 | -0.0393389 | 0.0111193 | 5.1968302 | 7.3452e-13 | 1.9411e-8 | 1.9411e-8 | 439 |
| C TF 135 | 0.75 | -0.0524100 | 0.0056136 | 5.2248108 | 2.6761e-12 | 1.9281e-8 | 1.9281e-8 | 439 |
| C TF 180 | 0.75 | -0.0577813 | -0.0077645 | 5.2408005 | 2.6654e-12 | 1.9232e-8 | 1.9232e-8 | 439 |
| C TF 225 | 0.75 | -0.0522900 | -0.0211853 | 5.2352152 | 2.7747e-12 | 1.9248e-8 | 1.9248e-8 | 439 |
| C TF 270 | 0.75 | -0.0391544 | -0.0268085 | 5.2114118 | 2.0961e-12 | 1.9342e-8 | 1.9342e-8 | 439 |
| C TF 315 | 0.75 | -0.0260869 | -0.0213369 | 5.1835775 | 1.2612e-12 | 1.9485e-8 | 1.9485e-8 | 439 |
