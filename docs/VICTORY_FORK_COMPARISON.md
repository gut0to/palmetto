# Comparison with fxceless/victory-fork

Read-only comparison of Palmetto `develop` at `25aa15d` and the public `fxceless/victory-fork` `main` at `a803c87c48078e57b296e06e08146d7ceca44530`. The fork may advance; recheck its head before using this as a current status report.

## What “running” means there

The fork reaches and partially renders the first gameplay scene. Its README still says **not playable**: 2–4 FPS in the world, black shadowed areas because ray-traced lighting is unfinished, an occasionally missing room, and about 24 GB of memory use. The tested machine is an i7-14700KF, RTX 4070 12 GB, and 32 GB RAM. This is evidence of further title progress, but not a result for Palmetto's Xeon E5-2680 v4, RX 6600 8 GB, or 16 GB RAM. The reported memory use is a strong warning for our lower-RAM target.

Source: [fork README](https://github.com/fxceless/victory-fork/blob/main/README.md).

## Differences worth tracking

### Descriptor indices beyond the host view heap

The fork clamps shader view indices to a null descriptor at the end of its host heap and includes that limit in the shader cache identity. Its commit describes an out-of-bounds view index that caused a device loss on an AMD RX 7900 XT, and a GPU hang on NVIDIA.

Palmetto asks D3D12 `OPTIONS19` for the host limit and caps its shared descriptor heap at `1 << 21` in [`console_heap.rs`](../crates/xcl/src/hle/d3d12x/console_heap.rs#L96). The shader path indexes `ResourceDescriptorHeap` from translated T# values in [`emit.rs`](../crates/xcl/src/gpu/recomp/emit.rs#L2293), but the local tree has no matching shader-side clamp or view-limit component in the pipeline-cache key. The heap allocator also logs when its shared heap fills and says later slots are not visible to shaders. Treat the null-slot clamp as a **high-priority correctness audit**, not a confirmed RX 6600 failure: reproduce the descriptor-index path and reserve a valid typed null slot before implementing a clamp.

**Update (25/11/2026):** `develop` now implements an independently written clamp. The shared heap is capped at `recomp::VIEW_LIMIT` (1 000 000, the shader-visible heap size every D3D12 device takes), typed null SRVs/UAVs follow the memory windows' raw UAVs, and every translated image access indexes `ResourceDescriptorHeap` through `recomp::view_index`, which names the null view of the access's kind when the T# index (or the UAV's, index + 1) is at or past the limit. The limit is a constant, so translations and their cache keys stay device-independent. Sampler indices are clamped to the 2048-entry shader-visible sampler heap, whose console heaps are padded to that size, and the experimental direct-DXIL backend applies the same view and sampler clamps. This is still not a confirmed RX 6600 failure; the `XCL_TRACE_FRAME` census reports such indices when they occur.

Source: [fork descriptor-clamp commit](https://github.com/fxceless/victory-fork/commit/31714deb2d70bb7c5a963658ad0faed0368526c6).

### Texture data that changes after its first upload

The fork periodically fingerprints a texture selected by index after upload at 4, 12, 40, 120, and 400 frames, then uploads it again if sampled memory changed. Its latest commit says this fixed intermittent black skin and hair caused by streaming data arriving after the first look. The fingerprint samples 48 KiB, so changes elsewhere can still be missed.

Palmetto already watches CPU-written pages, refreshes placed textures before command-list submission, and hashes their full contents to skip unchanged uploads in [`title_textures.rs`](../crates/xcl/src/hle/d3d12x/title_textures.rs#L657). I found no timer-based recheck. This is not automatically a missing fix: Palmetto's dirty-page path may already catch the same writes. Add periodic sampling only if a target run proves texture contents change without a dirty-page or mapping notification.

Source: [fork texture-recheck commit](https://github.com/fxceless/victory-fork/commit/a803c87c48078e57b296e06e08146d7ceca44530).

### Shader and rendering work

The fork reports title-specific fixes for meshlet culling, per-lane descriptor selection, descriptor exhaustion, shader-written texture readback, materials and effects, and ray-tracing shader translation. It says 59 of 64 trace programs translate, but the ray-traced lighting still does not work. These reports identify areas to inspect after a Palmetto run; they do not establish that the same bug exists in XCL's different runtime and shader backend.

Some lower-level instruction work is already present in Palmetto, including `v_permlane16/x16` in [`lower/wave.rs`](../crates/xcl/src/gpu/recomp/lower/wave.rs#L344) and `v_cvt_f32_f64` tests in [`lower.rs`](../crates/xcl/src/gpu/recomp/lower.rs#L3051). A headline feature in the fork is not sufficient evidence that Palmetto lacks it.

### Performance and memory

The fork adds a relay worker for GPU submissions, controls for late pipeline waits and prewarming, title-buffer copy/in-place modes, and shader cleanup passes. It reports roughly 43% fewer translated host instructions and about 20 ms/frame saved on its RTX 4070, while its current gameplay result remains 2–4 FPS and about 24 GB RAM.

Palmetto already has asynchronous/lazy PSO creation and `XCL_PSO_WAIT_MS`, parallel DirectStorage decompression, DXIL cleanup, and experimental `XCL_HEAP_WINDOWS`. Those are related but not equivalent to the fork's queue relay or title-buffer modes. Its measurements should not be treated as a performance prediction for the RX 6600 / 16 GB target.

Sources: [pipeline-wait commit](https://github.com/fxceless/victory-fork/commit/d279e69ae999aedfd3d463b0c45c8fd125c1ad7b), [shader cleanup commit](https://github.com/fxceless/victory-fork/commit/6a2d9f99c9e6c58a83bc768f3e94b416ac5b198c).

## License and integration boundary

The fork identifies itself as VIctory-derived and GPL-3.0-or-later. Palmetto's workspace is GPL-2.0-only, and [`AGENTS.md`](../AGENTS.md) records only a specific VIctory-derived BCPack permission. Do not merge, cherry-pick, or copy code from this fork into Palmetto. Use its reported behavior as a lead; any implementation here must be independently designed and checked against Palmetto's license and test coverage.

## Next evidence to collect

When the title is installed on the RX 6600, first capture the standard HLSL/DXC baseline and `report.json`/`logs/xcl.log`. Prioritize checking descriptor indices against the actual host heap cap and capturing the first invalid index or device-removal details. Then compare texture contents before and after streaming if the same texture corruption appears. Do not enable the fork's performance switches together; the current report does not show they fit the 16 GB target.
