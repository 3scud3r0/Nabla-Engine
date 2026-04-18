# Mini-Nanite + Mini-Lumen v3 Massive

Projeto experimental from scratch em Rust + `wgpu`, organizado para servir de base a uma engine híbrida inspirada em princípios de Nanite/Lumen.

## Blocos atuais

- app loop + câmera + cena procedural
- assets: manifesto, importador, formato de malha, shader pack, streamer, virtual textures
- materials: grafo, compilador, biblioteca, sistema
- GI: probes, screen-space, ReSTIR, reprojeção, clipmap
- renderer: GPU context, frame graph, culling, gbuffer, lighting, temporal, SVGF, shadow reservoir, postfx, meshlet draw, recursos transitórios
- streaming: requests, residency, budget, cache
- editor/profiler/scene graph/query helpers
- shaders WGSL para passes de debug, histogram, Hi-Z, occlusion, probe trace, clipmap update e mais

## Status

Esta base é arquitetural e expansível. Não foi compilada neste ambiente, porque `cargo`/`rustc` não estão instalados aqui.

## Próximos passos recomendados

1. unificar layouts/bind groups para compilar de ponta a ponta
2. trocar parte compute-analítica por raster/indirect real
3. adicionar importação glTF/OBJ real
4. separar diffuse/specular history
5. acoplar frame graph à alocação transitória
6. criar testes de serialização de assets/materials
