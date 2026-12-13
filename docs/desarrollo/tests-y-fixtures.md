# Tests y fixtures

Total: **452 tests** = 149 unitarios (dentro de cada crate) + 300 de
integración (en `crates/aonix/tests/`, `crates/aonix-cli/tests/` y
`crates/aonix-reference/tests/`) + 3 doctests, más 9 marcados `#[ignore]` (6
mediciones de rendimiento, la regeneración de la tabla dorada, la de la
computadora de referencia y el test de GPU).

## Tests unitarios por crate

| Crate | Tests | Ubicación |
|-------|-------|-----------|
| `aonix-core` | 87 (+1 doctest) | `#[cfg(test)] mod tests` en cada archivo de `circuit_model/` y `format/aoncir/` |
| `aonix-validate` | 12 | `action.rs`, `state.rs` |
| `aonix-eval` | 9 | `metrics.rs`, `compare.rs` |
| `aonix-sim` | 4 | `evaluation.rs`, `prng.rs` |
| `aonix-memory` | 8 (+1 doctest) | `store.rs` (directorios temporales) |
| `aonix-verify` | 8 (+1 doctest) | `spec.rs`, `generators.rs` (`verify.rs` y `suite.rs` se prueban en integración) |
| `aonix-opt` | 4 | `optimize.rs` |
| `aonix-coord` | 1 | `computer.rs`: cualquier semilla cabe en el registro de una entrega |
| `aonix-reference` | 9 | `blocks.rs` (cada bloque contra su función, en el tiempo) y `programs.rs` |
| `aonix`, `aonix-cli`, `aonix-curriculum`, `aonix-trans-human`, `aonix-trans-ai` | 0 | Se prueban en integración |

`aonix-vis` tiene 2 tests unitarios (la letra) y `aonix-viewer` 5 (PNG, opciones, shader,
circuito de ejemplo) más 1 que necesita GPU:
`cargo test -p aonix-viewer -- --ignored`.

## Tests de integración (`crates/aonix/tests/`)

