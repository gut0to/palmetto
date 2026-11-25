# Palmetto

Palmetto is a private personal project to port an Xbox Series game to Windows for the owner's use. Palmetto is the project identity; its current runtime is based on XCL and retains that project's code and license history. Palmetto-specific work targets the owner's desktop hardware. The current build provides a compatibility runtime, but gameplay on the target desktop has not yet been verified.

## Target hardware

- Intel Xeon E5-2680 v4
- AMD Radeon RX 6600 with 8 GB VRAM
- 16 GB RAM

## Current state

- The release workspace build and automated test suite completed on the development notebook, which has Intel Iris Xe graphics.
- The target RX 6600 desktop has not been tested. GPU tests requiring capabilities absent from the notebook were skipped; no game data was configured or included.
- Palmetto warns when the title's requested memory budget exceeds the adapter's dedicated VRAM and limits urgent title-blocking shader compilations to two by default.
- The runtime also limits concurrent large driver pipeline builds. `XCL_HUGE_PSO_CONCURRENCY` controls the ordinary large-pipeline lane; the largest builds use a separate lane.
- The first texture-page pool `CreateHeap` failure logs the adapter's local usage, DXGI budget and available reservation, alongside pool, page and target counts. It does not change the budget or allocation policy.
- The launcher rejects explicit non-`.exe` files before preparing a run. `inspect` reports malformed import tables explicitly, and preflight warns when wave-lane support could not be queried.
- `scripts/run-desktop-16gb.ps1` starts XCL with four DXC workers and the urgent compile limit. It preserves environment overrides already set by the user.
- The descriptor-heap memory-window shader path is experimental and disabled by default. To compare it on the target desktop, set `$env:XCL_HEAP_WINDOWS = "1"` before invoking the launch script, then repeat with the variable unset and the same build and route. This path has not been validated on the RX 6600; some driver configurations fail to compile or create its window views.
- An experimental direct RDNA2-to-DXIL shader backend is included from the merged [XCL PR #1426](https://github.com/xcl-dev/xcl/pull/1426). It is disabled by default; `XCL_DIRECT_DXIL=1` opts compute and mesh compute shaders in, and `XCL_DIRECT_DXIL=all` also opts vertex and pixel shaders in. Unsupported shaders fall back to the HLSL/DXC backend. The direct route does not support the heap-window shader mode and falls back there. AMD driver failures have been reported in upstream follow-up testing; this backend has not been validated on the target RX 6600 and is not a proven performance or stability fix.
- `title_memory_mb = 6144` is only an A/B test starting point for an 8 GB GPU, not a proven fix. Lower budgets have changed the failure mode in another 8 GB report without eliminating the failure.
- The cubemap page-reuse test now compares the mapped tile identities of its own textures rather than a device-wide page count that can change when unrelated idle pages are reclaimed.

## Build and test

This repository uses the XCL Rust workspace. On Windows with the Rust MSVC toolchain, Windows SDK/DXC, and a D3D12 adapter supporting Shader Model 6.6 and mesh shaders:

```powershell
cargo build --release --workspace --jobs 4
.\scripts\test.ps1
```

Record the exact machine and report skipped GPU tests separately from tests that ran. See [PORT_STATUS.md](PORT_STATUS.md) for the last measured results and remaining validation.

## Shader and streaming diagnostics

For a local shader pack, these commands export or time one compute record without launching the game:

```powershell
xcl shaders "D:\path\to\shaders.rpf" --export-hlsl out --record-hash HEX
xcl shaders "D:\path\to\shaders.rpf" --measure-pso HEX --repeat 3
```

`XCL_PSO_TRACE=1` logs every driver pipeline compile. `XCL_HUGE_PSO_CONCURRENCY` controls the ordinary large-pipeline lane (default 1, maximum 64); very large pipelines use a separate single-build lane. These controls help measure shader stalls and memory pressure without changing the default HLSL shader backend.

`XCL_DSTORAGE_PARALLEL_DECOMPRESS=1` enables parallel CPU decompression for eligible file-backed zlib requests. It defaults to four workers with a shared 32 MiB staging budget; `XCL_DSTORAGE_WORKERS` and `XCL_DSTORAGE_MEMORY_BUDGET_MIB` adjust those limits. Request completion stays in queue order. This path is opt-in.

See [HANDOFF.md](HANDOFF.md) for the active port milestone. The previous XCL work handoff is retained as a historical note at [docs/HISTORICAL_XCL_HANDOFF_2026-11-20.md](docs/HISTORICAL_XCL_HANDOFF_2026-11-20.md).

After building, an owner can try the experimental profile with a game folder they are entitled to use:

```powershell
.\scripts\run-desktop-16gb.ps1 run "D:\path\to\game"
```

This command is not evidence that the target game runs successfully on the RX 6600.
The launcher defaults `XCL_NETWORK` to `0` for the run, matching the first-run diagnostic guidance in [HANDOFF.md](HANDOFF.md); an explicitly set nonblank value is preserved and honored.

For the optional heap-window comparison:

```powershell
$env:XCL_HEAP_WINDOWS = "1"
.\scripts\run-desktop-16gb.ps1 run "D:\path\to\game"
```

Unset `XCL_HEAP_WINDOWS` before the baseline run.

For an experimental direct shader-backend run, keep the default run as the baseline:

```powershell
$env:XCL_DIRECT_DXIL = "1" # compute and mesh compute shaders
.\scripts\run-desktop-16gb.ps1 run "D:\path\to\game"
```

Use `XCL_DIRECT_DXIL = "all"` only for a separate opt-in test that also routes vertex and pixel shaders. Unset the variable to return to the default backend. Do not combine this test with `XCL_HEAP_WINDOWS=1`; that shader route falls back to HLSL. Record crashes, device-removal codes, memory use, and shader fallback summaries (`XCL_DIRECT_DXIL_STATS=1`).

## AI-assisted work

AI-assisted: GPT-6 helped inspect the inherited runtime, implement and validate Palmetto changes, and organize this repository. The owner must validate gameplay on the target desktop.

## Source and license

Palmetto's runtime is derived from XCL, whose project code is GPL-2.0-only. Preserve all licenses, source notices, and third-party notices. XCL's BCPack decoder includes a specific author permission for the VIctory-derived component; this does not grant general permission to copy other VIctory code. See [BASE_PROJECTS.md](BASE_PROJECTS.md) for citations and [THIRD_PARTY.md](THIRD_PARTY.md) plus [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for license and attribution details.

The repository contains no game packages, game binaries, dumps, console SDK files, keys, or user game data. Use only files the owner is entitled to access; this project does not decrypt or unpack game packages.
