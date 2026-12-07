# Palmetto: status e validação

Atualizado em 24/11/2026.

## Base escolhida

Palmetto é um projeto pessoal novo de port do jogo Xbox Series para Windows. O runtime atual é baseado no XCL, que já implementa carregamento do executável, APIs Xbox, DirectStorage, D3D12 e recompilação de shaders RDNA2. A identidade e o objetivo do repositório são Palmetto, embora pacotes e binários herdados ainda usem o nome upstream `xcl`. O decoder BCPack herdado do XCL tem autorização específica do autor VIctory; isso não autoriza copiar outros componentes do VIctory. Não misture licenças nem remova avisos de proveniência.

O checkout VIctory usado na auditoria ficou fora do repositório. A licença herdada do XCL é GPL-2.0-only; a do VIctory é GPL-3.0-or-later. `THIRD_PARTY.md` registra a permissão específica para o decoder BCPack, não uma autorização geral. Consulte `BASE_PROJECTS.md` para as citações e `THIRD_PARTY.md` para o registro completo.

## Hardware-alvo

Configuração informada para o desktop:

- Intel Xeon E5-2680 v4, 14 núcleos e 28 threads, AVX2.
- AMD Radeon RX 6600, RDNA 2 e 8 GB de VRAM.
- 16 GB de RAM.

