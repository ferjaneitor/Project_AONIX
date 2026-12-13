# AONIX — Registro de progreso (PROGRESS.md)

> **Léeme primero en cada sesión nueva.** Este archivo es el historial vivo del
> desarrollo: dónde se dejó el trabajo, qué está hecho y verificado, qué falta,
> y cómo comprobar el estado. Se actualiza con **cada modificación relevante**.
> La verdad normativa del *diseño* vive en `docs/00`–`docs/25`; este archivo es
> la verdad del *avance de implementación*.

---

## Estado actual (resumen)

- **Fase del roadmap:** Fases 1–13 **implementadas** y la primera tanda de la 14
  (niveles 0–13 jugables con `aonix-cli play`; visor Vulkan `aonix-viewer`). La
  [revisión estructural](../revision/2026-12/00-README.md) está aplicada. El CI
  de `master` está en verde; el trabajo posterior está en ramas sin fusionar
  (ver [handsoff](../../handsoff.md) §3).
- **Estructura:** **workspace Cargo multi-crate** (16 crates).
- **Salud (2026-12-13, `rustc 1.89`):** `cargo build`, `cargo test --workspace`
  (**452 tests** en verde, 9 ignorados), `cargo clippy -D warnings` y
  `cargo doc -D warnings` limpios.
- **Reglas absolutas:** R2 (solo AND/OR/NOT) blindada por tipos, en el tipo de
  compuerta y en su aridad. R1 (2D) aún no tiene representación geométrica que
  imponer.

### Cómo verificar (un solo bloque)

```bash
cargo build --workspace
cargo test  --workspace            # 452 tests, 0 fallos
cargo clippy --workspace --all-targets -- -D warnings   # 0 warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps   # 0 warnings
# CLI:
cargo run -q -p aonix-cli -- hash        crates/aonix/tests/data/one_bit_full_adder.aoncir
cargo run -q -p aonix-cli -- truth-table crates/aonix/tests/data/one_bit_full_adder.aoncir
```

---

## Mapa del workspace

```
Cargo.toml                      # workspace virtual (resolver 3, edición 2024)
crates/
├── aonix-core/                 # Capas 1–3: circuit_model + format/aoncir (lib aonix_core)
│   └── src/circuit_model, src/netlist, src/format/aoncir (parse, validate, write, hash, schema, document)
├── aonix-sim/                  # Capa 5: simulación (lib aonix_sim) → depende de aonix-core
│   └── src/simulation (evaluation), src/prng
├── aonix-validate/             # Capa 4: validador de acciones (action, state, validate)
├── aonix-verify/               # Capas 6 y 8: verificador y suites (spec, report, verify, generators, suite)
├── aonix-eval/                 # Capa 7: evaluador estructural (metrics, compare)
├── aonix-memory/               # Capa 9: memoria canónica/histórica flat-file (store)
├── aonix-opt/                  # Fase 6: optimizador estructural (transform, optimize, equivalence)
├── aonix/                      # Crate paraguas (facade): re-exporta circuit_model/format/simulation/validate/verify/eval/memory/testing/opt
│   └── tests/ + tests/data/    # tests de integración + fixtures .aoncir
└── aonix-cli/                  # Binario `aonix` (CLI) → depende de la facade
```

Decisión de estructura: las capas 4, 6–15 tendrán su propio crate (`aonix-validate`,
`aonix-verify`, `aonix-eval`, `aonix-memory`, …) a medida que se implementen. La
facade `aonix` mantiene estables las rutas `aonix::circuit_model`, `aonix::format`,
`aonix::simulation` para tests y CLI.

---

## Estado por fase (roadmap docs/11)

| Fase | Nombre | Estado |
|------|--------|--------|
| 0 | Fundación documental | ✅ completa |
| 1 | Núcleo lógico mínimo | ✅ **completa y verificada** |
| 2 | Validador de acciones + verificador exhaustivo | ✅ completa y verificada (re-certificada a tamaño original el 2026-12-11) |
| 3 | Evaluador estructural | ✅ **completa y verificada** |
| 4 | Memoria canónica e histórica | ✅ **completa y verificada** (flat-file) |
| 5 | Pruebas escalables | ✅ completa y verificada (re-certificada a tamaño original el 2026-12-11) |
| 6 | Optimizador estructural | ✅ completa y verificada, MVP (re-certificada a tamaño original el 2026-12-11) |
| 7 | Currículo y tareas (0–5) | ✅ completa y verificada |
| 8 | Traducción humana | ✅ completa y verificada |
| 9 | Traducción para IA | ✅ completa y verificada |
| 10 | Coordinador central | ✅ completa y verificada |
| 11 | Visualización 2D Vulkan | ✅ completa y verificada |
| 12 | Niveles avanzados / ALU (6–10) | ✅ completa y verificada |
| 13 | Temporalidad / CPU mínima (11–13) | ✅ completa y verificada |
| 14 | Robustecimiento y benchmarks | 🟡 continua; primera tanda hecha |

