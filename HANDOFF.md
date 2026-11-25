# Palmetto handoff

## Project

Palmetto is a private, personal port project for the owner's Xbox Series game installation. The current Windows runtime is derived from XCL; inherited crate and executable names still use `xcl`. Do not rename those interfaces casually because scripts, save paths, tests, and game integration depend on them.

Keep the XCL GPL-2.0-only license, all source notices, the detailed third-party inventory, and the specific BCPack permission intact. `BASE_PROJECTS.md` is only a citation list; `THIRD_PARTY.md` and `THIRD_PARTY_NOTICES.md` carry licensing and attribution details.

## Branches

- `main`: latest snapshot that passed the automated suite in the available development environment. This is not proof of gameplay on the target RX 6600.
- `develop`: active branch for the next port work.
- Keep exactly these two Palmetto branches. The `upstream` remote's `main` is only a tracking ref for XCL, not a Palmetto work branch.

## Verified state

- The runtime provides PE loading, import inspection, Xbox HLE, VFS, DirectStorage and D3D12 paths, and RDNA2 shader recompilation.
- Explicit run targets must be `.exe` files; import-table parse failures and unavailable GPU wave queries are reported instead of appearing as normal Windows binaries or verified support.
- The direct DXIL shader backend is experimental and disabled by default. Do not use it for the initial baseline.
- The latest recorded build and test results are in `PORT_STATUS.md`; they were collected on Intel Iris Xe, not the target Xeon E5-2680 v4 / RX 6600 desktop.
- The repository must not contain game packages, executable dumps, keys, console SDK files, or user game data. Use only an installation the owner is entitled to access.

## Next port milestone

Run a baseline on the target desktop with the standard HLSL/DXC route and the locally installed game. For this first diagnostic run, use `XCL_NETWORK=0`: a previous bring-up showed the title's crash reporter reaching system WinHTTP and attempting to upload a process minidump, so XCL also hooks Windows WinHTTP, WinINet, and Winsock when this setting is enabled. Loopback and local-name traffic still work. The `scripts/run-desktop-16gb.ps1` wrapper sets this value for `run` when it is unset; set it explicitly for a direct `inspect` call. Check `logs\xcl.log` for a warning if any system hooks could not be installed; do not assume every path was blocked if that warning appears. The implementation is in `crates/xcl/src/hle/netoff.rs`.

For direct `xcl.exe` commands, set the variable for both the inspect and run commands, then remove it:

```powershell
$env:XCL_NETWORK = "0"
& .\target\release\xcl.exe inspect "D:\path\to\game.exe" --json
& .\target\release\xcl.exe run "D:\path\to\game.exe"
Remove-Item Env:XCL_NETWORK
```

Keep `XCL_DIRECT_DXIL` and `XCL_HEAP_WINDOWS` unset for this baseline. Preserve `report.json`, `logs\xcl.log`, the exit code, and any D3D12 device-removal/DRED details outside the repository. The first reproducible unsupported import, API call, shader failure, or crash becomes the next code task; add a focused test before changing its implementation. Do not guess at title-specific HLE without evidence from that run.

The user confirmed the game is not installed on the RX 6600 desktop yet. No game files or target-desktop logs are available in this checkout, so gameplay is not yet validated.
