# Mini-Nanite + Mini-Lumen v3 Massive

Projeto experimental from scratch em Rust + `wgpu`, organizado para servir de base a uma engine híbrida inspirada em princípios de Nanite/Lumen.

## Blocos atuais

- app loop + câmera + cena procedural
- engine: camada de alto nível para orquestração procedural + ingestão universal + debug immediate mode
- assets: manifesto, importador, formato de malha, shader pack, streamer, virtual textures
- materials: grafo, compilador, biblioteca, sistema
- GI: probes, screen-space, ReSTIR, reprojeção, clipmap
- renderer: GPU context, frame graph, culling, gbuffer, lighting, temporal, SVGF, shadow reservoir, postfx, meshlet draw, recursos transitórios
- renderer/procedural: compute shader para geração procedural (Worley + FBM + padrão tipo reaction-diffusion) alimentando alvo de material virtual
- streaming: requests, residency, budget, cache
- editor/profiler/scene graph/query helpers
- universal: camada data-driven para ingestão externa (JSON/IPC + API immediate mode para debug/fluidos)
- ingestão em tempo real: `mpsc` + UDP não-bloqueante (`127.0.0.1:7777`) para plugar simulações externas com baixa latência
- shaders WGSL para passes de debug, histogram, Hi-Z, occlusion, probe trace, clipmap update e mais

## Status

Esta base é arquitetural e expansível, com base inicial para:

- raymarching via SDF no `gbuffer.wgsl`
- geração procedural por compute integrada ao frame loop
- ingestão de comandos externos para visualização imediata
- rastreador de maturidade alimentado por capabilities reais do renderer (incluindo detecção de `EXPERIMENTAL_RAY_QUERY`)

## Próximos passos recomendados

1. unificar layouts/bind groups para compilar de ponta a ponta
2. trocar parte compute-analítica por raster/indirect real
3. adicionar importação glTF/OBJ real
4. separar diffuse/specular history
5. acoplar frame graph à alocação transitória
6. criar testes de serialização de assets/materials
