# 02 — Hallazgos

Severidad:

- **S1 — Crítico:** rompe una regla absoluta o el principio rector, o acepta como
  válido algo que no lo es.
- **S2 — Alto:** pérdida de información, resultado incorrecto en casos
  plausibles, o bloquea fases siguientes.
- **S3 — Medio:** rendimiento, duplicación o deuda que encarece todo lo demás.
- **S4 — Bajo:** documentación, higiene.

Cada hallazgo indica si fue **comprobado** (reproducido ejecutando la CLI o un
programa de prueba contra la librería, 2026-12-11) o **leído** (deducido del
código).

## Resumen

| Id | Sev. | Estado | Título | Se resuelve en |
|----|------|--------|--------|----------------|
| H-01 | S1 | Comprobado | La memoria promueve circuitos sin verificar | ✅ Etapa 4 |
| H-02 | S1 | Comprobado | Varias compuertas pueden producir la misma señal | ✅ Etapa 1 |
| H-03 | S1 | Comprobado | Señal declarada sin productor se acepta y luego falla | ✅ Etapa 1 |
| H-04 | S1 | Comprobado | Campos `pub` de `Gate` permiten saltarse la aridad | ✅ Etapa 1 |
| H-05 | S2 | Comprobado | El optimizador borra los grupos semánticos | ✅ Etapa 1 |
| H-06 | S2 | Comprobado | `[meta]` se pierde en todo el pipeline | ✅ Etapas 3 y 4 |
| H-07 | S2 | Leído | Grupos semánticos validados solo desde TOML | ✅ Etapa 1 |
| H-08 | S2 | Comprobado | Una tabla de verdad parcial da PASA | ✅ Etapa 4 |
| H-09 | S2 | Leído | La especificación no es serializable | ✅ Etapa 4, Fases 7 y 12 |
| H-10 | S2 | Leído | Equivalencia del optimizador muestreada sobre 16 entradas, por debajo de docs/07 | ✅ Etapa 5 |
| H-11 | S2 | Leído | Ranking por defecto distinto de la norma | ✅ Etapa 4 |
| H-12 | S3 | Leído | Lógica de grafo implementada cinco veces | ✅ Etapas 2 y 5; el validador conserva su índice del circuito parcial |
| H-13 | S3 | Comprobado | Rendimiento: 11,8 s para 20 entradas | ✅ Etapa 2 |
| H-14 | S3 | Comprobado | Recursión sin límite | ✅ Etapas 1 y 2, Fase 14 |
| H-15 | S3 | Leído | Constantes y PRNG duplicados | ✅ Etapa 2 |
| H-16 | S3 | Comprobado | El hash depende de los nombres internos | ✅ Etapa 6 |
| H-17 | S3 | Leído | El optimizador se atasca con la primera oportunidad | ✅ Etapa 5 |
| H-18 | S3 | Leído | Memoria sin bloqueo, temporal fijo, sin fsync | ✅ Etapa 6 |
| H-19 | S3 | Leído | No hay lista explícita de acciones legales | ✅ Fase 9 |
| H-20 | S4 | Leído | Documentación desalineada | ✅ Etapa 0 (salvo el mapeo de docs/02, anotado en su bloque de estado) |
| H-21 | S4 | Leído | Sin CI | ✅ Etapa 0 (falta la primera ejecución) |
| H-22 | S4 | Leído | Todos los tests de integración en la facade | D-6 |
| H-23 | S2 | Comprobado | `[meta]` no se valida | ✅ Etapa 3 |
| H-24 | S3 | Comprobado | Hash sin `predecessor`, contra docs/21 | ✅ Etapa 0 (D-10) |
| H-25 | S2 | Comprobado | El oficial activo puede tener señales muertas | ✅ Etapa 4 |
| H-26 | S3 | Leído | Reglas de etiquetas de docs/24 sin aplicar | 🟡 Fase 14: niveles, un reloj y categoría 8; faltan endianness y avisos |
| H-27 | S4 | Comprobado / leído | Contradicciones dentro de la norma | ✅ Etapa 0 (ranking: D-5) |
| H-28 | S4 | Comprobado | Clippy no está limpio (15 avisos) y el toolchain no está fijado | ✅ Etapa 0 |
| H-29 | S4 | Comprobado | El código no está formateado con `rustfmt` | ✅ Fase 14; el CI lo exige |
| H-30 | S4 | Leído | `docs/21 §gates` no coincide con el código | ✅ D-12 aplicada |
| H-31 | S3 | Visto una vez | La partida completa falló una vez en los tests y no se ha podido repetir | ✅ mecanismo probable corregido (T-64) |
| H-32 | S3 | Medido | La lista explícita de acciones crece con el cuadrado de las señales | ✅ T-62 |

