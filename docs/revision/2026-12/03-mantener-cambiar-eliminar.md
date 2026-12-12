# 03 — Mantener / cambiar / eliminar

Veredicto por componente. "Cambiar" indica **qué** cambia; el **cómo** está en
[04](04-arquitectura-propuesta.md) y el **cuándo** en [05](05-plan-de-migracion.md).

## Decisiones de diseño (nivel proyecto)

| Decisión | Veredicto | Motivo |
|----------|-----------|--------|
| Reglas R1/R2, principio rector | **Mantener** | Son la razón de ser del proyecto |
| Rust 2024, workspace multi-crate | **Mantener** | Los límites de crate imponen las reglas de dependencia de `docs/02` en compilación |
| `.aoncir` en TOML 1.0.0 | **Mantener** | Legible, estricto, ya probado. Lo binario no hace falta todavía |
| Hash `blake3:<hex>` estructural | **Mantener**, y **añadir** un hash independiente de nombres (decisión D-2) | H-16 |
| Memoria en archivos planos | **Mantener** (con bloqueo y fsync) | Suficiente hasta la Fase 10; SQLite no aporta nada aún |
| Facade `aonix` | **Mantener** | Rutas estables para CLI y tests |
| Documentación `docs/00`–`25` | **Mantener**, separando lo normativo-vigente de la visión futura | H-20; 9 100 líneas para 7 capas implementadas |

## Por crate

### `aonix-core`
| Elemento | Veredicto |
|----------|-----------|
| `GateKind`, `SemanticTag`, `SemanticGroupKind`, identificadores | Mantener |
| `Gate` con campos `pub` | **Cambiar**: campos privados + getters (H-04) |
| `CircuitBuilder::finish` | **Cambiar**: añadir productor único (H-02), toda señal referenciada tiene productor (H-03), validación de grupos sobre el modelo tipado (H-07), detección de ciclos iterativa (H-14) |
| Validación de grupos en `format/aoncir/validate.rs` | **Mover** al modelo; el validador de documento queda solo para lo que es puramente textual (C1/C2 con mensajes precisos) |
| Listas `ORDERED_GROUP_KINDS` / tabla de compatibilidad como `&str` | **Eliminar**: usar `SemanticGroupKind::is_ordered()` y una tabla sobre `SemanticTag` |
| `Circuit` sin meta | **Cambiar**: introducir documento con meta (H-06) y validarlo (H-23) |
| `write()` con placeholders | **Cambiar**: escribir el meta real |
| Hash | Mantener el actual; añadir el canónico independiente de nombres si se aprueba D-2 |
| **Nuevo:** representación compilada del grafo | **Añadir** (H-12, H-13) |

### `aonix-sim`
| Elemento | Veredicto |
|----------|-----------|
| API `simulate` / `simulate_batch` / `simulate_exhaustive` | Mantener como fachada cómoda |
| Implementación (topo-sort por vector, mapas de `String`) | **Reemplazar** por evaluación sobre el grafo compilado, bit-paralela |
| `compute_topological_order` propio | **Eliminar** (lo da el grafo compilado) |
| `MAX_EXHAUSTIVE_INPUT_BITS` | Mantener como **única** constante del workspace (H-15) |

### `aonix-validate`
| Elemento | Veredicto |
|----------|-----------|
| `Action`, `ValidationError`, idea de validar-antes-de-aplicar | Mantener |
| `BuildState` con `String` y búsquedas lineales | **Cambiar**: índices de productor/consumidor; recorridos iterativos |
| `legal_action_kinds` | **Cambiar/ampliar**: enumerar acciones concretas legales (H-19). Puede esperar a la Fase 9, pero el diseño debe permitirlo |
| `finalize()` | Mantener (se beneficia automáticamente de un builder más estricto) |

### `aonix-verify`
| Elemento | Veredicto |
|----------|-----------|
| `Decision`, `VerificationReport`, `FailingCase` | Mantener |
| `TruthTable` | **Cambiar**: añadir `coverage: complete \| partial` de `docs/12` (H-08) |
| `ReferenceFunction(fn)` | **Cambiar**: identificar la función por id de catálogo, como dice `docs/12` (H-09) |
| **Nuevo:** `ReferenceCircuit` | **Añadir** (forma de `docs/12`; D-3) |
| **Nuevo:** tipo `Verified` como prueba de verificación | **Añadir** (H-01) |
| `verify_inputs` que salta entradas sin fila | **Cambiar**: entrada sin valor esperado = error o "don't care" declarado, nunca silencio |