### Detalle Fase 1 (sub-fases)

| Sub-fase | Entregable | Estado |
|----------|-----------|--------|
| 1.A | Modelo de datos (circuit_model) | ✅ |
| 1.B | Parser `.aoncir` + schema | ✅ |
| 1.C | Validación documental | ✅ |
| 1.D | Writer canónico | ✅ |
| 1.E | Simulador vector único | ✅ |
| 1.F | Simulación por lotes + exhaustiva (tabla de verdad 2ⁿ) | ✅ |
| 1.J | Hash canónico `blake3:<hex>` + CLI | ✅ |

Los **3 criterios de aceptación de Fase 1** (roadmap) se cumplen: full adder simulado
sobre las 8 combinaciones da la tabla correcta; un nodo ≠ AND/OR/NOT falla el parser
con error explícito; mismo `.aoncir` ⇒ mismo hash canónico.

---

## Decisiones del usuario pendientes (bloquean fases concretas)

- **Backend Vulkan** (`ash` / `wgpu` / `vulkano`) — Fase 11. Requiere GPU/display.
- **Licencia** del proyecto.

Decididas: **estructura = workspace multi-crate** (hecho); **cadencia = autónoma y
encadenada, con verificación exhaustiva y este historial por cada cambio**.

---

## Bitácora (entradas, más reciente arriba)

### 2026-12-13 — Entrega 1 de la computadora: el nivel 13 de punta a punta
Rama `computadora-entrega-1`, según el [diseño](diseno-computadora.md) y su
[plan](plan-computadora-entrega-1.md). Simulador con retardo de 1 por compuerta
(`Timed`), energía y calma; `Sequential` en dos fases sobre él (los niveles
11–12 ganan términos de consenso y las piezas del antiguo 13). El mundo enciende
una computadora, le pasa el programa y los bytes por un saludo de cuatro fases y
mide; problemas `eco`, `suma` y `maximo`; bloques con compuertas y la referencia
humana 1 (`aonix-reference`, máquina de acumulador de 8 bits); entregas con
versión, historia y premio; órdenes `problems`, `try`, `submit` y `game` y
`aonix-cli submit`; niveles en orden. Medido y con límites fijados (T-85): la
referencia verifica el nivel en 1,1 s. Al medir apareció un fallo de la
referencia con más de 128 bytes de memoria (el byte de longitud), corregido con
su test. Decisiones T-70…T-85.

### 2026-12-12 — Solo Rust
Se quitan los dos scripts de `tools/` (Python), la página HTML de `aonix-cli
view` con su JavaScript y el texto WGSL del visor: los *shaders* se construyen
como estructuras de `naga` y un test los valida sin GPU (T-69). Comprobado
dibujando en la GPU, a PNG y en la ventana. Los bloques de estado de los
documentos se editan ahora a mano.

### 2026-12-12 — La IA va aparte: protocolo `serve`
`aonix-cli serve` atiende a otro programa en JSON por líneas, muchos episodios
por proceso, con lista de tareas y versión del protocolo (T-68). El cliente de
ejemplo se ha ejecutado contra el binario; 6 procesos sobre la misma carpeta
dejaron 600 registros de 600. De paso, el número del registro ya no se busca
probando desde 1.

### 2026-12-12 — Optimizador: coste cuadrático corregido
Las reglas que miran quién lee cada señal recorrían el circuito entero por cada
operando. Ahora lo indexan una vez por llamada: un circuito de 600 compuertas y
14 entradas pasa de 2,4 s a 1,1 s.

### 2026-12-12 — F.1 y fuzzing del optimizador
Las cadenas de una misma compuerta se rotan cuando eso baja la profundidad. Un
test pasa 600 circuitos aleatorios por el optimizador y exige que ninguna
reescritura cambie el comportamiento y que las nueve reglas se hayan aplicado; el
fuzzing de agentes incluye ahora tareas con memoria.