Total: 30 hallazgos — 4 críticos (S1), 9 altos (S2), 10 medios (S3), 7 bajos (S4).
16 comprobados ejecutando.

---

## S1 — Críticos

### H-01. La memoria promueve circuitos sin verificar
`crates/aonix-memory/src/store.rs:106` — `promote_with_ranking` solo compara
métricas. No recibe especificación, no llama al verificador y no comprueba que
el candidato tenga la misma interfaz que el activo.

Tampoco comprueba que el candidato no falle pruebas que el activo supera
(regresión, `docs/13` regla 27).

**Comprobado:** promover `two_input_and` sobre la clave `one_bit_full_adder`
devuelve `Replaced`; el activo pasa a tener 2 entradas y 1 compuerta, y el full
adder queda archivado. Viola el principio rector ("si no pasa, no entra"), la
regla 6 de dependencias de `docs/02`, las puertas 1–2 de `docs/13` y V.3/V.4 de
`docs/19`.

**Resuelto (Etapa 4):** `promote` exige un `Verified`, que solo crea
`certify` con todas las entradas probadas; la memoria rechaza además puertos o
función distintos de los de la versión oficial.

### H-02. Varias compuertas pueden producir la misma señal
`CircuitBuilder::finish` (`circuit.rs`) no comprueba productor único. El mapa
`señal → compuerta` se construye con `insert`, así que la última gana en
silencio (`circuit.rs:355`, y lo mismo en `topological_order.rs`,
`metrics.rs`, `rewrite.rs`).

**Comprobado:** un `.aoncir` con `g1 = AND(a,b) → s` y `g2 = OR(a,b) → s` pasa
`validate` y su tabla de verdad es la de OR; la AND se ignora. El validador de
acciones sí lo impide (`SignalAlreadyProduced`), pero el parser no.

**Resuelto (Etapa 1):** `finish` devuelve `MultipleDrivers`.

### H-03. Una señal declarada sin productor se acepta y luego explota
El builder comprueba que las referencias apunten a señales **declaradas**, no a
señales **producidas**.

**Comprobado:** salida asignada a una señal `s` sin compuerta → `validate` dice
"valid"; `truth-table` falla con `undefined identifier referenced: "s"`.
Un `Circuit` construido con éxito debe ser siempre simulable.

**Resuelto (Etapa 1):** `finish` devuelve `UndrivenSignal`.

### H-04. La garantía de tipos de R2 tiene una puerta trasera
`Gate` tiene todos sus campos `pub` (`gate.rs:115-118`). Cualquier crate puede
escribir `Gate { kind: And, inputs: vec![], .. }` sin pasar por `Gate::new`,
o mutar `gate.inputs` después. El simulador indexa `inputs[0]`/`inputs[1]`
sin comprobar → pánico. La aridad estricta, presentada como garantía "a nivel
de tipos", no lo es. (El **tipo** de compuerta sí está blindado: no se puede
crear un XOR.)

**Comprobado:** una AND con 0 entradas construida así pasa
`CircuitBuilder::finish()`; `simulate` entra en pánico con
`index out of bounds` en `evaluation.rs:181`.

