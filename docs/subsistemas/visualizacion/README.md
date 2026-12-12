# Visualización 2D (capa 13)

**Crate previsto:** `aonix-vis`.
**Estado:** sin implementar (**Fase 11**). Puede empezar en paralelo a otras
fases una vez estable `aonix-core`.

## Qué es

Renderiza en 2D el grafo de compuertas, señales, puertos, conos lógicos y el
flujo de la simulación. **No decide, no verifica, no altera**: solo muestra. No
escribe en memoria canónica.

## Norma

| Documento | Contenido |
|-----------|-----------|
| [09 — Visualización Vulkan](09-visualizacion-vulkan.md) | Qué se visualiza, layout 2D determinista, interacciones, modos, estilo, rendimiento, arquitectura de la capa, modelo visual formal |

**Criterios de aceptación (docs/11):** abrir un `four_bit_full_adder.aoncir` y
navegarlo con fluidez; animar una entrada; 60 FPS con hasta 10³ nodos.

## Decisiones pendientes

- Backend: `ash`, `wgpu` o `vulkano` (P-01 en [decisiones](../../proyecto/decisiones.md)).
- Persistencia del layout: la sección `[layout]` del `.aoncir` hoy se acepta y
  se pierde al reescribir (decisión D-7 de la revisión).