### 2026-12-12 — H-26: endianness y espacios de nombres
No hacía falta código: solo existe LSB en la posición 0, el parser no admite un
campo para cambiarlo y no hay espacios de nombres registrados. Fijado con dos
tests (T-67). Quedan los avisos de U.2.

### 2026-12-12 — Visor: caminos y reproducción de intentos
Clic derecho en una entrada traza lo que alcanza (y, con una salida elegida, el
camino entre ambas). `aonix-viewer <intento.aonclg>` reproduce la construcción
línea a línea con las flechas (T-66). Comprobado con capturas; a la letra del
visor le faltaban `/` y `>`.

### 2026-12-12 — Optimizador: absorción, De Morgan y factorización
Cuatro reglas nuevas (A.2 por tabla de verdad, C.2, D.2 y D.4) que cubren 12 de
las 25 transformaciones del catálogo (T-65). Cada una con su circuito mínimo en
`optimizer_laws.rs`; el verificador sigue comparando contra el original.

### 2026-12-12 — H-31: guardar con el archivo abierto por otro
Provocado a propósito: Windows rechaza el `rename` si otro programa tiene abierto
el destino (antivirus, indexador). Progreso, memoria y regresiones reintentan
ahora durante un segundo (T-64). No está demostrado que fuera la causa del fallo
visto una vez.

### 2026-12-12 — Tareas con memoria para agentes y coordinador
`EpisodeTask.goal` puede ser una máquina de referencia: el agente ve los cables
y la definición, pregunta `spec` y prueba `run` paso a paso, y `stop` verifica
todas las secuencias (T-63). El registro guarda el `.aoncir` con `[temporal]`.
Todas las soluciones de los niveles 11–13 se juegan y reproducen en un test.

### 2026-12-12 — H-32: el estado de la IA crece con el circuito
La lista de acciones legales crecía con el cuadrado de las señales. Ahora
`AgentState` las **describe**: `new_gate` (fuentes × señales libres) y
`open_outputs` × fuentes (T-62). La lista completa sigue existiendo y un test
compara ambas en episodios aleatorios. Con 200 compuertas el estado ocupa menos
de 30 kB.