| Archivo | Tests | Qué prueba |
|---------|-------|------------|
| `hermetic_core.rs` | 10 | Todo circuito construido se puede simular; grupos coherentes y conservados; cadenas largas, también acción a acción |
| `document.rs` | 8 | Meta y layout sobreviven a reescribir; hash real; reglas de `[meta]`; los ejemplos de docs/21 cargan |
| `differential.rs` | 5 | 300 circuitos aleatorios contra un evaluador ingenuo; el verificador informa los fallos en orden |
| `golden.rs` | 1 (+1 ignorado) | Tabla de verdad y métricas de cada fixture, iguales a las grabadas en `data/golden.txt` |
| `certification.rs` | 8 | Tablas completas y parciales, circuito de referencia, `Verified`, límite exhaustivo |
| `adders.rs` | 3 | Sumadores generados de 1, 4 y 8 bits: ida y vuelta por texto y aritmética correcta |
| `performance_baseline.rs` | 6 (ignorados) | Tiempos de la tabla exhaustiva, del optimizador (H-13), de las acciones, de las secuencias y de la computadora de referencia (32, 256 y 1 024 bytes de memoria) |
| `parse_valid.rs` | 13 | Cada fixture válido se carga con la estructura esperada |
| `parse_invalid.rs` | 21 | Cada fixture inválido falla con **la variante exacta** de `AonixError` |
| `validate_semantic.rs` | 11 | Reglas de grupos semánticos (A1–A7, B1–B2) |
| `semantic_groups_model.rs` | 9 | Grupos en el modelo tipado |
| `roundtrip.rs` | 15 | `parse(write(c))` es estructuralmente igual a `c` |
| `hash.rs` | 7 | Estabilidad e invariancias del hash canónico |
| `simulate.rs` | 12 | Simulación de un vector sobre los fixtures |
| `simulate_batch.rs` | 5 | Lotes y tabla de verdad exhaustiva |
| `phase2_pipeline.rs` | 6 | Acciones → `finalize` → verificación; rechazo de XOR |
| `phase3_evaluator.rs` | 4 | Métricas del full adder; orden canónico < redundante |
| `phase4_memory.rs` | 7 | Ciclo completo; puertos o función distintos; señales muertas; meta y linaje; archivo alterado |
| `phase5_testing.rs` | 5 | Suites combinadas, regresión, reproducibilidad |
| `optimizer_fidelity.rs` | 4 | Se prueba la siguiente oportunidad; las etiquetas no se pierden; sumador redundante de 4 bits; garantía declarada |
| `recertification.rs` | 3 | Criterios originales: sumador de 4 bits por acciones y en memoria; de 8 bits con todas las suites y regresión en disco |
| `curriculum.rs` | 22 | Catálogo; las 74 tareas resueltas (el 13 entregando la referencia) y los catorce niveles superados; avance, errores, progreso, memoria, explicaciones, tareas anchas y secuenciales |
| `aonix-cli/tests/play.rs` | 3 | El binario jugado por `stdin` y `explain` |
| `agent.rs` | 10 | La lista legal coincide con el validador y con lo que describe el estado; estado sin respuesta y sin crecer al cuadrado; la correctitud domina; el registro se reproduce; tareas con memoria |
| `coordinator.rs` | 10 | Sumador de 4 bits con el agente de búsqueda; 8 episodios a la vez; agente por flujos; corte por rechazos; tarea de 33 entradas; fallo de la memoria; los niveles 11–13 |
| `protocol.rs` | 9 | El contrato con el proyecto de la IA: una respuesta por línea, episodios seguidos, abandono y errores; `problems`, `try`, `submit`, `game` (sin perder lo que otra orden guardó) y niveles cerrados |
| `aonix-cli/tests/run.rs` | 8 | El binario como coordinador, `serve`, `submit` y simulador secuencial; errores que no destruyen nada |
| `temporal.rs` | 8 | Latch y flip-flop en dos fases, oscilador, un anillo sin calma, cables inválidos, verificación por secuencias, estado, `[temporal]` y la CPU de ejemplo |
| `timed.rs` | 9 | El simulador con retardo de 1: en `t = 0` todo vale 0, una compuerta tarda 1, energía, calma, lazos sin compuertas |
| `computer_run.rs` | 7 | El mundo: arranque, saludo de cuatro fases, `done`, salidas que no bajan, límites de tiempo, compuertas y programa |
| `computer_problems.rs` | 6 | Problemas, entradas reproducibles por semilla, casos límite y fallos con entrada, esperado y obtenido |
| `computer_submit.rs` | 10 | Entregas: versión, historia, premio frente a la referencia, carpetas incompletas sin tocar nada, entregas a la vez, niveles en orden |
| `aonix-reference/tests/acc8.rs` | 3 (+1 ignorado) | La referencia resuelve el nivel 13 con varias semillas, también con 256 bytes de memoria; lo guardado es lo generado |
| `visual.rs` | 5 | Un nodo por compuerta y puerto, disposición determinista sin solapes ni cables sobre nodos, valores, conos, camino crítico |
| `fuzz_parser.rs` | 4 | Archivos dañados y órdenes aleatorias: nunca un fallo; los registros se reproducen |
| `tag_levels.rs` | 5 | Etiquetas según el nivel, un solo reloj, endianness única y sin espacios de nombres |
| `viewer.rs` | 8 | El visor sin ventana: triángulos, colores por valor, cámara, clics, animación, comparación, caminos y reproducción |
| `optimizer_laws.rs` | 5 | Cada ley del optimizador en su circuito mínimo |
| `fuzz_optimizer.rs` | 1 | 600 circuitos aleatorios: ninguna reescritura cambia el comportamiento y las nueve se aplican |
| `held_files.rs` | 1 | Guardar con el archivo abierto por otro programa (solo Windows) |
| `explain.rs` | 6 | Las descripciones coinciden con el simulador y las causas citadas bastan, en circuitos aleatorios |
| `phase6_optimizer.rs` | 3 | Redundante → canónico; CSE; solo AND/OR/NOT |

Cobertura que **falta** (ver [hallazgos](../revision/2026-12/02-hallazgos.md)):
con más de 6 entradas solo hay los sumadores generados (9 y 17 entradas) y las
cadenas de medición; la CLI prueba `play`, `run`, `serve`, `simulate` y
`explain`, no `validate`, `hash`, `canon`, `truth-table` ni `mem`.

## Circuitos generados (`crates/aonix/tests/common/mod.rs`)