### `aonix-test`
| Elemento | Veredicto |
|----------|-----------|
| Generadores, `SplitMix64`, `run_suite`, `RegressionSuite` | Mantener |
| Ubicación como crate aparte | Decisión D-4 (recomendación: fusionar en `aonix-verify`) |
| Generación exhaustiva como `Vec<Vec<bool>>` | **Cambiar**: generar en bloques de 64 vectores (`u64`), sin materializar 2ⁿ vectores |
| Regresión solo en memoria | **Cambiar**: persistir junto a la memoria de la tarea (cumple de verdad el criterio de Fase 5) |
| Casos límite genéricos | Mantener; ampliar por familia (`docs/22`) en la Fase 7 |

### `aonix-eval`
| Elemento | Veredicto |
|----------|-----------|
| `Metrics`, `CostWeights`, `compare`, `is_strictly_better` | Mantener |
| Cálculo propio de productores/niveles/alcance (recursivo) | **Reemplazar** por consultas al grafo compilado |
| `DEFAULT_RANKING` | **Corregir** a lo que dice `docs/13`/`docs/19`, o corregir la norma (D-5) (H-11) |

### `aonix-memory`
| Elemento | Veredicto |
|----------|-----------|
| Layout `<root>/<name>/<params>/{active, history/, experimental/}` | Mantener |
| Archivo histórico antes del reemplazo, dedupe por hash | Mantener |
| `promote(key, &Circuit)` | **Cambiar**: `promote(key, Verified<…>, ranking)`; rechazar si la interfaz (puertos, orden, etiquetas) difiere del activo (H-01) |
| `write_atomic` con `active.tmp` fijo, sin fsync, sin lock | **Cambiar** (H-18) |
| Guardar con `write()` sin meta | **Cambiar**: guardar el documento con meta real, `predecessor` y `status` (H-06) |

### `aonix-opt`
| Elemento | Veredicto |
|----------|-----------|
| `TransformId` (espejo de `docs/23`), trait `Transform`, bucle a punto fijo, `OptReport` | Mantener |
| `Working` (copia del circuito sin grupos) | **Reemplazar** por edición sobre el grafo compilado que conserve grupos y etiquetas (H-05) |
| "Primera oportunidad" por transformación | **Cambiar**: enumerar oportunidades y probar la siguiente si una se rechaza (H-17) |
| `equivalence.rs` (PRNG propio, límite 16) | **Eliminar**: usar la simulación bit-paralela compartida y el límite único (H-10, H-15) |

### `aonix-cli`
| Elemento | Veredicto |
|----------|-----------|
| Subcomandos actuales | Mantener |
| `mem promote <file>` | **Cambiar**: exigir la spec (o el `task_id`) y verificar antes de promover |
| Parseo manual de argumentos | Mantener (sin añadir dependencia mientras sean < 10 subcomandos) |

### Tests y fixtures
| Elemento | Veredicto |
|----------|-----------|
| Fixtures válidos/inválidos | Mantener todos; **añadir** `multiple_drivers`, `undriven_signal`, y circuitos de 4 y 8 bits |
| Tests de integración en `crates/aonix/tests/` | Mantener; mover a cada crate los que solo prueban ese crate (D-6, opcional) |
| **Nuevo:** test de propiedad `parse(write(c)) == c` sobre circuitos aleatorios | Añadir |
| **Nuevo:** benchmark mínimo (simulación exhaustiva de 16–20 entradas) | Añadir, para medir H-13 antes y después |
| **Nuevo:** CI con `test`, `clippy -D warnings`, `doc -D warnings` | Añadir (H-21) |

## Eliminar (resumen)

- `aonix-sim/src/simulation/topological_order.rs` (sustituido por el grafo compilado).
- Cálculos de grafo privados en `aonix-eval`, `aonix-opt/rewrite.rs`, `aonix-validate/state.rs`.
- `aonix-opt/src/equivalence.rs` (PRNG y límite duplicados).
- Listas de cadenas en `format/aoncir/validate.rs` que duplican enums.
- Filas duplicadas de `progreso.md`.

Nada de lo eliminado pierde funcionalidad: todo pasa a una única implementación.