### 2026-12-12 — Todo en `master`, CI en verde
- `master` avanzó hasta `29a1d9c` (etapas 0–7 y fases 7–14).
- Primera ejecución del CI: formato, tests, clippy y doc pasan en Windows con
  Rust 1.89.0 ([ejecución](https://github.com/ferjaneitor/Project_AONIX/actions/runs/48991449683)).
  Con esto se cierra la Etapa 0.

### 2026-12-12 — Fase 11 completada: visor Vulkan
- `aonix-viewer` con `wgpu`/`winit`: zoom, desplazamiento, cono, detalle, animación,
  comparación, captura a PNG y medición.
- La escena y la interacción viven en `aonix-vis` y se prueban sin GPU.
- Corregido el enrutado: los cables largos pasaban por encima de compuertas.
- 1 202 nodos a 0,39 ms por cuadro en una RTX 4050 (la meta son 16,7 ms).

### 2026-12-12 — Fase 14: robustez
- *Fuzzing* con semilla del parser, los niveles, las órdenes del juego y las del
  agente: sin fallos, y todo registro se reproduce.
- Corregido: el validador era cúbico y recursivo en cadenas largas (H-14, de más
  de 60 s a 0,8 s); `view` podía sobrescribir un circuito; `simulate` ignoraba
  argumentos de más; un fallo de memoria se perdía del registro y un disco lleno
  habría creado archivos sin fin.
- Reglas de etiquetas por nivel y categoría 8 (H-26); D-12 en `docs/21`.
- Anotados sin resolver: un fallo intermitente visto una vez (H-31) y el tamaño
  cuadrático de la lista de acciones (H-32).
- Mediciones (release): tabla de 20 entradas 81 ms; 5 000 compuertas acción a
  acción 12 ms; listar sus 25 millones de acciones 8 s.

### 2026-12-12 — Fase 13: temporalidad y niveles 11–13
- Circuitos secuenciales como grafo acíclico más cables de realimentación
  declarados en `[temporal]`; ningún elemento de memoria nuevo (R2 intacta).
- Verificación sobre todas las secuencias, recorriendo los pares de estados, con el
  contraejemplo más corto.
- 10 tareas (latches, flip-flops, registros, memoria, contador, decodificador,
  acumulador) y una CPU mínima de ejemplo que ejecuta su programa.

### 2026-12-12 — Fase 12: niveles 6–10
- 20 tareas nuevas: buses, aritmética de 1 a 32 bits, flags y ALU de 4 bits, con
  funciones de referencia por nombre (cierra H-09 para el catálogo).
- Por encima de 20 entradas se comprueba una muestra declarada y la solución no
  entra en la memoria canónica.
- La lista de acciones legales se construye sin validar candidata a candidata: un
  test de 390 s bajó a 9 s.

### 2026-12-12 — Fase 11: visualización (sin Vulkan)
- Crate `aonix-vis`: modelo visual de docs/09, conos, camino crítico, comparación
  y un visor HTML/SVG que no calcula nada (los valores salen del simulador).
- `aonix-cli view`. Comprobado en el navegador con el sumador de 1 bit.
- **No hecho:** el renderizador Vulkan y la meta de 60 FPS.

### 2026-12-12 — Fase 10: coordinador central
- Crate `aonix-coord`: episodio completo (acciones, verificación, optimización,
  segunda verificación, memoria, progreso y `.aonclg`).
- Agente de búsqueda (síntesis de un BDD reducido preguntando la tabla) y agente
  por flujos para personas o programas. `aonix-cli run`.
- El sumador de 4 bits completa el ciclo; 8 episodios a la vez dejan un solo
  oficial y todos sus registros.

### 2026-12-12 — Fase 9: traducción para IA
- Crate `aonix-trans-ai`: estado del agente en TOML, recompensa con la correctitud
  por encima de todo y registro `.aonclg` que se reproduce paso a paso.
- Lista explícita de acciones legales en el validador (H-19) y una sola forma de
  texto para las acciones, compartida con el juego.

### 2026-12-12 — Fase 8: traducción humana
- Crate `aonix-trans-human`: qué calcula un circuito, por qué una salida vale lo que
  vale, qué falló, qué se optimizó y por qué una versión reemplazó a otra.
- `aonix-cli explain`; en el juego, `why <bits>`, las causas del primer fallo y el
  motivo de un reemplazo.

### 2026-12-11 — Fase 7: currículo, niveles 0–5
- Crate `aonix-curriculum`: las 41 tareas en archivos TOML, sesión de juego,
  progreso por agente y condiciones de avance. `aonix-cli play <agente>`.
- Las 41 tareas se resuelven en un test con el número de compuertas declarado;
  los mínimos de las funciones de una salida (hasta 3 entradas) y de las tareas
  de 2 entradas salen de búsqueda exhaustiva; en el resto es la mejor conocida.
- Corregidas dos contradicciones de docs/20 (nivel 1 y nivel 2).

### 2026-12-11 — Etapa 7: criterios originales re-ejecutados
- Fase 2: sumador de 4 bits construido acción por acción y verificado en sus
  512 entradas. Fase 4: promovido, reemplazado y recuperado. Fase 5: sumador
  de 8 bits con exhaustiva del submódulo, aleatoria, casos límite y regresión
  guardada en disco (y además sus 2¹⁷ entradas). Fase 6: sumador redundante de
  4 bits al canónico.
- Nuevo: `RegressionSuite::load` / `save` y `run_recorded_suite`.
- Plan de la revisión cerrado. Quedan: CI sin ejecutar, D-6, D-12, H-19,
  H-26, H-29 y las recursiones y copias de grafo del validador (H-12, H-14).

### 2026-12-11 — Etapa 6: memoria robusta
- La promoción se hace con la clave bloqueada (`File::lock`), con `sync_all`
  antes del `rename`; `historical` solo acepta un hash (H-18).
- `hash_form`: el mismo circuito con otros nombres es `AlreadyActive` (H-16,
  D-2).
- El test de 8 escritores a la vez fallaba antes (un escritor renombraba el
  temporal de otro) y ahora pasa 100 rondas de 100.

### 2026-12-11 — Etapa 5: optimizador fiel
- Las transformaciones editan con `CircuitBuilder::from_circuit` y comparan con
  `aonix_verify::compare_behaviour`; se borraron `rewrite.rs` y
  `equivalence.rs`.
- Una oportunidad rechazada ya no tapa las siguientes (H-17); una etiqueta no
  se pierde al fusionar (docs/24 §U.3); el informe declara si la comparación
  fue exhaustiva o muestreada (D-1, H-10).
- Criterio: un sumador redundante de 4 bits vuelve al canónico (mismo hash).

### 2026-12-11 — Etapa 4: solo lo verificado llega a memoria
- `certify` devuelve `Verified` (campos privados) solo si pasan **todas** las
  entradas; `MemoryStore::promote` solo acepta eso.
- La memoria rechaza además: señales muertas, puertos distintos o una función
  distinta de la oficial. Guarda el meta real con `status` y `predecessor`.
- Especificaciones: `TruthTable` con `coverage` (una tabla incompleta sin
  declararlo es error) y `ReferenceCircuit`.
- `aonix-test` fusionado en `aonix-verify` (D-4); ranking por defecto según
  la norma (D-5); `aonix-cli mem promote … --spec <referencia>`.
- Antes del arreglo, los tests reprodujeron H-01: un circuito impostor con
  los mismos puertos reemplazaba al full adder oficial.
- 281 tests en verde.

### 2026-12-11 — Etapa 3: documento con meta
- `parse_document` / `write_document` con `CircuitDocument`: `[meta]` y
  `[layout]` sobreviven a reescribir; `[metrics]`, `[verification]` y
  `[history]` se descartan (D-7). `parse` y `write` no cambian de firma.
- `[meta]` se valida (nombre, versión, estado, parámetros) y un
  `hash_canonical` declarado debe ser el del circuito (H-23).
- Los fixtures declaran el hash grabado antes del cambio: cargan, luego el
  hash no cambió. `aonix-cli canon` ya no pierde el meta.
- Los ejemplos completos 1 y 2 de docs/21 no cargaban; corregidos, con un
  test que lo exige.
- **Pendiente:** la memoria sigue guardando un meta genérico (Etapa 4).

### 2026-12-11 — Etapa 2: simulador compilado y bit-paralelo
- `aonix-core::netlist::Netlist`: orden topológico, niveles, fan-out y vivos,
  calculados una vez y sin recursión.
- El simulador evalúa **64 vectores por pasada** (`eval_block`); verificador y
  equivalencia del optimizador trabajan sobre bloques; el evaluador lee la
  `Netlist`. Se borró `topological_order.rs` (`compute_topological_order` no
  tenía usuarios externos).
- Un solo límite exhaustivo (20; el optimizador usaba 16) y un solo
  `SplitMix64`, en `aonix-sim`.
- Mismos resultados: tablas y métricas de los fixtures grabadas antes del
  cambio; 300 circuitos aleatorios contra un evaluador ingenuo; métricas
  idénticas al código anterior en 2 000 circuitos aleatorios.
- Rendimiento (`performance_baseline.rs`): tabla de 16 entradas 0,65 s → 8 ms;
  de 20 entradas 13,6 s → 0,13 s (~100×); `optimize` de 16 entradas
  2,8 s → 2 ms.

### 2026-12-11 — Etapa 1: núcleo hermético
- `Gate` con campos privados; `Gate::new` es la única forma de crearla (H-04).
- `CircuitBuilder::finish` exige un solo productor por señal y productor para
  toda señal leída (`MultipleDrivers`, `UndrivenSignal`; H-02, H-03); la
  búsqueda de ciclos ya no es recursiva (parte de H-14: antes desbordaba la
  pila con 50 000 compuertas).
- La validación de grupos pasa del documento TOML al modelo (H-07).
- El optimizador conserva los grupos y las compuertas que producen señales
  agrupadas (H-05, adelantado de la Etapa 5: sin esto, la regla B1 lo rompía).
- `BuildState::with_semantic_groups` para interfaces con grupos.
- TDD: los tests nuevos fallaron antes de cada arreglo. 246 tests en verde.
- Rendimiento sin cambios (mejor de 3: 20 entradas 13,71 s antes, 13,59 s
  después; la máquina varía entre 13,6 y 20,9 s).

### 2026-12-11 — Etapa 0: red de seguridad
- Clippy limpio: corregidos los 15 avisos `collapsible_if` (cambio mecánico) y
  declarado `rust-version = "1.89"` en los 10 crates.
- Generador de sumadores en AND/OR/NOT (`tests/common/mod.rs`) y 3 tests:
  4 bits verificado en las 512 entradas; 8 bits con casos límite y 2 000
  aleatorias. Ambos pasan la ida y vuelta por `.aoncir`.
- Línea base (`performance_baseline.rs`, `--release`): tabla exhaustiva de 16
  entradas 0,67 s, de 20 entradas 13,8 s; `optimize` de 16 entradas 2,8 s.
- Filas duplicadas de la tabla de fases eliminadas y anotado el criterio de 1 bit.
- CI en GitHub Actions (`.github/workflows/ci.yml`, T-17). **Aún no se ha
  ejecutado**: correrá con el primer pull request o push a `master`.
- Norma corregida en docs/03, 05, 08, 11, 17 y 21 (T-18, T-19): el hash no
  incluye `predecessor` y desaparecen las contradicciones, salvo el ranking
  por defecto (D-5).

### 2026-12-11 — Segunda pasada: norma ↔ código, hallazgos reproducidos
- Cada documento normativo (`NN-*.md`) y el glosario llevan al inicio un bloque
  `<!-- estado:inicio -->…<!-- estado:fin -->` con qué está implementado, qué
  no, qué incumple el código y qué texto está desactualizado (decisión D-9,
  aplicada).
- 13 hallazgos reproducidos ejecutando (CLI o programa de prueba fuera del
  repo): entre ellos, una AND reemplaza al full adder en memoria (H-01) y el
  optimizador deja 0 de 2 grupos semánticos (H-05). Línea base: tabla
  exhaustiva de 20 entradas = 11,8 s; `optimize` de 16 entradas = 2,5 s (H-13).
- 6 hallazgos nuevos (H-23 a H-28): `[meta]` sin validar, hash sin
  `predecessor` contra docs/21, oficial activo con señales muertas, reglas de
  etiquetas de docs/24 sin aplicar, contradicciones dentro de la norma, y
  clippy con 15 avisos `collapsible_if` en `rustc 1.89`. Total: 28.
- 2 decisiones nuevas (D-10, D-11). El plan de migración incorpora la
  validación de `[meta]` (Etapa 3) y la regla de señales muertas (Etapa 4).

### 2026-12-11 — Documentación reorganizada por subsistema
- `docs/` pasa de una lista plana a carpetas: `proyecto/`, `arquitectura/`,
  `formatos/{aoncir,aonclg}/`, `subsistemas/<parte>/`, `desarrollo/`,
  `revision/2026-12/`. Índice maestro: [docs/README.md](../README.md).
- Los 28 documentos existentes se movieron con `git mv` conservando su número
  `NN` (identificador estable que cita el código como `docs/NN`). Este archivo
  pasa de `docs/PROGRESS.md` a `docs/proyecto/progreso.md`.
- Nuevo: `README.md` por carpeta y subsistema; `interno.md` con el
  funcionamiento actual de cada crate implementado; `desarrollo/` (comandos,
  inventario de tests y fixtures, convenciones); `proyecto/decisiones.md`.
- Código: solo se actualizaron las rutas `docs/NN-*.md` citadas en comentarios
  (40 líneas). Sin cambios de comportamiento.

### 2026-12-11 — Revisión estructural (solo documentación, sin código)
- Fase 7 **en pausa**. Análisis completo del repositorio en
  [`docs/revision/`](../revision/2026-12/00-README.md): estado real, 22 hallazgos
  (4 críticos: memoria promueve sin verificar, productores múltiples aceptados,
  señales sin productor aceptadas, campos `pub` de `Gate`), veredicto
  mantener/cambiar/eliminar, arquitectura propuesta y plan en 8 etapas.
- Comprobado con la CLI: un `.aoncir` con dos compuertas escribiendo la misma
  señal pasa `validate` y simula como la última; uno con una señal sin
  productor pasa `validate` y falla al simular.
- Pendiente: respuestas del usuario a `docs/revision/2026-12/06-decisiones-abiertas.md`.

### 2026-06-24 — Fase 6: optimizador estructural (MVP)
- **Crate `aonix-opt`** (Fase 6). Catálogo cerrado `TransformId` (espejo docs/23):
  A.1 eliminación de señales muertas, A.3 doble negación `NOT(NOT x)→x`, B.1
  idempotencia `AND(x,x)→x`/`OR(x,x)→x`, E.1 CSE (fusiona gates con mismo kind+inputs,
  conmutativo). trait `Transform` (detector+reescritor puro), `optimize`/`optimize_with`,
  bucle a **punto fijo**, `OptReport`+`OptStep`+`StepOutcome` (log append-only).
- **Doble garantía** (docs/15): algebraica por construcción + **equivalencia diferencial
  contra el circuito original** (`∀v: sim(orig,v)==sim(opt,v)`, exhaustiva ≤16 bits, si no
  muestreo determinista). Una transformación no equivalente (bug) se **descarta**
  (backtracking) — test dedicado lo prueba. Solo se conservan mejoras estrictas
  (`aonix_eval::is_strictly_better`), lo que garantiza terminación.
- **R2/P.1–P.7**: imposible producir XOR/NAND/NOR/XNOR (enum cerrado) ni saltar
  re-verificación; test recorre el resultado y confirma solo AND/OR/NOT.
- Diseño guiado por un **workflow** (3 agentes) que extrajo el catálogo de docs/23 y la
  semántica del pipeline de docs/15/13/19.
- **Integración** (`crates/aonix/tests/phase6_optimizer.rs`): el full adder **redundante
  se optimiza exactamente al canónico** (mismo hash, 14→13 compuertas, 0 muertas); CSE
  fusiona subexpresión duplicada (2→1). Cumple el criterio de aceptación de Fase 6.
- +7 tests (de 226 a 233). Nota doc: módulo `optimize` vs función `optimize` exige
  desambiguar enlaces intra-doc (`[`optimize()`]`).

### 2026-06-24 — Fase 5: pruebas escalables (+ mejoras a lo existente)
- **Crate `aonix-test`** (capa 8): PRNG determinista propio `SplitMix64` (semilla
  explícita), generadores `exhaustive`/`random`/`edge_cases`, `RegressionSuite`
  append-only, y `run_suite` que combina suites contra una `Specification` y entrega
  PASA/FALLA agregado con desglose por suite. El runner elige qué entradas; el
  verificador decide.
- **Mejora a `aonix-verify`:** nuevo primitivo componible `verify_inputs(circuit,
  spec, &[inputs])` + accesores `Specification::{input_arity,output_arity,
  expected_output}`. Lo reusa `aonix-test`.
- **Mejora a `aonix-eval`:** nuevo `Criterion::FanOutMax` (menor es mejor), alineado
  con el `ranking_order` por defecto de docs/19; `DEFAULT_RANKING` sin cambios.
- **Facade** `aonix` re-exporta `aonix::testing` (no `aonix::test`, para no chocar con
  el namespace de tests).
- **Integración** (`crates/aonix/tests/phase5_testing.rs`): suite combinada PASA sobre
  AND y full adder; FALLA con casos concretos sobre spec equivocada; **un caso de
  regresión registrado reaparece automáticamente** en runs posteriores; aleatoria
  reproducible con misma semilla. Cumple el criterio de aceptación de Fase 5.
- +11 tests (de 215 a 226).

### 2026-06-24 — Fase 4: memoria canónica e histórica
- **Crate `aonix-memory`** (capa 9), almacenamiento **flat-file** (decisión por
  defecto). `MemoryStore` con layout `<root>/<name>/<parameters>/{active.aoncir,
  history/<hex>.aoncir, experimental/<hex>.aoncir}`. `CircuitKey` (name+parameters,
  validado [a-z0-9_]). `promote`/`promote_with_ranking` → `PromotionOutcome`
  (InstalledFirst | Replaced | AlreadyActive | RejectedNotBetter).
- Semántica docs/19: **1 oficial activo por (name,parameters)**; promoción **atómica**
  (archiva titular append-only, luego rename atómico del active); reemplazo solo por
  **mejora estricta** (reusa `aonix_eval::is_strictly_better`); **dedupe por hash**
  canónico; histórico recuperable sin pérdida.
- **CLI** `aonix-cli mem <list|show|history|promote>`.
- **Integración** (`crates/aonix/tests/phase4_memory.rs`): ciclo completo con el full
  adder canónico vs redundante — instalar (peor) → reemplazar (mejor, archiva) →
  dedupe → rechazar (peor) a experimental → recuperar histórico sin pérdida. Cumple
  los 3 criterios de aceptación de Fase 4.
- +7 tests (de 208 a 215).
- Nota: `cargo doc` puede fallar con "unresolved import" tras añadir un módulo a la
  facade por fingerprint obsoleto; `cargo clean` completo (no solo `--doc`) lo resuelve.

### 2026-06-23 — Fase 3: evaluador estructural
- **Crate `aonix-eval`** (capa 7): `Metrics` (conteo de compuertas por tipo,
  profundidad lógica / camino crítico, señales muertas, fan-in/out máximos,
  compartición de subexpresiones, costo agregado ponderado con `CostWeights`),
  `evaluate`/`evaluate_with_weights`, y comparador determinista `compare` /
  `default_compare` / `is_strictly_better` con `Criterion` y `DEFAULT_RANKING`
  (orden lexicográfico de docs/13 §28: conteo → profundidad → muertas → reuso;
  empate favorece al titular, docs/19). **El evaluador mide, no decide.**
- **Facade** `aonix` re-exporta `aonix::eval`.
- Fixture nuevo `one_bit_full_adder_redundant.aoncir` (full adder + 1 compuerta
  muerta) para el test del comparador.
- **Integración** (`crates/aonix/tests/phase3_evaluator.rs`): el full adder
  canónico mide 13 compuertas (6 AND/3 OR/4 NOT), profundidad 6, 0 muertas; la
  variante redundante mide 14 compuertas y 1 muerta; el comparador rankea la
  canónica como estrictamente mejor, de forma **estable y reproducible** entre
  corridas (criterio de aceptación de Fase 3).
- Binario renombrado a `aonix-cli` (evita colisión de docs con el crate facade
  `aonix`). Invocar: `cargo run -p aonix-cli -- <subcomando>`.
- +11 tests (de 197 a 208).

### 2026-06-23 — Fase 2: validador de acciones + verificador exhaustivo
- **Crate `aonix-validate`** (capa 4): `Action` (conjunto cerrado de acciones de
  construcción; `Action::create_gate` rechaza XOR/NAND/NOR/XNOR en la capa de
  acción), `BuildState` con las 10 reglas de docs/08 (`validate`/`apply`),
  `legal_action_kinds`, y `finalize` → `Circuit` (re-valida vía `CircuitBuilder`).
  `ValidationError` tipado (nivel L0 de docs/14).
- **Crate `aonix-verify`** (capa 6): `Specification` (`TruthTable` |
  `ReferenceFunction`), verificación **exhaustiva** PASA/FALLA con
  `VerificationReport` (casos evaluados + casos fallidos), reusando el simulador.
  Tope `MAX_EXHAUSTIVE_INPUT_BITS`. `VerifyError` para desajustes de aridad.
- **Facade** `aonix` ahora re-exporta `aonix::validate` y `aonix::verify`.
- **Integración** (`crates/aonix/tests/phase2_pipeline.rs`): se construye un half
  adder acción por acción sin rechazos, se finaliza y se verifica exhaustivamente
  (PASA); el full adder del fixture verifica contra función de referencia (PASA);
  un circuito incorrecto da FALLA con caso concreto; XOR se rechaza. Cumple los
  3 criterios de aceptación de Fase 2 del roadmap.
- Se añadió `Clone` a `AonixError` (todas sus variantes lo admiten).
- +23 tests (de 174 a 197). Nota: tras añadir un `derive`, `cargo doc` puede
  fallar por caché incremental; `cargo clean` lo resuelve.

### 2026-06-23 — Migración a workspace multi-crate
- Reestructurado el crate único en workspace: `aonix-core` (modelo + formato),
  `aonix-sim` (simulación), `aonix` (facade), `aonix-cli` (binario `aonix`).
- Imports del simulador actualizados a `aonix_core::circuit_model`. Enlaces de
  doc corregidos para `cargo doc -D warnings`.
- Tests movidos a `crates/aonix/tests/` (con sus fixtures). Verificado: 174 tests
  verdes, clippy y doc limpios, CLI operativa.

### 2026-06-23 — Cierre de Fase 1
- **Hash canónico** (`crates/aonix-core/src/format/aoncir/hash.rs`):
  `hash_canonical(&Circuit) → "blake3:<hex>"` sobre serialización determinista
  (puertos en orden, señales/gates/grupos canónicos, etiquetas), excluyendo
  meta/layout/verificación. Invariante al orden textual de `[[gates]]`.
- **Simulación por lotes y exhaustiva** (`aonix-sim`): `simulate_batch`,
  `simulate_exhaustive` (guarda `MAX_EXHAUSTIVE_INPUT_BITS = 20`), nueva variante
  `AonixError::ExhaustiveInputTooLarge`.
- **CLI** (`aonix-cli`): `validate | hash | canon | simulate | truth-table`.
- **Higiene:** fix clippy `explicit_auto_deref`; refuerzo C1 (entrada de gate que
  lee puerto de salida) en `CircuitBuilder::finish`; fixtures de déficit de aridad
  (`arity_and_one_input`, `arity_not_zero_inputs`).
- +19 tests (hash, batch/exhaustiva, parser, builder) → de 155 a 174.

---

## Siguiente paso concreto

Fusionar en `master` la rama `relevo-sesion`, que contiene las demás, y ver el
CI. Después, lo que queda de la
[hoja de ruta](11-roadmap.md) y la lista de [handsoff](../../handsoff.md) §5.