**Resuelto (Etapa 1):** campos privados con getters; `inputs_mut` no puede
cambiar la aridad.

---

## S2 — Altos

### H-05. El optimizador borra los grupos semánticos
`crates/aonix-opt/src/rewrite.rs:16` — `Working` no tiene campo de grupos y
`into_circuit` (`:44`) nunca llama a `add_semantic_group`. Cualquier circuito
con buses/flags sale del optimizador sin ellos, con otro hash, y así se
guardaría en memoria. No lo detecta ningún test porque los fixtures optimizados
no tienen grupos. Viola `docs/24` §U.3 (conservación bajo optimización).

**Comprobado:** `bus_passthrough_two_bit` + 1 compuerta muerta tiene 2 grupos;
tras `optimize` (que elimina la compuerta muerta, `improved = true`) tiene 0.

**Resuelto (Etapa 1):** el optimizador conserva los grupos y no borra la
compuerta de una señal agrupada. Queda (leído, para la Etapa 5): una señal con
etiqueta y sin grupo puede desaparecer al fusionarse con otra sin etiqueta
(docs/24 §U.3).

La pérdida de etiquetas quedó cerrada en la Etapa 5.

### H-06. `[meta]` se pierde en todo el pipeline
`Circuit` no transporta `[meta]`; `write()` emite placeholders fijos
(`write.rs:62`: `name = "unnamed_circuit"`, `level = 0`). Como la memoria
guarda con `write()`, **todo `active.aoncir` pierde nombre, versión, nivel,
`task_id`, `predecessor`, `status` y autor**. Rompe la trazabilidad que exige
`docs/19` (V.6) y `docs/25`, y la regla operativa 2 de `docs/03`
(`predecessor`).

**Comprobado:** tras promover el full adder, `active.aoncir` contiene
`name = "unnamed_circuit"`.

**Resuelto en parte (Etapa 3):** `parse_document` / `write_document` conservan
`[meta]` y `[layout]`, y `aonix-cli canon` los usa. La memoria sigue escribiendo
con `write` (meta genérico) hasta que reciba el documento verificado (Etapa 4).

La memoria escribe el meta real desde la Etapa 4.

### H-07. Los grupos semánticos solo se validan desde TOML
Las reglas A1–A7, B1–B2 (`format/aoncir/validate.rs`) operan sobre
`AoncirDocument` (cadenas), no sobre el modelo. Un circuito construido con
`CircuitBuilder` (validador de acciones, optimizador, futuros agentes) puede
tener grupos incoherentes sin error (`circuit.rs:191` los guarda sin mirar).
Además el catálogo está duplicado: tipos de grupo como `&str`
(`validate.rs:37`) frente a `SemanticGroupKind`, y la tabla de compatibilidad
etiqueta↔grupo como texto (`validate.rs:245`) frente a `SemanticTag`. **Leído.**

**Resuelto (Etapa 1):** `validate_groups` se ejecuta en `finish`; las listas de
cadenas se eliminaron.

### H-08. Una tabla de verdad parcial "PASA"
`verify_truth_table` solo evalúa las filas presentes; `verify_inputs`
(`verify.rs:49`) salta en silencio las entradas sin fila. Una tabla con 1 fila
de 8 posibles da PASA. `TruthTable::is_complete()` existe pero nadie lo usa.

La norma ya resuelve la semántica: `docs/12` define
`TruthTable { rows, coverage: complete | partial }`. El código no tiene el campo
`coverage`, así que no distingue una tabla parcial declarada de una incompleta
por error.

**Comprobado:** full adder contra una tabla con 1 fila → `decision = Pass`,
`cases_evaluated = 1`.

**Resuelto (Etapa 4):** `TruthTable` declara su `coverage`; una tabla
incompleta que no se declara parcial es `IncompleteTruthTable`.

