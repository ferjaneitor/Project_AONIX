# Evaluador estructural (capa 7)

**Crate:** `aonix-eval` (`crates/aonix-eval/src/`), re-exportado como `aonix::eval`.
**Estado:** implementado (Fase 3).
**Funcionamiento interno:** [interno.md](interno.md).

## Qué es

Mide la **calidad** de un circuito (compuertas, profundidad, señales muertas,
fan-in/out, reutilización, costo) y ordena circuitos entre sí. **Mide, no
decide**: no sabe si el circuito es correcto.

## Norma aplicable

| Documento | Contenido |
|-----------|-----------|
| [02 — Capas](../../arquitectura/02-capas.md), capa 7 | Lista de métricas |
| [13 — Aceptación](../../arquitectura/13-aceptacion.md) §28 | Mejora estricta por orden lexicográfico |
| [19 — Versionado](../memoria/19-versionado.md) | `ranking_order`, empate favorece al titular |

## Norma vs realidad

| Métrica de docs/02 | Estado |
|--------------------|--------|
| Compuertas totales y por tipo | ✅ |
| Profundidad lógica | ✅ |
| Señales intermedias, muertas | ✅ |
| Fan-in / fan-out máximos | ✅ |
| Reutilización / compartición | ✅ (señales con fan-out ≥ 2) |
| Costo agregado ponderable | ✅ |
| Rutas críticas (lista), mejora contra histórico, estabilidad, complejidad visual, costo de simulación/validación | ⬜ |
| Ranking por defecto de la norma (`gate_count, depth, dead_signals, fan_out_max`) | ❌ el código usa `reuse` en lugar de `fan_out_max` — H-11 |

## API pública

`Metrics`, `CostWeights`, `evaluate`, `evaluate_with_weights`, `Criterion`,
`DEFAULT_RANKING`, `compare`, `default_compare`, `is_strictly_better`.
