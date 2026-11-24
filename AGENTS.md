# Palmetto agent instructions

Palmetto is a private personal game-port project built on the XCL runtime. Palmetto is the project identity; inherited runtime crates and executables may retain upstream names until a compatible rename is planned. The project overview is in `README.md`, measured state is in `PORT_STATUS.md`, base-project citations are in `BASE_PROJECTS.md`, and complete provenance notices are in `THIRD_PARTY.md` and `THIRD_PARTY_NOTICES.md`.

The inherited `CONTRIBUTING.md` describes XCL's upstream PR process. Apply its relevant code-quality, test, and provenance requirements here; follow its upstream-specific review and reporting steps only when the user asks to contribute back to XCL.

## Branches

- `main` is the latest snapshot whose build and automated tests passed in the available development environment; this does not validate gameplay on the target desktop.
- `develop` is the active work branch and starts from the latest `main` snapshot.
- Keep exactly these two Palmetto branches, `main` and `develop`. The `upstream` remote's tracking branches are not Palmetto branches. Use short-lived local branches only when required and remove them after integration.

## Build and validation

This Windows-only Rust workspace requires the MSVC Rust toolchain, Windows SDK/DXC, and a D3D12 GPU supporting Shader Model 6.6 and mesh shaders.

```powershell
cargo build --release --workspace --jobs 4
.\scripts\test.ps1
```

- Report exact commands and counts. Distinguish tests that ran from GPU tests skipped for missing hardware capabilities.
- The development notebook exposes Intel Iris Xe. Never report its results as validation on the target Xeon E5-2680 v4 / RX 6600 desktop.
- Game-data tests require user-owned local files through `XCL_SAMPLE_*`; do not include those files in the repository.
- Do not run `cargo fmt` on the crate; this tree is not rustfmt-clean. Format only lines that need changing.

## Provenance and scope

- Preserve `LICENSE`, `THIRD_PARTY.md`, `THIRD_PARTY_NOTICES.md`, source-file provenance comments, and generated-file notices.
- The VIctory-derived BCPack decoder is covered by a specific author permission recorded in `THIRD_PARTY.md`; that permission does not cover other VIctory code. Verify permission and license compatibility before copying or linking any additional code.
- Generated tables must be changed through their generator in `scripts/`, then regenerated.
- Never commit game data, game dumps, console SDK headers or binaries, keys, or DRM-circumvention code.
- Do not publish branches, pull requests, issues, reviews, or comments unless the user explicitly asks.
