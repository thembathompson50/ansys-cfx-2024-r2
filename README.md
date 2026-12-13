<h1 align="center">Ansys Cfx 2024 R2 - CFD Simulation Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-06b6d4?style=flat" alt="Release v1.0"></p>
​
<p align="center"><i>Ansys Cfx 2024 R2 - CFD solver, turbomachinery, multiphase flow, conjugate heat transfer</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ansys Cfx 2024 R2 on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Install Guide for Windows 10/11</h2>

<p align="center">
  <a href="https://thembathompson50.github.io/ansys-cfx-2024-r2/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* Ansys Cfx 2024 R2 is a CFD solver built for turbomachinery and multiphase flow studies.
* On day one you load a case, set boundary conditions, and define the fluid domain.
* Press Start and the solver runs steady or transient iterations, then writes result files you can post-process.

## First 3 clicks
​
1. Click **File > New Case** and choose a blank or template case to open the CFX-Pre editor.
2. In the outline tree, right-click **Boundary > Insert Boundary** and assign inlet, outlet, and wall conditions.
3. Click the **Define Run** button on the solver toolbar, confirm the definition file, and press **Start Run**.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| Ctrl+N | New case |
| Ctrl+O | Open case |
| Ctrl+S | Save case |
| Ctrl+P | Print current view |
| F5 | Refresh outline tree |
| F9 | Start solver run |
| Ctrl+Shift+B | Insert boundary condition |
| Ctrl+Shift+D | Insert domain |
| Ctrl+G | Generate mesh preview |
| F1 | Open context help |

## Next steps

* **Mesh refinement** - Import a finer mesh and check y-plus values before your next run.
* **Transient setup** - Switch a steady case to transient and set time steps and total time.
* **Post-processing** - Load results into CFD-Post and build contours, vectors, and streamlines.

## FAQ

### Can I run a rotating machinery case without rebuilding geometry?

Yes. Assign a rotating domain in CFX-Pre and set the rotational axis and speed, and the solver handles the rotating frame.
​
### Where does the solver write its output files?

By default results land in the run directory you set in Define Run, with .res files holding the converged fields.

### Can I pause a solver run and resume later?

Yes. Use the solver interrupt to stop a run cleanly, then restart from the last backup .res file.
​
## Notes

Ansys and CFX are trademarks of Ansys, Inc. This page is an independent quick-start reference and is not affiliated with or endorsed by Ansys, Inc.

<!-- m:2321fa644b -->

