# Simulador (capa 5)

**Crate:** `aonix-sim` (`crates/aonix-sim/src/simulation/`), re-exportado como `aonix::simulation`.
**Estado:** implementado (Fase 1, sub-fases 1.E y 1.F).
**Funcionamiento interno:** [interno.md](interno.md).

## Qué es

Ejecuta un circuito sobre entradas concretas de forma determinista: mismo
circuito + misma entrada ⇒ misma salida, siempre. No decide si el resultado es
correcto (eso es del verificador).

## Norma aplicable

[02 — Capas](../../arquitectura/02-capas.md), capa 5. No tiene documento
normativo propio.

## Modos (norma vs realidad)

| Modo de docs/02 | Estado |
|-----------------|--------|
| 1. Por entrada específica | ✅ `simulate` |
| 2. Por lotes | ✅ `simulate_batch` |
| — Tabla de verdad completa | ✅ `simulate_exhaustive` (≤ 20 entradas) |
| 3. Incremental | ⬜ |
| 4. Por cono lógico | ⬜ |
| 5. Para visualización (trazas) | ⬜ |
| 6. Temporal (clock/reset/enable) | ⬜ Fase 13 |

## API pública

| Elemento | Firma |
|----------|-------|
| `simulate` | `(&Circuit, &InputVector) -> AonixResult<OutputVector>` |
| `simulate_batch` | `(&Circuit, &[InputVector]) -> AonixResult<Vec<OutputVector>>` |
| `simulate_exhaustive` | `(&Circuit) -> AonixResult<Vec<(InputVector, OutputVector)>>` |
| `compute_topological_order` | `(&Circuit) -> AonixResult<Vec<GateIdentifier>>` |
| `MAX_EXHAUSTIVE_INPUT_BITS` | `20` |

## Problemas conocidos

H-12, H-13, H-15 en [hallazgos](../../revision/2026-12/02-hallazgos.md):
recalcula el orden topológico en cada vector y usa mapas de `String`.