### H-09. La especificación no es serializable
`ReferenceFunction` envuelve un `fn(&[bool]) -> Vec<bool>`. Las tareas de la
Fase 7 (`docs/12`, `docs/20`) necesitan specs que se puedan guardar, cargar y
auditar. Bloquea la Fase 7. **Leído.**

`docs/12` define cinco formas de `Specification`: `TruthTable`,
`PropertyList`, `ReferenceFunction { impl: software_function_id }` (una
función **identificada en un catálogo**, no un puntero), `ReferenceCircuit
{ circuit_hash }` y `TemporalSpec`. El código implementa 2 de 5, y
`ReferenceFunction` como puntero a función.

**Resuelto en parte (Etapa 4):** `ReferenceCircuit` es un `.aoncir`, así
que la especificación se puede guardar. Faltan un formato de archivo para las
tablas y las funciones por id de catálogo (Fase 7).

### H-10. Equivalencia del optimizador: solo muestreo sobre 16 entradas
`equivalence.rs:14,16` — exhaustiva hasta 16 entradas, después 4 096 vectores
aleatorios. PROGRESS y `docs/15` hablan de "doble garantía"; la parte
"algebraica" es confianza en el código de cada transformación, no una
comprobación. Para un sumador de 8 bits (17 entradas) la garantía ya es
probabilística. Además 4 096 vectores **incumplen** los mínimos de `docs/07`
(§Umbrales: 5 000 para 17–20 bits, 10 000 para 21–24, 20 000 para 25–32,
50 000 + dirigidas por encima). **Leído.**

**En parte (Etapa 2):** la comprobación es exhaustiva hasta 20 entradas. Por
encima sigue muestreando 4 096 vectores sin declararlo.

**Resuelto (Etapa 5):** muestra con los mínimos de docs/07 y declarada en el
informe (`Guarantee::Sampled`).

### H-11. El ranking por defecto contradice la norma
`compare.rs:32`: `GateCount, Depth, DeadSignals, Reuse`.
`docs/13` §28 y `docs/19`: `gate_count, depth, dead_signals, fan_out_max, …`.
PROGRESS afirma "alineado con docs/19". Además la memoria siempre usa el
ranking por defecto, no el `ranking_order` de la tarea. **Leído.**

**Resuelto (Etapa 4):** el ranking por defecto es el de la norma.

---

## S3 — Medios

### H-12. La lógica de grafo está implementada cinco veces
"Señal → productor", alcanzabilidad, orden topológico y niveles se recalculan
por separado, todos con `BTreeMap<&str|String, …>`:

| Dónde | Qué recalcula |
|-------|---------------|
| `aonix-core` `circuit.rs:352` | productores + DFS de ciclos (recursivo) |
| `aonix-sim` `topological_order.rs` | productores + Kahn |
| `aonix-eval` `metrics.rs:154` | productores + niveles (recursivo) + alcanzabilidad |
| `aonix-opt` `rewrite.rs` | productores + alcanzabilidad |
| `aonix-validate` `state.rs:121,129` | productor por búsqueda lineal + alcance recursivo |

Cada copia es una oportunidad de divergencia (H-02 aparece en cuatro de ellas).

**Resuelto en parte (Etapa 2):** simulador, evaluador, verificador y
equivalencia usan `Netlist`. Quedan las copias de `aonix-opt/src/rewrite.rs`
(Etapa 5) y `aonix-validate/src/state.rs`; la del builder es necesaria, porque
se ejecuta antes de que exista un `Circuit`.

La copia del optimizador desapareció en la Etapa 5.

### H-13. Rendimiento: el simulador no escala a lo que promete el roadmap
`simulate` (`evaluation.rs:54`) recalcula el orden topológico y construye
mapas de `String` **por cada vector**. `simulate_exhaustive` con 20 entradas =
~1 millón de ordenaciones. La equivalencia del optimizador hace 2·2ⁿ
simulaciones **por candidato**. `aonix-test` materializa 2²⁰ `Vec<bool>`.

**Comprobado** (build `--release`, cadena AND/OR de n entradas y n−1 compuertas):

