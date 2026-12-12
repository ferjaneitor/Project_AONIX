# Simulador — funcionamiento interno

Código: `crates/aonix-sim/src/simulation/`

| Archivo | Contenido |
|---------|-----------|
| `topological_order.rs` | `compute_topological_order` (Kahn determinista) |
| `evaluation.rs` | `simulate`, `simulate_batch`, `simulate_exhaustive`, evaluación de compuertas |

## 1. Orden topológico

`compute_topological_order(circuit)`:

1. Mapa productor: `señal → compuerta que la produce` (si dos compuertas
   producen la misma señal, gana la última en orden de identificador —
   hallazgo H-02).
2. Conjunto de aristas únicas `(productora, consumidora)` en un `BTreeSet`
   (deduplica `AND(s, s)`).
3. Grado de entrada de cada compuerta.
4. Cola de listas = `BTreeSet<&GateIdentifier>`: siempre se extrae la menor
   lexicográficamente → orden **determinista**.
5. Si no se vacían todas las compuertas → `CycleDetected` (defensivo; el
   builder ya rechaza ciclos).

## 2. `simulate(circuit, input)`

1. `input.len()` debe ser `circuit.input_count()` → si no,
   `InputVectorLengthMismatch`.
2. Carga `BTreeMap<PortIdentifier, Bit>` con el valor de cada puerto de entrada
   (índice `i` ↔ puerto `i` en orden declarado).
3. **Calcula el orden topológico** (en cada llamada).
4. Recorre las compuertas en ese orden; resuelve sus entradas (puerto o señal
   ya calculada) y guarda el resultado en `BTreeMap<SignalIdentifier, Bit>`.
5. Para cada puerto de salida, en orden, resuelve su fuente.

Evaluación (`evaluate_primitive_gate`), `match` exhaustivo sobre `GateKind`:

| Kind | Resultado |
|------|-----------|
| `Not` | `!inputs[0]` |
| `And` | `inputs[0] && inputs[1]` |
| `Or` | `inputs[0] \|\| inputs[1]` |

Confía en que la aridad es correcta (no comprueba longitudes).

Errores defensivos: `UnassignedOutputPort`, `UndefinedIdentifier` (aparece de
verdad con una señal sin productor — hallazgo H-03), `CycleDetected`.

## 3. `simulate_batch(circuit, inputs)`

`inputs.iter().map(simulate).collect()`. El primer error aborta todo el lote.

## 4. `simulate_exhaustive(circuit)`

- Si `input_count > 20` → `ExhaustiveInputTooLarge`.
- Para `combinación` en `0 .. 2^n`: el puerto `i` recibe el bit `i` del
  contador (**LSB-first**). Llama a `simulate` en cada combinación.
- Devuelve las `2^n` filas en orden ascendente del contador.

Ejemplo (2 entradas `a`, `b`): el orden de filas es `a b` = `00, 10, 01, 11`
(así lo imprime `aonix-cli truth-table`).

## 5. Coste

Por vector: un orden topológico completo (`O(G log G)` con mapas de cadenas) más
la evaluación. La tabla de verdad de 20 entradas hace ~1 millón de ordenaciones.
Medido el 2026-12-11 (`--release`, cadena OR/AND): tabla de 16 entradas
0,67 s; tabla de 20 entradas 13,8 s (`performance_baseline.rs`, H-13).

## 6. Tests

- Unitarios: 7 en `aonix-sim`.
- Integración: `crates/aonix/tests/simulate.rs` (12), `simulate_batch.rs` (5).
  Los fixtures en archivo tienen ≤ 3 entradas; `adders.rs` simula sumadores de
  9 y 17 entradas.