| Función | Qué construye |
|---------|---------------|
| `ripple_carry_adder(bits)` | Sumador con acarreo en cadena, 13 compuertas por bit, con grupos `operand_a`, `operand_b` y `sum` |
| `adder_reference::<N>` | La suma aritmética con la que se verifica ese sumador |
| `gate_chain(inputs, double_negation)` | Cadena OR/AND de `inputs - 1` compuertas, con un `NOT(NOT x)` opcional |
| `random_circuit(seed)` | Circuito acíclico aleatorio: 1–9 entradas, hasta 39 compuertas, 1–4 salidas |

`data/golden.txt` solo se regenera cuando cambia un fixture:
`cargo test -p aonix --test golden -- --ignored`.

## Fixtures válidos (`crates/aonix/tests/data/`)

| Archivo | Entradas | Salidas | Compuertas | Grupos | Para qué sirve |
|---------|---------|---------|-----------|--------|----------------|
| `pass_through.aoncir` | 1 | 1 | 0 | 0 | Salida conectada directamente a una entrada |
| `inverter.aoncir` | 1 | 1 | 1 | 0 | Caso mínimo con una compuerta |
| `inverter_with_opaque_sections.aoncir` | 1 | 1 | 1 | 0 | Las 4 secciones opacas se aceptan y no alteran el circuito ni el hash |
| `two_input_and.aoncir` | 2 | 1 | 1 | 0 | AND |
| `two_input_or.aoncir` | 2 | 1 | 1 | 0 | OR |
| `bus_passthrough_two_bit.aoncir` | 2 | 2 | 2 | 2 | Grupos ordenados con `bit_position`; también tiene secciones opacas |
| `multiplexer_2_to_1.aoncir` | 3 | 1 | 4 | 0 | Mux 2:1 (ejemplo completo de docs/21) |
| `one_bit_full_adder.aoncir` | 3 | 2 | 13 | 0 | Full adder canónico (6 AND / 3 OR / 4 NOT, profundidad 6) |
| `one_bit_full_adder_redundant.aoncir` | 3 | 2 | 14 | 0 | El anterior + 1 compuerta muerta; para evaluador, memoria y optimizador |

## Fixtures inválidos (`crates/aonix/tests/data/invalid/`)

Uno por regla de rechazo; el nombre dice qué rompe. Cada uno lleva un
comentario `#` que explica el motivo.

| Grupo | Fixtures |
|-------|----------|
| R2 — tipos de compuerta prohibidos | `kind_xor`, `kind_nand`, `kind_nor`, `kind_xnor` |
| Aridad | `arity_and_one_input`, `arity_and_three_inputs`, `arity_or_three_inputs`, `arity_not_two_inputs`, `arity_not_zero_inputs` |
| Referencias e identificadores | `dangling_signal`, `duplicate_identifier`, `gate_input_references_output_port` (C1), `gate_output_collides_with_port` (C2), `multiple_drivers`, `undriven_signal` |
| Grupos semánticos | `group_duplicate_id`, `group_unknown_kind`, `group_member_not_found`, `group_width_mismatch`, `group_missing_bit_position`, `group_duplicate_bit_position`, `group_noncontiguous_bit_position`, `group_tag_inconsistency`, `group_undeclared_reference` |
| Formato | `unknown_field`, `unsupported_format_version` |
| `[meta]` | `meta_invalid_name`, `meta_reserved_name`, `meta_invalid_version`, `meta_invalid_status`, `meta_invalid_parameter`, `hash_mismatch` |

## Añadir un fixture

1. Copiar uno parecido de `tests/data/` (o `tests/data/invalid/`). Los válidos
   declaran su hash real: tras editar uno, `aonix-cli hash <archivo>` (con
   `hash_canonical = ""` mientras tanto) da el nuevo.
2. Si es inválido, poner en la cabecera un comentario `#` con la regla que rompe.
3. Añadir el test en el archivo de integración correspondiente:
   - válido → `parse_valid.rs` (y `simulate.rs` / `roundtrip.rs` si aplica);
   - inválido → `parse_invalid.rs`, comprobando la **variante exacta** del error.
4. Si el fixture representa una regla nueva, documentarla en el `interno.md`
   del subsistema afectado.