| Medida | Tiempo |
|--------|--------|
| Tabla exhaustiva, 12 entradas (4 096 filas) | 23 ms (5,7 µs/vector) |
| Tabla exhaustiva, 16 entradas (65 536 filas) | 0,55 s (8,4 µs/vector) |
| Tabla exhaustiva, 20 entradas (1 048 576 filas) | **11,8 s** (11,3 µs/vector) |
| `optimize`, 16 entradas, 2 pasos aceptados | **2,5 s** |

El coste por vector crece con el tamaño (mapas de `String`). Una evaluación
compilada bit-paralela procesa 64 vectores por recorrido de compuertas, sin
mapas; cuánto mejora se medirá en la Etapa 2 con estas mismas pruebas.

Desde la Etapa 0 la medición está en el repo (`performance_baseline.rs`):
0,67 s (16 entradas), 13,8 s (20 entradas), `optimize` de 16 entradas 2,8 s.

**Resuelto (Etapa 2):** 16 entradas 8 ms (antes 0,65 s); 20 entradas 0,13 s
(antes 13,6 s); `optimize` de 16 entradas 2 ms (antes 2,8 s).

### H-14. Recursión sin límite
DFS de ciclos (`circuit.rs:352`), `gate_level` (`metrics.rs:154`) y
`BuildState::reaches` son recursivos: un circuito con una cadena de decenas de
miles de compuertas (escala CPU, Fase 13) desbordaría la pila. **Leído.**

**Resuelto en parte (Etapa 1):** la detección de ciclos es iterativa (con
50 000 compuertas encadenadas desbordaba la pila). Quedan `gate_level`
(evaluador, Etapa 2) y `BuildState::reaches` (validador).
`gate_level` se eliminó en la Etapa 2; queda solo la del validador.

### H-15. Constantes y PRNG duplicados
- Límite exhaustivo: `20` en `aonix-sim`, `20` en `aonix-test`
  (`generators.rs:8`), `16` en `aonix-opt`.
- SplitMix64: en `aonix-test/src/prng.rs` y copiado inline en
  `aonix-opt/src/equivalence.rs`.

**Resuelto (Etapa 2):** un límite (`MAX_EXHAUSTIVE_INPUT_BITS`) y un
`SplitMix64`, ambos en `aonix-sim`.

### H-16. El hash depende de los nombres internos
Decisión documentada en `hash.rs`, pero con efectos que no lo están: dos
circuitos idénticos salvo el nombre de una señal interna no se deduplican en
memoria, y "el full adder redundante se optimiza al canónico con el mismo hash"
(PROGRESS, Fase 6) funciona solo porque el fixture reutiliza los mismos
nombres. Para agentes (IA, búsqueda) que inventan nombres, la deduplicación
será prácticamente nula.

**Comprobado:** el full adder con una señal interna renombrada tiene otro hash;
promoverlo sobre el original no da `AlreadyActive` sino `RejectedNotBetter`
(empate de métricas) y se guarda como copia en `experimental/`.

**Resuelto (Etapa 6):** la memoria deduplica por `hash_form`; el hash
canónico no cambia.

### H-17. El optimizador se atasca con la primera oportunidad
Cada transformación devuelve solo la primera oportunidad que encuentra. Si esa
se rechaza (no mejora), en la siguiente iteración vuelve a encontrar la misma y
las demás oportunidades de esa transformación nunca se prueban. Hoy no se nota
porque las 4 transformaciones siempre reducen compuertas; con De Morgan o
reasociación (catálogo de `docs/23`) sí. **Leído.**

**Resuelto (Etapa 5):** `apply(circuito, omitir)` y el bucle prueba cada
oportunidad.

### H-18. Memoria: concurrencia y durabilidad
- Leer-comparar-escribir no es atómico como conjunto: dos `promote`
  simultáneos pueden perder un histórico. `docs/11` Fase 10 exige episodios
  concurrentes sin carreras.
