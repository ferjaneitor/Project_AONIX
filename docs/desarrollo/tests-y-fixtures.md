# Tests y fixtures

Total: **233 tests** = 131 unitarios (dentro de cada crate) + 102 de
integración (en `crates/aonix/tests/`).

## Tests unitarios por crate

| Crate | Tests | Ubicación |
|-------|-------|-----------|
| `aonix-core` | 84 | `#[cfg(test)] mod tests` en cada archivo de `circuit_model/` y `format/aoncir/` |
| `aonix-validate` | 12 | `action.rs`, `state.rs` |
| `aonix-eval` | 8 | `metrics.rs`, `compare.rs` |
| `aonix-sim` | 7 | `evaluation.rs`, `topological_order.rs` |
| `aonix-memory` | 6 | `store.rs` (directorios temporales) |
| `aonix-verify` | 5 | `spec.rs` (`verify.rs` no tiene tests propios) |
| `aonix-test` | 5 | `generators.rs`, `prng.rs` (`suite.rs` se prueba en integración) |
| `aonix-opt` | 4 | `optimize.rs` |
| `aonix`, `aonix-cli` | 0 | — |

## Tests de integración (`crates/aonix/tests/`)

| Archivo | Tests | Qué prueba |
|---------|-------|------------|
| `parse_valid.rs` | 13 | Cada fixture válido se carga con la estructura esperada |
| `parse_invalid.rs` | 13 | Cada fixture inválido falla con **la variante exacta** de `AonixError` |
| `validate_semantic.rs` | 11 | Reglas de grupos semánticos (A1–A7, B1–B2) |
| `semantic_groups_model.rs` | 9 | Grupos en el modelo tipado |
| `roundtrip.rs` | 15 | `parse(write(c))` es estructuralmente igual a `c` |
| `hash.rs` | 5 | Estabilidad e invariancias del hash canónico |
| `simulate.rs` | 12 | Simulación de un vector sobre los fixtures |
| `simulate_batch.rs` | 5 | Lotes y tabla de verdad exhaustiva |
| `phase2_pipeline.rs` | 6 | Acciones → `finalize` → verificación; rechazo de XOR |
| `phase3_evaluator.rs` | 4 | Métricas del full adder; orden canónico < redundante |
| `phase4_memory.rs` | 1 | Ciclo completo de promoción, reemplazo, dedupe, rechazo e histórico |
| `phase5_testing.rs` | 5 | Suites combinadas, regresión, reproducibilidad |
| `phase6_optimizer.rs` | 3 | Redundante → canónico; CSE; solo AND/OR/NOT |

Cobertura que **falta** (ver [hallazgos](../revision/2026-12/02-hallazgos.md)):
ningún circuito de más de 3 entradas; sin tests de propiedad sobre circuitos
aleatorios; sin benchmarks; sin tests de la CLI; sin concurrencia en memoria.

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
| Referencias e identificadores | `dangling_signal`, `duplicate_identifier`, `gate_input_references_output_port` (C1), `gate_output_collides_with_port` (C2) |
| Grupos semánticos | `group_duplicate_id`, `group_unknown_kind`, `group_member_not_found`, `group_width_mismatch`, `group_missing_bit_position`, `group_duplicate_bit_position`, `group_noncontiguous_bit_position`, `group_tag_inconsistency`, `group_undeclared_reference` |
| Formato | `unknown_field`, `unsupported_format_version` |

Faltan (Etapa 1 del plan): `multiple_drivers`, `undriven_signal`.

## Añadir un fixture

1. Copiar uno parecido de `tests/data/` (o `tests/data/invalid/`).
2. Si es inválido, poner en la cabecera un comentario `#` con la regla que rompe.
3. Añadir el test en el archivo de integración correspondiente:
   - válido → `parse_valid.rs` (y `simulate.rs` / `roundtrip.rs` si aplica);
   - inválido → `parse_invalid.rs`, comprobando la **variante exacta** del error.
4. Si el fixture representa una regla nueva, documentarla en el `interno.md`
   del subsistema afectado.
