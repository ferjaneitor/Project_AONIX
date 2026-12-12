# Simulador — funcionamiento interno

Código: `crates/aonix-sim/src/`

| Archivo | Contenido |
|---------|-----------|
| `simulation/evaluation.rs` | `eval_block`, `exhaustive_blocks`, `lane_bits`, `simulate`, `simulate_batch`, `simulate_exhaustive`, `MAX_EXHAUSTIVE_INPUT_BITS` |
| `prng.rs` | `SplitMix64`, el único generador aleatorio del workspace |

El grafo compilado sobre el que trabaja, `Netlist`, está en `aonix-core`
(ver [modelo-circuito/interno.md](../modelo-circuito/interno.md) §11).

## 1. La idea: 64 vectores a la vez

Cada nodo del circuito es un `u64`; el bit `k` (el **carril** `k`) es su valor en
el vector número `k`. AND, OR y NOT son `&`, `|` y `!` sobre la palabra entera,
así que un recorrido de las compuertas calcula 64 vectores.

## 2. `eval_block(netlist, inputs) -> Vec<u64>`

- `inputs[i]` es la palabra del puerto de entrada `i`; debe haber una por puerto
  (si no, pánico: es un error del programa, no de los datos).
- Recorre `netlist.gates()` en orden topológico y añade una palabra por nodo:

| Kind | Resultado |
|------|-----------|
| `And` | `a & b` |
| `Or` | `a \| b` |
| `Not` | `!a` |

- Devuelve una palabra por puerto de salida.

El `match` sobre `GateKind` es exhaustivo: no puede evaluarse otra primitiva.

## 3. `exhaustive_blocks(n)` y `lane_bits(words, lane)`

`exhaustive_blocks(n)` recorre las `2^n` combinaciones en orden ascendente, de
64 en 64. Cada elemento es `(palabras de entrada, carriles válidos)`.

- La entrada `i` toma el bit `i` del número de combinación (**LSB-first**).
- Para las entradas 0–5 la palabra es un patrón fijo (`0xAAAA…`, `0xCCCC…`, …);
  para las demás es toda ceros o toda unos según el bloque.
- Con menos de 6 entradas hay un solo bloque y las combinaciones se repiten
  dentro de él; solo cuentan los primeros `2^n` carriles.

`lane_bits(words, k)` devuelve el bit `k` de cada palabra: la forma de
desempaquetar un vector.

## 4. Las tres funciones de uso

| Función | Qué hace |
|---------|----------|
| `simulate(c, v)` | `simulate_batch` con un solo vector |
| `simulate_batch(c, vs)` | Comprueba **todas** las longitudes (`InputVectorLengthMismatch` sin simular nada), compila una `Netlist`, empaqueta de 64 en 64 y desempaqueta |
| `simulate_exhaustive(c)` | Si `n > 20` → `ExhaustiveInputTooLarge`; compila una vez y recorre `exhaustive_blocks` |

`simulate` compila el circuito en cada llamada. Para muchos vectores hay que
usar `simulate_batch`, o `eval_block` sobre una `Netlist` propia como hacen el
verificador y el optimizador.

## 5. Coste

Medido con `performance_baseline.rs` (`--release`, cadena OR/AND):

| Tabla exhaustiva | Antes (Etapa 1) | Ahora (Etapa 2) |
|------------------|-----------------|-----------------|
| 16 entradas | 0,65 s | 8 ms |
| 20 entradas | 13,6 s | 0,13 s |

Casi todo el tiempo que queda es crear el millón de `InputVector` /
`OutputVector` que devuelve la tabla, no evaluar compuertas.

## 6. Tests

- Unitarios: 2 en `evaluation.rs` (cada primitiva en sus carriles; los bloques
  enumeran todas las combinaciones) y 2 en `prng.rs`.
- Integración: `simulate.rs` (12), `simulate_batch.rs` (5), `adders.rs`.
- `differential.rs`: 300 circuitos aleatorios contra un evaluador ingenuo
  independiente (tabla completa, lotes de 130 vectores y vector único).
- `golden.rs`: tabla de verdad y métricas de cada fixture válido, grabadas con
  el simulador anterior.