- El temporal es siempre `active.tmp`: dos escritores lo pisan.
- Sin `fsync` antes del `rename`.
- `historical(key, hash_hex)` no valida `hash_hex` (rutas tipo `../`). Hoy no
  lo expone la CLI.

**Resuelto (Etapa 6):** bloqueo por clave, `sync_all` antes del `rename` y
validación del hash que se usa como ruta. No se sincroniza el directorio (no
es posible en Windows).

### H-19. El validador de acciones no da "la lista explícita"
`legal_action_kinds` (`state.rs:302`) devuelve tipos (`CreateGate`, …), no
acciones concretas. `docs/08` y `docs/16` piden la lista enumerable que la IA
elegirá. Además no existe acción para reasignar una salida ni para deshacer.

---

## S4 — Bajos

### H-20. Documentación desalineada
- `proyecto/progreso.md` (antes `docs/PROGRESS.md`), líneas 73-75: filas de Fases 5, 6 y 7 duplicadas como "pendiente".
- Criterios de aceptación del roadmap rebajados sin anotarlo: Fase 2 pedía
  construir y verificar `four_bit_full_adder` (se hizo con half adder y full
  adder de 1 bit); Fase 5 pedía `eight_bit_full_adder` (se hizo con AND y full
  adder de 1 bit); Fase 6 pedía `four_bit_full_adder` redundante (se hizo con
  1 bit).
- `docs/11` sigue diciendo "Fase 0 en curso" y lista decisiones "a negociar
  antes de Fase 1" ya tomadas.
- `docs/02` propone 14 crates; el workspace real tiene otra partición.

**Cerrado (Etapa 7):** los criterios se re-ejecutaron a 4 y 8 bits.

### H-21. Sin CI
Las afirmaciones "clippy y doc sin warnings" dependen de que alguien lo
ejecute a mano.

### H-22. Todos los tests de integración viven en la facade
Para probar `aonix-memory` hay que compilar los 10 crates. No es grave, pero
ralentiza el ciclo y oculta qué crate rompe qué.

---

## Añadidos en la segunda pasada (comparación norma ↔ código)

### H-23. `[meta]` no se valida en absoluto
`MetaSection` solo exige que existan `name`, `version` y `level`; ningún valor se
comprueba. Incumple `docs/21` (§meta y validaciones 5, 6, 7, 15, 16),
`docs/13` reglas 12–13 y `docs/14` L3 causas 10–11.

**Comprobado:** `inverter.aoncir` con `name = "XOR Gate!"`,
`version = "no-es-semver"`, `level = 999`, `parameters = { width = -5 }`,
`status = "cualquier_cosa"`, `hash_canonical = "sha1:no-coincide"` y
`predecessor = "blake3:inexistente"` → `validate` dice "valid". Todos los
fixtures llevan `hash_canonical = "blake3:placeholder"`.

**Severidad S2.** Hoy el meta se descarta (H-06), así que no corrompe nada; en
cuanto se conserve, dejará entrar valores sin sentido en memoria.

**Resuelto (Etapa 3):** `MetaSection::validate` y comprobación del hash
declarado; los fixtures llevan su hash real. Sin comprobar: `created_at`,
`level`, `predecessor` y la regla de prefijo derivado (T-27).

### H-24. El hash no incluye `predecessor`, pero docs/21 dice que sí
`docs/21` (§meta y garantía 4) dice que el hash se calcula "sobre la topología
abstracta y el campo `predecessor`". `docs/03`, `docs/19` y el código
(`hash.rs`) lo calculan solo sobre la topología.

**Comprobado:** cambiar `predecessor` no cambia el hash.

Es una contradicción **dentro de la norma**. Incluir `predecessor` haría que el
mismo circuito tuviera hashes distintos según su historia, lo que rompe la
deduplicación de `docs/19`. Ver decisión D-10. **Severidad S3.**