O XCL exige Windows 10/11 x64, Rust stable MSVC, Windows SDK/DXC e GPU D3D12 compatível com Shader Model 6.6 e mesh shaders. Uma issue registra teste do título com RX 6600 e 16 GB, mas a execução parou após iniciar; correções foram integradas depois. Isso mostra que a placa conseguiu executar aquele caminho, sem garantir estabilidade atual. Issues recentes mostram dois limites relevantes para esse desktop: orçamento de memória do título maior que a VRAM de 8 GB (#1337) e pressão de memória do processo durante compilação de shaders (#534). Fontes: https://github.com/ivall/xcl/issues/159, https://github.com/ivall/xcl/issues/184, https://github.com/ivall/xcl/issues/534, https://github.com/ivall/xcl/issues/1337, https://www.intel.com/content/www/us/en/products/sku/91754/intel-xeon-processor-e52680-v4-35m-cache-2-40-ghz/specifications.html, https://www.amd.com/en/products/graphics/desktops/radeon/6000-series/amd-radeon-rx-6600.html.

## Validação inicial antes do perfil

Os comandos foram executados no notebook, que expôs Intel Iris Xe, não a RX 6600 do desktop. Mesmo com XCL_ADAPTER=radeon, o teste não encontrou um adaptador Radeon. Portanto, os resultados abaixo não são validação da RX 6600.

- Rust 1.98.1, toolchain stable-x86_64-pc-windows-msvc.
- Windows SDK 10.0.26100; DXC 1.8.2502.11.
- cargo build --release --workspace --jobs 4: concluído.
- target/release/xcl.exe --help: executável iniciou corretamente.
- scripts/test.ps1: exit code 0; 751 passaram, 0 falharam, 41 ignorados.
- Testes GPU pulados: 207 sem GPU compatível, 2 sem wave64, 1 sem GPU com wave32/64.
- As amostras XCL_SAMPLE_* não foram configuradas; testes que dependem de pacotes do jogo foram ignorados. Nenhum dado de jogo foi incluído.

O log dessa execução ficou fora do repositório.

## Validação do perfil local

No commit `5038d496df1840cb82df1062c4baec973630c19d`, `scripts/test.ps1` concluiu com exit code 0 após os ajustes do perfil. A biblioteca principal teve 710 testes aprovados, 0 falhas e 21 ignorados; os executáveis de teste restantes do workspace também terminaram com sucesso. O relatório final contou 208 testes GPU sem wave64 e 1 sem GPU com wave32/64. Os testes `XCL_SAMPLE_*` não foram configurados e não foram executados.

O teste de reutilização de páginas da cubemap falhava por comparar a contagem total do dispositivo: a alocação também recolhe páginas não relacionadas que ficaram ociosas por dois segundos. A checagem de teste foi ajustada para comparar as identidades dos tiles mapeados da textura original e da cópia. Essa é uma alteração apenas de teste, alinhada à correção proposta na PR upstream #447 (ainda aberta); não muda o runtime. A suíte completa passou após esse ajuste.

O conjunto ainda não foi testado no desktop com Xeon E5-2680 v4 / RX 6600. O resultado acima é somente do notebook com Intel Iris Xe e não valida estabilidade em jogo real.

## Perfil próprio para o desktop

A branch estável `main` mantém o runtime do XCL como base completa e acrescenta ajustes pequenos voltados ao orçamento do hardware: o título recebe um aviso quando o orçamento anunciado ultrapassa a VRAM dedicada do adaptador, e compilações prioritárias de shaders que podem ignorar a reserva de memória ficam limitadas a duas simultâneas por padrão (configurável até seis). `scripts/run-desktop-16gb.ps1` usa quatro trabalhadores de DXC e esse limite de duas compilações, sem sobrescrever variáveis de ambiente já definidas. Se `XCL_NETWORK` não estiver definido ou estiver em branco, o script usa `0` somente durante a execução e restaura o ambiente do PowerShell ao terminar; um valor não vazio definido explicitamente é respeitado.

Para a RX 6600, o padrão do console (13.824 MiB) ainda excede os 8 GB da placa. `title_memory_mb = 6144` é documentado apenas como ponto inicial para um teste A/B, não como correção comprovada. A issue #1337 relata que valores menores mudaram o momento/modo da falha, mas não impediram o encerramento em outra placa de 8 GB. Não alteramos o orçamento automaticamente.

Este checkout ainda não é uma versão estável ou jogável verificada no desktop. Os testes anteriores ocorreram no notebook com Intel Iris Xe; testes no RX 6600, com um título real e seus dados locais, continuam pendentes.

## AI use

AI-assisted: GPT-6 helped analyze the source tree, adjust the local hardware profile, diagnose and fix the DirectStorage allocation issue below, and run build and test commands. Gameplay on the target desktop still needs validation there.

## Validação adicional em `develop`

No commit `d51da68`, `cargo build --release --workspace --jobs 4` concluiu com sucesso. Depois, o commit `148c8b6` acrescentou apenas testes e vetores sintéticos; `cargo test -p xcl --lib -- --test-threads=1` concluiu no notebook com 712 testes aprovados, 0 falhas e 21 ignorados. Os testes de DirectStorage e BCPack foram executados no caminho disponível da Intel Iris Xe; isso não valida o RX 6600 nem gameplay.

O teste BCPack de saída completa compara o decoder BC1 com vetores sintéticos gerados independentemente do decoder, incluindo streams com carry e históricos de 700 e 8.192 blocos. Os testes de formatos BC3–BC7 ainda verificam principalmente a etapa de lanes e vetores unitários; não há aqui evidência de paridade de todos esses formatos com chunks retail.

O commit `b1866c0` avalia a correção DirectStorage upstream para arrays de páginas preenchidos depois do enqueue. `d51da68` acrescenta uma rechecagem sob lock para evitar que o autosubmit drene uma fila com request atrasado. Esse caminho trata a falha DirectStorage `0x89240009`; não demonstra correção do OOM de pools de textura nem do reset do dispositivo relatados na issue #1337.

## Sincronização com o XCL upstream

`develop` foi sincronizada com o XCL em `xcl-dev/xcl`, até `9e3831e1f570d3646e53ab753b19ec07eb8f1485` (45 commits após a base). A sincronização traz mudanças de D3D12 e DirectStorage, cache de shaders e janelas de memória do recompiler acessadas pelo descriptor heap, com fallback para o caminho anterior quando o driver recusa um pipeline. `main` continua no snapshot estável anterior; a validação destas mudanças é só em `develop`.

No notebook Intel Iris Xe, usando `CARGO_TARGET_DIR=target/upstream-merge` para validar a sincronização sem reutilizar artefatos do antigo caminho do checkout:

- `cargo build --release --workspace --jobs 4`: exit code 0 nesse diretório de build; depois de `cargo clean`, o mesmo comando também concluiu com exit code 0 no diretório padrão `target`.
- `scripts/test.ps1`: exit code 0; os testes da biblioteca foram executados separadamente com `cargo test -p xcl --lib --quiet -- --test-threads=1`: 732 aprovados, 0 falhas, 21 ignorados.
- Testes GPU pulados pelo script: 210 sem wave64, 1 sem heap windows e 1 sem GPU com wave32/64. As amostras `XCL_SAMPLE_*` não foram configuradas.

O caminho de heap windows ainda não foi validado na RX 6600. Os resultados acima tampouco demonstram gameplay no desktop-alvo.

Quando o desktop estiver disponível, comparar o perfil padrão com `XCL_HEAP_WINDOWS=1`, mantendo o mesmo build, jogo e rota. Registrar `XCL_ACTIVITY=1` e `XCL_DRED=1` nos dois runs; isso avalia o caminho de shader por descriptor heap e ajuda a separar suas falhas de alocação OOM de textura ou device removal.

## DirectStorage allocation validation

Upstream issue [#1392](https://github.com/xcl-dev/xcl/issues/1392) describes requests that allocated buffers using title-supplied sizes before validating the source range, potentially requesting several GiB on a 16 GB machine. The problem also affected BC6H/BC7 output targeting physical pages. The issue remains open; these paths were still present in `develop` when audited.

On `develop`, memory sources are now validated before reservation, file sources are bounded by file length and offset, and physical source/destination page arrays are checked before processing allocations. Source buffers, zlib output, page snapshots, BCPack staging, and the optional refused-request fill use fallible reservations; BCPack allocation failures return `E_OUTOFMEMORY` instead of aborting on an infallible allocation.

Validation ran on the Windows notebook with Intel Iris Xe, not the RX 6600:

- `cargo build --release --workspace --jobs 4`: completed.
- `cargo test -p xcl --lib -- --test-threads=1`: 738 passed, 0 failed, 21 ignored.
- `scripts/test.ps1`: the full suite completed; 210 GPU tests without wave64, 1 without heap windows, and 1 without a GPU with 32- or 64-lane waves were skipped. The nine `XCL_SAMPLE_*` variables were not set.
- Regression cases exercise an invalid 4 GiB memory source, a 4 GiB range against a 1-byte file, a BC7 physical destination larger than its page array, and an impossible reservation. No game data was used.

These results validate DirectStorage bounds and error handling; they do not validate total game memory pressure, gameplay, or stability on the target desktop.

## DirectStorage late-page cancellation

`develop` includes the late destination-page handling from upstream [PR #549](https://github.com/xcl-dev/xcl/pull/549), which remains open as a draft: half-full queues wait for the title's `Submit` when a physical destination page array still contains zero, then reread the array on the title thread. Commit `d51da68` also rechecks that condition under the pending-queue lock before an automatic submit. This addresses the `0x89240009` late-page failures reported during streaming; it is separate from texture-pool OOM and does not prove gameplay stability.

This update fixes cancellation of the last late-page request. `queue_cancel` recalculates the pending late-request count and reevaluates the half-full threshold, so ready requests left in the queue are submitted. The regression test failed before the fix (`late` remained 1) and passed after it; it checks that a ready request left behind is actually executed.

Validation on the Intel Iris Xe development notebook, not the RX 6600:

- `cargo test -p xcl --lib hle::dstorage::tests -- --test-threads=1`: 24 passed, 0 failed.
- `cargo build --release --workspace --jobs 4`: exit code 0.
- `scripts/test.ps1`: exit code 0; across 20 test binaries, 789 passed, 0 failed, 41 ignored. GPU skips: 210 without wave64, 1 without heap windows, and 1 without a GPU with 32- or 64-lane waves. Game-data samples were not configured.

The upstream reports for PR #549 include results from NVIDIA systems; AMD was not tested there. A run on the target RX 6600 remains necessary.

## Texture page-pool OOM diagnostics

Upstream issue [#1337](https://github.com/xcl-dev/xcl/issues/1337) reports world-streaming failures on an 8 GB GPU with 16 GB system RAM. Lowering `title_memory_mb` changed the failure mode but did not eliminate it, so Palmetto does not change the budget or reclaim pages whose lifetime is still owned by the title.

On the first failed page-pool `CreateHeap`, `develop` now logs local DXGI memory usage, budget, and available reservation together with allocated pool bytes, free/cooling tiles, busy/idle title and extra pages, and mapped/unmapped targets. Later failures are counted at powers of two with their HRESULT. The snapshot reads the existing page state and does not change allocation or mapping behavior.

Validation on the development notebook (Intel Iris Xe, not the target RX 6600):

- `cargo test -p xcl --lib -- --test-threads=1`: 739 passed, 0 failed, 21 ignored.
- `cargo build --release --workspace --jobs 4`: completed successfully.
- `scripts/test.ps1`: completed successfully. It skipped 210 GPU tests without wave64, 1 without heap windows, and 1 without a GPU with 32- or 64-lane waves. Game-data tests were skipped because the `XCL_SAMPLE_*` variables were not set.
- The synthetic page-pool snapshot test passed. No game data was used.

This instrumentation only runs when page-pool `CreateHeap` fails. A device removal without a preceding heap failure or a TDR is outside its scope; capture `XCL_DRED=1` separately for those cases. A real streaming run on the RX 6600 is still needed to correlate the diagnostics with the failure. This does not validate gameplay or change allocation behavior.

## Experimental direct RDNA2-to-DXIL backend

`develop` now includes the complete XCL upstream merge containing [PR #1426](https://github.com/xcl-dev/xcl/pull/1426), through upstream `c160d86ef2efe3a07e4dfb473e4fa72eafb413c0`. The backend translates supported RDNA2 shaders directly to DXIL without generating HLSL or invoking DXC at runtime. It is opt-in and disabled by default: `XCL_DIRECT_DXIL=1` routes compute and mesh compute shaders, while `XCL_DIRECT_DXIL=all` also routes vertex and pixel shaders. Unsupported translations fall back to HLSL/DXC, and the disk cache uses a separate backend identity.

Coverage and gameplay on the target are not established. Upstream follow-up testing reports AMD driver/process failures for some direct-DXIL shaders, and further support work remains open. The RX 6600 / 16 GB system has not been tested. Keep the default backend as the baseline; do not combine this route with `XCL_HEAP_WINDOWS=1`, which uses the HLSL fallback. The direct backend is not claimed to reduce memory use or improve performance or stability.

AI-assisted: GPT-6 helped assess upstream PR #1426, integrate the merged upstream snapshot into `develop`, and document the opt-in path and validation limits. No default routing was changed.

Validation on the development notebook with Intel Iris Xe, not the RX 6600:

- `cargo build --release --workspace --jobs 4`: completed successfully in 5m11s. The build emitted a linker warning for `testgame-mw`; no build errors occurred.
- `scripts/test.ps1`: exit code 0. The workspace test run completed with 871 passed, 0 failed, and 42 ignored across 20 test binaries. GPU tests skipped on this adapter: 214 without wave64, 15 without wave32, 2 without mesh shaders, 1 without either wave size, 1 without a GPU with 32- or 64-lane waves, 1 without heap windows, and 1 without wave32/wave64. Game-data sample variables were not set.
- `cargo test --workspace -- --test-threads=4`: exit code 0; 871 passed, 0 failed, 42 ignored across 20 test binaries.
- With `XCL_DIRECT_DXIL=1`, `cargo test -p xcl --lib gpu::recomp::tests -- --test-threads=1 --quiet`: 120 passed, 0 failed, 17 ignored. With `XCL_DIRECT_DXIL=all`, the same focused command also had 120 passed, 0 failed, 17 ignored. Cases requiring wave64 were skipped inside the tests because this notebook's adapter does not support it.

These checks verify compilation, translator validation, and the test cases available on this notebook. They do not verify live direct-DXIL execution on an AMD GPU, performance, memory use, game compatibility, or gameplay stability on the target desktop. Keep both direct modes opt-in pending an RX 6600 test; no runtime default was changed.

## Project organization and branch state

Palmetto is the project identity for this personal game port; XCL is its runtime base. `BASE_PROJECTS.md` contains citations only. `THIRD_PARTY.md` and `THIRD_PARTY_NOTICES.md` remain the authoritative license/provenance records. The old XCL handoff was moved to `docs/HISTORICAL_XCL_HANDOFF_2026-11-20.md`; `HANDOFF.md` now records the current Palmetto objective and the first evidence-driven port step.

The repository uses exactly two Palmetto branches: `main` is the current test-passed snapshot and `develop` is the active work branch based on `main`. Upstream XCL tracking refs are separate remote-tracking refs, not additional Palmetto branches. Neither branch's available-environment tests prove gameplay on the RX 6600.

Repository audit on 2026-11-24: GitHub reports the `origin` repository as private, with `main` as its default branch and only the owner listed as a collaborator. The remote has exactly `main` and `develop`; local `main` matches `origin/main`, while `develop` contains local commits not yet pushed. Both branch trees were checked for tracked executable/game-package/dump/key extensions; none were found. `.gitignore` excludes the corresponding game artifacts.

## Port preflight and input diagnostics

`develop` now validates an explicit launcher target before preparing a run, reports malformed PE regular/delay-import tables as inspection errors instead of showing an empty imports list, and warns when D3D12 wave-lane support could not be queried. The HLSL/DXC runtime path and its defaults are unchanged.

The regression tests first failed on the old behavior: the `.txt` launcher target was accepted, and `inspect` returned success with `"imports": []` for malformed import directories. After the fixes, the focused tests pass for rejected `.txt`/`.dll`, accepted `.EXE`, malformed regular and delay-import tables, and unavailable wave-query reporting.

Validation on the development notebook with Intel Iris Xe, not the target RX 6600:

- `cargo build --release --workspace --jobs 4`: completed successfully in 5m15s; one linker warning was emitted for `testgame-mw`.
- `scripts/test.ps1`: exit code 0.
- `cargo test --workspace -- --test-threads=4`: exit code 0; 874 passed, 0 failed, 42 ignored across 20 test binaries.
- GPU skips: 214 without wave64, 15 without wave32, 2 without mesh shaders, 1 without either wave size, 1 without a GPU with 32- or 64-lane waves, 1 without heap windows, and 1 without wave32/wave64. The `XCL_SAMPLE_*` variables were unset.

These are launcher and diagnostic checks on Iris Xe. They do not test the game or prove GPU compatibility or gameplay on the RX 6600.

## Structured shader size fallback

`develop` now bounds the structured HLSL emitted by the recompiler. If that output exceeds 128 bytes per byte of source program, translation retries in the `pc`-block form. This ports the upstream XCL fix for issue [#1307](https://github.com/xcl-dev/xcl/issues/1307), where a retail shader expanded to 148 MB of structured HLSL and about 14 MB in `pc` form because each control-flow guard repeated the pending skip flags.

The synthetic regression test constructs 50 and 200 conditional forward jumps. It failed before the implementation because the 200-jump program stayed structured; it passes after the fallback, while the 50-jump program remains structured. This validates the size threshold and fallback selection without using game data.

Validation on the development notebook with Intel Iris Xe, not the target RX 6600:

- `cargo build --release --workspace --jobs 4`: completed successfully in 6m14s; one linker warning was emitted for `testgame-mw`.
- `scripts/test.ps1`: exit code 0; the library suite reported 826 passed, 0 failed, 22 ignored, and the remaining workspace test binaries completed without failures. The script does not print an aggregate workspace total.
- GPU skips: 214 without wave64, 15 without wave32, 2 without mesh shaders, 1 without either wave size, 1 without a GPU with 32- or 64-lane waves, 1 without heap windows, and 1 without wave32/wave64. The `XCL_SAMPLE_*` variables were unset.

This reduces a measured shader-translation memory spike relevant to the game's retail shader pack, but it does not establish lower total game memory use, successful world loading, or gameplay on the RX 6600. No game files were used. AI-assisted: AI tools helped review the upstream change, port the implementation, add the regression test, and run validation.

## Latest upstream synchronization

`develop` now incorporates `xcl-dev/xcl` through upstream merge `c4d37bec1bb4286eb373aea963404a23f13401fa` (85 commits after the previous base). This includes the upstream [`#1747`](https://github.com/xcl-dev/xcl/pull/1747) per-heap contiguous tile-pool allocator and [`#1791`](https://github.com/xcl-dev/xcl/pull/1791) `ExecuteIndirect` argument ordering fix, plus opt-in parallel CPU decompression for eligible DirectStorage requests. The parallel path remains disabled by default. Palmetto-specific OOM snapshots, late-page refresh/cancellation, and safe allocation checks remain in place. The cubemap regression test compares tile identities using a test-only helper compatible with the new allocator.

Validation ran on the development notebook with Intel Iris Xe, not the RX 6600:

- `cargo build --release --workspace --jobs 4`: completed successfully in 3m01s; the Windows linker emitted a warning for `testgame-mw`.
- `cargo test -p xcl --lib --quiet -- --test-threads=1`: 929 passed, 0 failed, 23 ignored.
- `scripts/test.ps1`: completed without test failures; the remaining workspace test binaries also passed. The script does not print an aggregate workspace total.
- GPU tests skipped on this adapter: 215 without wave64, 18 without a GPU with 32-lane waves, 15 without wave32, 2 without mesh shaders, 1 without either wave size, 1 without a GPU with 32- or 64-lane waves, 1 without heap windows, and 1 without wave32/wave64. One test also skipped because Windows Developer Mode or a compatible SDK component was unavailable.
- The `XCL_SAMPLE_*` variables were unset, so tests requiring game samples were skipped.

Review caught and fixed two integration issues before the merge: the parallel zlib path now matches sequential error handling when `intermediate_size` is zero, while the existing explicit-size case still zero-pads the destination; and the tile allocator rechecks cooling after each heap attempt, including a failed `CreateHeap`, before failing the batch. Regression tests cover both. The upstream allocator also removed `tile_mappings_for`, so a test-only helper was restored for the cubemap identity test. The RX 6600 is still not tested, and these results do not establish gameplay or streaming stability on the target desktop. AI-assisted: AI tools helped reconcile upstream changes, preserve the Palmetto-specific behavior, and run validation.

## Shared descriptor heap exhaustion guard

When a lazy page reservation in the shared shader-visible view heap fails, `slot()` cannot provide a valid global SRV/UAV pair. Its fallback index can point beyond the bound heap or at an unrelated descriptor, while the title's mirrored heap is CPU-only. `develop` now records this exhaustion and skips subsequent translated draws, dispatches, and translated `ExecuteIndirect` submissions with a bounded log warning. Native PC pipeline submissions remain available. This fail-closed guard favors avoiding invalid GPU descriptor reads over continuing with corrupted views; it does not increase the shared heap capacity or reclaim pages.

Validation on the development notebook with Intel Iris Xe, not the target RX 6600:

- `cargo build --release --workspace --jobs 4`: completed successfully in 3m24s. The linker emitted the existing `testgame-mw` message; there were no build errors.
- Tests were not run for this change at first. No game data or gameplay run was available.

Regression tests were added afterwards (25/11/2026). Each runs in a child process because the exhausted state is process-wide:

- `console_heap::tests::a_failed_reservation_leaves_the_shared_heap_exhausted`: a reservation that does not fit marks the heap exhausted; a heap filled exactly does not; released room is reused but does not clear the state; every refused submission is counted.
- `bind::tests::translated_work_is_skipped_once_the_shared_heap_is_exhausted`: with a fake adopted command list, translated `Dispatch`, `DrawInstanced`, and `ExecuteIndirect` (compute and graphics) reach no PC call and bind no XCL ABI root signature; a native PC pipeline still reaches the PC `ExecuteIndirect` and `DrawInstanced`.
- `cargo test -p xcl --lib -- exhausted`: 2 passed, 0 failed, 952 filtered out. With the `dispatch` guard temporarily disabled, the `bind` test failed (1 refusal counted instead of 2) and passed again once restored.
- The full `.\scripts\test.ps1` suite was not run for this change. The `console_list::close` dispatch guard has no automated test.

AI-assisted: AI tools audited the heap exhaustion path, added the runtime submission guard and the regression tests (Claude Code with Claude Opus 5.5). Gameplay and the exhaustion behavior remain unverified on the target desktop.

## Descriptor index audit diagnostic

With `XCL_TRACE_FRAME`, the view heap census now warns about image T# words in shared-heap view heaps whose PC index (SRV at `index`, UAV at `index + 1`) lies past the shared heap. This is the first step of the descriptor-index audit in `docs/VICTORY_FORK_COMPARISON.md`: capture whether out-of-range indices occur on the target before designing a shader-side clamp to a typed null slot. It changes no rendering behavior and is independently written; no fork code was used.

- `cargo test -p xcl --lib -- console_heap`: 6 passed, 0 failed (includes `image_indices_past_the_shared_heap`). The full suite was not run. Not validated on the RX 6600 or with game data.

## Image descriptor index clamp

Translated programs index the shader-visible heap with T# word 0, which is title memory: a garbage or stale index past the bound heap is undefined in D3D12, and a running fork reported a lost device on AMD and a hang on NVIDIA from one (`docs/VICTORY_FORK_COMPARISON.md`). `develop` now:

- caps the shared view heap at `recomp::VIEW_LIMIT` = 1 000 000 descriptors (previously up to `1 << 21` where `OPTIONS19` allowed it), so the limit is a device-independent constant and translations, the translated-shader cache keys, and `xcl shaders --precompile` stay valid on every device; a warning is logged if a device reports a smaller heap;
- creates typed null views right after the memory windows' raw UAVs: SRVs for 1D, 2D, 3D, CubeArray, 1DArray, 2DArray, 2DMS and UAVs (R32_UINT) for 1D, 2D, 3D, 1DArray, 2DArray; shared-heap allocations start after them;
- emits every image sample, gather, LOD, resinfo, load, store, and atomic index as `(index < 1000000u ? index : null)`, with the UAV compared at word 0 + 1. Valid indices are unchanged;
- keeps sampler indices (S# word 3 [11:0], up to 4095) inside a shader-visible sampler heap: lookups are `min(index, 2047)` (`recomp::SAMPLER_LIMIT`, `D3D12_MAX_SHADER_VISIBLE_SAMPLER_HEAP_SIZE`), and shader-visible console sampler heaps are created with at least 2048 entries, the padding filled with the zero sampler (point, wrap, mip 0);
- applies the same view and sampler clamps in the experimental direct-DXIL backend (`gpu/dxil/lower_image.rs`; `TRANSLATOR_VERSION` 7).

Independently written; no fork code was used. Limits: a 2DMS UAV has no null view; heaps that are not in the shared heap (shared heap creation failed) get no protection beyond the previous behavior; a sampler index past the console heap's own size but under 2048 reads the zero sampler rather than the title's intent. Translated-shader caches are invalidated once because translator sources changed.

Validation on this Windows machine:

- `cargo test -p xcl --lib -- console_heap image_views_past null_view`: 8 passed, 0 failed. `image_views_past_the_view_limit_name_null_views` checks every image and sampler lookup is clamped, compiles the HLSL with DXC 1.8.2502.11, and runs the same program through the direct-DXIL translator and the DXIL validator.
- `null_views_are_valid_for_the_debug_layer` skipped its check: the D3D12 debug layer (Windows Graphics Tools) is not installed here, so the null view descriptions are not yet verified by the debug layer.
- Not validated on the RX 6600, with game data, or in gameplay.
