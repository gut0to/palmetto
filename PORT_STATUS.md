# LeonidaPort: seleção e validação

Atualizado em 24/11/2026.

## Base escolhida

A pasta deste repositório é uma cópia de trabalho do XCL. Ele foi escolhido como base porque já implementa uma camada Xbox Series para Windows, recompila shaders RDNA2 para HLSL/DXIL e tem caminhos funcionais para títulos e testes sintéticos. O código do VIctory que já pode ser reutilizado aparece no XCL como o decoder BCpack com autorização específica do autor. Não copiei o VIctory inteiro nem fiz mistura de licenças.

O checkout VIctory para consulta está fora deste repositório, em Documents/Codex/LeonidaPort-References/VIctory-reference. A licença do XCL é GPL-2.0-only; a do VIctory é GPL-3.0-or-later. O THIRD_PARTY.md do XCL registra uma permissão pontual para o decoder BCpack, não uma autorização geral. Fontes: https://github.com/ivall/xcl, https://github.com/ivall/xcl/blob/main/THIRD_PARTY.md, https://github.com/Marvisak/VIctory/blob/main/LICENSE.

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

O log dessa execução, mantido fora do repositório, está em Documents/Codex/LeonidaPort-References/xcl-tests-radeon.log.

## Validação do perfil local

Em 24/11/2026, `scripts/test.ps1` concluiu com exit code 0 após os ajustes do perfil. A biblioteca principal teve 710 testes aprovados, 0 falhas e 21 ignorados; os executáveis de teste restantes do workspace também terminaram com sucesso. O relatório final contou 208 testes GPU sem wave64 e 1 sem GPU com wave32/64. Os testes `XCL_SAMPLE_*` não foram configurados e não foram executados.

O teste de reutilização de páginas da cubemap falhava por comparar a contagem total do dispositivo: a alocação também recolhe páginas não relacionadas que ficaram ociosas por dois segundos. A checagem de teste foi ajustada para comparar as identidades dos tiles mapeados da textura original e da cópia. Essa é uma alteração apenas de teste, alinhada à correção proposta na PR upstream #447 (ainda aberta); não muda o runtime. A suíte completa passou após esse ajuste.

O conjunto ainda não foi testado no desktop com Xeon E5-2680 v4 / RX 6600. O resultado acima é somente do notebook com Intel Iris Xe e não valida estabilidade em jogo real.

## Limpeza das worktrees antigas

Downloads mantém o repositório-base Leonida e uma worktree de PR, LeonidaSlot78, escolhida por tratar uma chamada D3D12 do runtime. A outra candidata com commit mais recente era apenas uma limpeza de teste. As demais worktrees foram movidas para Documents/Codex/LeonidaPRArchive, preservando arquivos ignorados e caches. Não foram apagadas.

## Perfil próprio para o desktop

O branch `desktop-16gb` mantém o runtime do XCL como base completa e acrescenta ajustes pequenos voltados ao orçamento do hardware: o título recebe um aviso quando o orçamento anunciado ultrapassa a VRAM dedicada do adaptador, e compilações prioritárias de shaders que podem ignorar a reserva de memória ficam limitadas a duas simultâneas por padrão (configurável até seis). `scripts/run-desktop-16gb.ps1` usa quatro trabalhadores de DXC e esse limite de duas compilações, sem sobrescrever variáveis de ambiente já definidas.

Para a RX 6600, o padrão do console (13.824 MiB) ainda excede os 8 GB da placa. `title_memory_mb = 6144` é documentado apenas como ponto inicial para um teste A/B, não como correção comprovada. A issue #1337 relata que valores menores mudaram o momento/modo da falha, mas não impediram o encerramento em outra placa de 8 GB. Não alteramos o orçamento automaticamente.

Este checkout ainda não é uma versão estável ou jogável verificada no desktop. Os testes anteriores ocorreram no notebook com Intel Iris Xe; testes no RX 6600, com um título real e seus dados locais, continuam pendentes.

## Uso de IA

Codex Desktop com o modelo GPT-6 auxiliou na análise do repositório, nos ajustes locais do perfil, na correção da checagem de teste e na execução dos comandos. A execução de jogos no hardware-alvo ainda precisa de validação humana no desktop.