### H-25. La versión oficial activa puede tener señales muertas
`docs/03` regla 8 y `docs/13` regla 26: el oficial activo no tiene señales
muertas. La memoria no lo comprueba.

**Comprobado:** el propio test `phase4_memory.rs` instala como **primer oficial
activo** `one_bit_full_adder_redundant` (1 señal muerta) y la promoción lo
acepta (`InstalledFirst`). **Severidad S2.**

**Resuelto (Etapa 4):** la memoria nunca instala como oficial un circuito
con señales muertas.

### H-26. Reglas de etiquetas semánticas sin aplicar
De `docs/24`:
- C.2 (etiquetas solo legales a partir de cierto nivel: `clock` ≥ 11,
  `address_bus` ≥ 12…): no se comprueba; el código no conoce el nivel.
- "A lo sumo un `clock` por circuito" y coherencia de endianness entre grupos
  relacionados: no se comprueban.
- U.2 (coherencia familia → etiqueta, como warning): no hay canal de warnings.
- Categoría 8 (`opcode_bit`, `register_index_bit`, `immediate_bit`,
  `program_counter_bit`, `memory_word_bit`, `pc_increment_signal`) y el tipo de
  grupo `instruction_bus`: la norma los lista; el parser los **rechaza**
  (`SemanticTag` tiene 26 de las 33 etiquetas). `clock_edge_marker` se rechaza
  correctamente (reservada).

**Leído.** **Severidad S3** (afecta a niveles ≥ 11).

### H-27. Contradicciones dentro de la norma
| Tema | Un documento dice | Otro documento / el código |
|------|-------------------|----------------------------|
| Circuitos sin compuertas | `docs/21` validación 3: al menos 1 `[[gates]]` | El fixture `pass_through.aoncir` (0 compuertas) es válido y tiene tests |
| Hash y `predecessor` | `docs/21`: lo incluye | `docs/03`, `docs/19`, código: no (H-24) |
| Ranking por defecto | `docs/13`, `docs/19`: `…, fan_out_max, …` | Código: `…, reuse` (H-11) |
| Borrar señal | `docs/08` `delete_dead_signal`: "no alcanzable desde ninguna salida" | Código: "sin productor ni consumidor" (más estricto) |
| Borrar compuerta | `docs/08`: válido si la rotura se compensa "en el mismo batch" | Código: solo si nadie consume su salida; no hay batches |
| Campos de puerto | `docs/21` P.2: `semantic_tag` y `group` **obligatorios** (pueden ser `""`) | Parser: opcionales, `""` por defecto |
| Límite exhaustivo de Fase 2 | `docs/11`: N ≤ 12 por defecto | Código: 20 |
| Estado de Fase 0 | `docs/11`: "en curso" | Cerrada |
| Decisiones "pendientes" | `docs/03`, `docs/05`, `docs/11`, `docs/17`: representación física y almacenamiento pendientes | Tomadas: TOML (T-01), archivos planos (T-09) |

**Comprobado** (fixture `pass_through`, hash con `predecessor`); resto
**leído**. **Severidad S4**, pero cada fila necesita que alguien decida qué lado
manda (decisión D-11).

**Resuelto (Etapa 0, 2026-12-11):** corregidos docs/03, 05, 08, 11, 17 y 21.
Queda la fila del ranking por defecto, que se decide con D-5 (Etapa 4).

### H-28. Clippy no está limpio y el toolchain no está fijado
`progreso.md` y el README dicen "clippy sin warnings". Con el toolchain
instalado hoy (`rustc 1.89.0`, `clippy 0.1.89`) hay **15 avisos
`collapsible_if`** (Clippy propone usar `if let … && …`, permitido en la edición
2024): `circuit.rs:233, 386`, `metrics.rs:98, 164, 182, 193`, `store.rs:279`,
`rewrite.rs:83, 92`, `transform.rs:95, 96`, `topological_order.rs:50`,
`tests/roundtrip.rs:166, 254, 255`.

