# As DLLs do AV2 (experimental)

`noobs-av2-enc.dll` (codifica, com o SVT-AV2) e `noobs-av2-dec.dll` (abre, com o AVM) ficam em
`runtime\`, ao lado das do FFmpeg, fora do git. São opcionais: sem as duas, o AV2 não aparece
na exportação.

O NoOBS só conhece as funções de `noobs_av2.c`. Para uma versão nova do SVT-AV2 ou do AVM,
recompile as DLLs e troque os arquivos: o NoOBS não precisa ser recompilado. Só mudar a
assinatura ou o sentido de uma função pede subir o `NB_AV2_API` aqui e o `API_VERSION` em
`rust\src\ffi\av2.rs`.

## Compilar

Versões de 29/12/2026: SVT-AV2 `v0.1` e AVM `v1.0.0`. Precisa do Visual Studio Build Tools,
CMake, Python, Perl (o do Git serve) e NASM 3 no PATH. Numa pasta de trabalho fora do OneDrive:

```
git clone --depth 1 -b v0.1 https://github.com/AOMediaCodec/SVT-AV2 svt
git clone --depth 1 -b v1.0.0 https://github.com/AOMediaCodec/avm avm

cmake -S svt -B b-svt -A x64 -DBUILD_SHARED_LIBS=OFF -DBUILD_APPS=OFF -DBUILD_TESTING=OFF
cmake --build b-svt --config Release --parallel 8

cmake -S avm -B b-avm -A x64 -DCONFIG_AV2_ENCODER=0 -DCONFIG_SHARED=0 -DENABLE_NASM=1 -DENABLE_DOCS=0 -DENABLE_TESTS=0 -DENABLE_TOOLS=0 -DENABLE_EXAMPLES=0 -DCONFIG_ML_PART_SPLIT=0 -DCONFIG_DIP_EXT_PRUNING=0 -DMSVC_RUNTIME=dll
cmake --build b-avm --config Release --target avm --parallel 8

cmake -S <NoOBS>\rust\av2 -B b-noobs -A x64 -DSVT_DIR=<pasta>/svt -DSVT_LIB=<pasta>/svt/Bin/Release/svtav2.lib -DAVM_DIR=<pasta>/avm -DAVM_BUILD=<pasta>/b-avm -DAVM_LIB=<pasta>/b-avm/Release/avm.lib
cmake --build b-noobs --config Release
```

Copie as duas DLLs de `b-noobs\Release` para `runtime\` e rode os testes `media_tests::av2`. O
AVM leva uns 20 minutos: o compilador da Microsoft demora em três arquivos.

## O arquivo

O AV2 ainda não tem padrão para MKV nem para MP4. Os vídeos saem em MKV na forma genérica
(`V_MS/VFW/FOURCC`, fourcc `AV02`), com um pacote por quadro mostrado; o pacote de 2 bytes
(`01 08`) guarda só o instante de um quadro que o decodificador mostra sozinho. Quando o padrão
sair, isso muda em `rust\src\ffi\av2.rs`.

## Custo

Medido em 29/12/2026: o codificador reserva cerca de 2 GB de memória em 1080p e 7,5 GB em 4K,
e cancelar espera o que já entrou nele (8 s em 1080p, 14 s em 4K).
