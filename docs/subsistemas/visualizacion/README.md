# Visualización 2D (capa 13)

**Crate:** `aonix-vis`.
**Estado:** modelo visual y visor HTML/SVG implementados (Fase 11); el
renderizador **Vulkan está pendiente**.
**Cómo funciona:** [interno.md](interno.md).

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

- Backend Vulkan: `ash`, `wgpu` o `vulkano` (P-01 en [decisiones](../../proyecto/decisiones.md)).
- Persistencia de disposiciones manuales en la memoria visual.