No había `rust-toolchain.toml`, así que el resultado dependía de la versión de
Rust de cada máquina. **Comprobado.** **Severidad S4.**

**Resuelto (Etapa 0, 2026-12-11):** corregidos los 15 avisos, declarado
`rust-version = "1.89"` y fijado `1.89.0` en el workflow de CI. En local no
hay `rust-toolchain.toml`: obligaría a descargar otro toolchain.

### H-29. El código no está formateado con `rustfmt`
`cargo fmt --all -- --check` marca diferencias en 39 archivos anteriores a la
Etapa 0. No hay `rustfmt.toml`. Consecuencia: un `cargo fmt` global mezclaría
un diff enorme con cualquier cambio, y el CI no puede exigir formato. Arreglo:
un commit que solo formatee, antes de la Etapa 1. **Comprobado.**
**Severidad S4.**

### H-30. Reglas de `docs/21 §gates` que no coinciden con el código
- Regla 5: permite que la salida de una compuerta sea un puerto de salida; el
  código lo rechaza (C2, `gate_output_collides_with_port`).
- Regla 8: prohíbe ids de compuerta `xor*`, `nand*`, `nor*`, `xnor*`; no se
  comprueba.
- La norma no dice que una señal tenga un solo productor, aunque ahora se exige.

**Leído.** **Severidad S4.** Ver D-12.

---

### H-31. Fallo intermitente sin reproducir
El 2026-12-12, `every_task_can_be_solved_at_its_best_known_size_and_all_levels_pass`
falló una vez al ejecutar todo el workspace. El mensaje se perdió por un filtro
de la salida. No ha vuelto a fallar en 25 ejecuciones seguidas, 120 simultáneas
ni 13 del workspace completo. No hay carpetas temporales compartidas. **Sospecha sin
comprobar:** el `rename` sobre un archivo que Windows tiene abierto un instante.
Si reaparece: guardar la salida completa antes de tocar nada.

**Actualización:** la sospecha se ha provocado a propósito (`held_files.rs`): con
el destino abierto sin compartir el borrado, el guardado fallaba con «Acceso
denegado» (código 5). Los tres sitios que sustituyen archivos usan ahora
`replace_file`, que reintenta durante un segundo (T-64). Como el mensaje de
aquella vez se perdió, **no está demostrado** que fuera esta la causa: si vuelve
a fallar, se reabre.

### H-32. La lista de acciones legales es cuadrática
`AND`/`OR` admiten cualquier par de señales: con 5 000 compuertas y una señal
libre son 25 millones de acciones (8 s en release). Enumerarlas es lo que pide
[08](../../subsistemas/validador/08-acciones-y-recompensas.md); para circuitos
de cientos de compuertas (~40 000 acciones con 200) una IA necesitará una forma
compacta (fuentes × salidas libres). Cambiarlo es una decisión de interfaz.

**Resuelto (T-62):** `AgentState` describe las compuertas posibles como
`new_gate` (fuentes × señales libres, con lo que cada una no puede leer) y las
asignaciones como `open_outputs` × fuentes. Con 200 compuertas el estado ocupa
menos de 30 kB. `BuildState::legal_actions` sigue dando la lista completa, y un
test comprueba que ambas dicen lo mismo.

---

## Lo que está bien (y no hay que tocar)

- `GateKind` cerrado y parseo de tipos de compuerta por lista blanca.
- Identificadores validados en el constructor (`snake_case`).
- Parser estricto con `deny_unknown_fields` y versión de formato exacta.
- Fixtures inválidos: uno por regla de rechazo, con nombre descriptivo.
- Orden de puertos como contrato de los vectores; convención LSB-first.
- Hash `blake3` con prefijo de algoritmo y preimagen documentada.
- Promoción con archivo histórico append-only antes del reemplazo.
- Reportes de verificación con casos fallidos concretos.
- Optimizador que compara siempre contra el **original**, no contra el paso
  anterior (evita deriva acumulada).
