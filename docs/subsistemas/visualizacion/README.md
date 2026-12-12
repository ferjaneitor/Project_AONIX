# Visualización 2D (capa 13)

**Crates:** `aonix-vis` (modelo, escena, interacción, HTML) y `aonix-viewer` (GPU).
**Estado:** implementada (Fase 11): visor Vulkan y página HTML.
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

## Probarlo

```powershell
cargo run --release -q -p aonix-viewer -- crates/aonix-viewer/demo/four_bit_full_adder.aoncir
```

Necesita un controlador Vulkan.

## Pendiente

- Lo que [interno](interno.md) lista como no hecho.
- Persistencia de disposiciones manuales en la memoria visual.
