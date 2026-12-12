# Evaluador — funcionamiento interno

Código: `crates/aonix-eval/src/`

| Archivo | Contenido |
|---------|-----------|
| `metrics.rs` | `Metrics`, `CostWeights`, `evaluate`, `evaluate_with_weights` |
| `compare.rs` | `Criterion`, `DEFAULT_RANKING`, `compare`, `default_compare`, `is_strictly_better` |

## 1. Métricas

`evaluate(c)` = `evaluate_with_weights(c, &CostWeights::default())`.

| Campo | Definición exacta |
|-------|-------------------|
| `and_count`, `or_count`, `not_count`, `gate_count_total` | Conteo de compuertas por tipo (incluye compuertas muertas) |
| `signal_count` | Señales internas declaradas |
| `depth` | Máximo nivel entre las señales internas asignadas a puertos de salida. Nivel de una compuerta = 1 + máximo nivel de sus entradas internas (los puertos valen 0). Una salida conectada directamente a un puerto de entrada aporta 0 |
| `dead_signals` | Señales declaradas no alcanzables desde ninguna salida (recorrido hacia atrás desde las asignaciones) |
| `max_fan_in` | Máximo número de entradas de una compuerta (siempre ≤ 2 por la aridad) |
| `max_fan_out` | Máximo número de consumidores de una referencia (puerto o señal); cuenta entradas de compuertas y asignaciones de salida |
| `shared_signal_count` | Señales internas con fan-out ≥ 2 (medida de reutilización) |
| `aggregate_cost` | `gate·gate_count_total + depth·depth + dead_signal·dead_signals + fan_out·max_fan_out` |

`CostWeights::default()` = `{ gate: 1, depth: 1, dead_signal: 10, fan_out: 0 }`.

Implementación: mapa `nombre de señal → compuerta productora`; niveles con
memoización **recursiva** (`gate_level`); alcance con pila explícita. Todo con
mapas de `&str`.

## 2. Comparación

```rust
pub enum Criterion { GateCount, Depth, DeadSignals, FanOutMax, Reuse, AggregateCost }
pub const DEFAULT_RANKING: &[Criterion] = &[GateCount, Depth, DeadSignals, Reuse];
```

`compare(a, b, orden)` recorre los criterios en orden y devuelve el primer
resultado distinto de `Equal`. **Menor es mejor** en todos salvo `Reuse`, donde
más señales compartidas es mejor.

`is_strictly_better(candidato, titular, orden)` = `compare(...) == Less`. Un
empate devuelve `false`: gana el titular (docs/19).

Usuarios: `aonix-memory` (promoción) y `aonix-opt` (aceptar una
transformación).

## 3. Valores de referencia (tests)

| Circuito | Compuertas | AND/OR/NOT | Profundidad | Muertas |
|----------|-----------|------------|-------------|---------|
| `one_bit_full_adder` | 13 | 6 / 3 / 4 | 6 | 0 |
| `one_bit_full_adder_redundant` | 14 | — | — | 1 |

## 4. Tests

- Unitarios: 8.
- Integración: `crates/aonix/tests/phase3_evaluator.rs` (4): métricas del full
  adder y orden estable canónico < redundante.
