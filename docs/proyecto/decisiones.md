# Registro de decisiones

Cada decisión tiene un identificador, una fecha y dónde está aplicada. Las
decisiones de la revisión de 2026-12 (D-1 … D-9) están detalladas en
[revision/2026-12/06-decisiones-abiertas.md](../revision/2026-12/06-decisiones-abiertas.md).

## Tomadas

| Id | Fecha | Decisión | Motivo | Dónde se aplica |
|----|-------|----------|--------|-----------------|
| T-01 | 2026-06 | `.aoncir` es **texto TOML 1.0.0**, versión de formato `1.0.0` | Legible por humanos, parser estricto disponible (`toml` + `serde`) | `aonix-core/src/format/aoncir`, [docs/21](../formatos/aoncir/21-sintaxis.md) |
| T-02 | 2026-06-23 | **Workspace multi-crate**, un crate por capa | Los límites de crate imponen en compilación las reglas de dependencia de [docs/02](../arquitectura/02-capas.md) | `Cargo.toml` raíz |
| T-03 | 2026-06 | **Aridad binaria estricta**: AND y OR exactamente 2 entradas, NOT exactamente 1 | Métricas honestas; ninguna primitiva "más potente" encubierta | `Gate::new` |
| T-04 | 2026-06 | **Sin constantes lógicas** como referencia de señal | Evita valores "gratis"; las tareas `constant_zero/one` se resuelven con compuertas | `SignalReference` (solo `Port` e `InternalSignal`) |
| T-05 | 2026-06 | Convención **LSB-first**: `bit_position 0` = bit menos significativo; en tablas de verdad la entrada de índice 0 es el bit bajo del contador | Coherencia entre buses, simulación exhaustiva y [docs/24](../formatos/aoncir/24-etiquetas-semanticas.md) | `simulate_exhaustive`, validación A7 |
| T-06 | 2026-06 | Hash canónico **`blake3:<hex>`** sobre el modelo lógico, **dependiente de nombres** internos, excluye `[meta]` y secciones auxiliares | Estable y rápido; la invariancia a renombrado se aplazó | `format/aoncir/hash.rs` |
| T-07 | 2026-06-23 | Orden determinista: `BTreeMap`/`BTreeSet` en todo lo que se itera; desempates por identificador | Determinismo total (filosofía 1 de [docs/00](00-vision.md)) | Todo el workspace |
| T-08 | 2026-06-23 | Binario llamado **`aonix-cli`** (no `aonix`) | Evita colisión de documentación con el crate facade `aonix` | `crates/aonix-cli/Cargo.toml` |
| T-09 | 2026-06-24 | Memoria en **archivos planos** (`active.aoncir`, `history/`, `experimental/`) | Suficiente para la escala actual; sin dependencias | `aonix-memory` |
| T-10 | 2026-06-24 | La facade expone las suites como **`aonix::testing`** | `aonix::test` chocaría con el espacio de nombres de tests | `crates/aonix/src/lib.rs` |
| T-11 | 2026-06-24 | Límite exhaustivo del simulador: **20 entradas** | Evitar explosiones accidentales (2²⁰ ≈ 1 M vectores) | `MAX_EXHAUSTIVE_INPUT_BITS` |
| T-12 | 2026-06-24 | Una optimización solo se acepta con **mejora estricta** y equivalencia **contra el original** | Garantiza terminación y evita deriva acumulada | `aonix-opt/src/optimize.rs` |
| T-13 | 2026-06 | Cadencia de trabajo **autónoma y encadenada**, con verificación exhaustiva y entrada en el progreso por cada cambio | Acordado con el usuario | [progreso.md](progreso.md) |
| T-14 | 2026-12-11 | **Pausa de la Fase 7** hasta cerrar la revisión estructural | Hallazgos críticos en núcleo y memoria | [revision/2026-12](../revision/2026-12/00-README.md) |
| T-15 | 2026-12-11 | Documentación organizada **por subsistema**, conservando el número `NN` de cada documento normativo | Encontrar norma e implementación de cada parte en un mismo sitio | [docs/README.md](../README.md) |
| T-16 | 2026-12-11 | Versión mínima declarada con **`rust-version = "1.89"`**, sin `rust-toolchain.toml` por ahora | El código usa `let` encadenados; fijar la versión exacta descargaría otro toolchain (se hará con el CI, D-8) | `Cargo.toml` de cada crate |
| T-17 | 2026-12-11 | **CI en GitHub Actions** (D-8): tests, clippy y doc sin warnings en `windows-latest` con Rust `1.89.0` | Que la verificación no dependa de ejecutarla a mano | `.github/workflows/ci.yml` |
| T-18 | 2026-12-11 | El hash canónico **no incluye `predecessor`** (D-10) | Si lo incluyera, el mismo circuito tendría hashes distintos según su historia y la deduplicación de docs/19 dejaría de funcionar | [docs/21](../formatos/aoncir/21-sintaxis.md) |
| T-19 | 2026-12-11 | Contradicciones de la norma resueltas según D-11 (circuitos sin compuertas, borrado de señales y compuertas, campos de puerto opcionales, límite exhaustivo 20, decisiones ya tomadas) | Que la norma diga una sola cosa | docs/03, 05, 08, 11, 17, 21 |
| T-20 | 2026-12-11 | Las reglas de grupos semánticos viven en el **modelo** (`CircuitBuilder::finish`); el documento TOML solo comprueba C1/C2 | Un circuito construido sin pasar por el parser tenía grupos sin validar | `circuit_model/semantic_group.rs` |
| T-21 | 2026-12-11 | El optimizador no borra la compuerta de una señal agrupada | El grupo nombraría una señal sin valor | `aonix-opt` |
| T-22 | 2026-12-11 | La forma compilada (`Netlist`) vive en `aonix-core` y es la base de simulador, evaluador, verificador y equivalencia | Una sola implementación de orden, niveles y alcance | `aonix-core/src/netlist.rs` |
| T-23 | 2026-12-11 | Un solo límite exhaustivo (**20**, también para el optimizador) y un solo PRNG, en `aonix-sim` | Había tres límites y dos copias del generador | `aonix-sim` |
| T-24 | 2026-12-11 | Se elimina `compute_topological_order` de la API; el orden se obtiene de `Netlist::gate_ids()` | No tenía usuarios fuera del simulador | `aonix-sim` |
| T-25 | 2026-12-11 | Al reescribir un `.aoncir` se conservan `[meta]` y `[layout]` y se descartan `[metrics]`, `[verification]` y `[history]` (D-7) | Las métricas y la verificación guardadas podrían contradecir al circuito | `format/aoncir/write.rs` |
| T-26 | 2026-12-11 | `parse_document` / `write_document` se **añaden**; `parse` y `write` conservan su firma | Ningún llamador existente se rompe | `aonix-core` |
| T-27 | 2026-12-11 | No se exigen `created_at`, `level` en 0..13, existencia del `predecessor` ni la regla de prefijo derivado | La norma no los cierra o necesitan la memoria | `format/aoncir/document.rs` |
| T-28 | 2026-12-11 | `Verified` solo lo crea `certify`, con cobertura completa; la memoria no acepta otra cosa | La autoridad del verificador se impone con tipos | `aonix-verify`, `aonix-memory` |
| T-29 | 2026-12-11 | Un reemplazo debe computar lo mismo que la versión oficial en todas las entradas; la primera versión define la función de la clave | Un `Verified` contra otra especificación no debe poder cambiar lo que la clave significa | `aonix-memory` |
| T-30 | 2026-12-11 | `aonix-test` se fusiona en `aonix-verify` (D-4); ranking por defecto de la norma (D-5) | Una sola responsabilidad y una sola regla | `aonix-verify`, `aonix-eval` |
| T-31 | 2026-12-11 | `aonix-cli mem promote` toma como especificación un `.aoncir` de referencia (`--spec`) | No hace falta otro formato de archivo hasta que existan las tareas | `aonix-cli` |
| T-32 | 2026-12-11 | El optimizador declara `Guarantee::Exhaustive` o `Sampled { vectors }` (D-1); la muestra usa los mínimos de docs/07 | Sin SAT, por encima de 20 entradas no hay prueba: hay que decirlo | `aonix-verify`, `aonix-opt` |
| T-33 | 2026-12-11 | `Transform::apply(circuito, omitir)` sustituye a `apply_once` | Permite probar cada oportunidad por separado | `aonix-opt` |
| T-34 | 2026-12-11 | Un bloqueo del sistema operativo por clave (`File::lock`); el temporal puede tener nombre fijo | Sin dependencias, sin bloqueos huérfanos | `aonix-memory` |
| T-35 | 2026-12-11 | La memoria deduplica por `hash_form` (D-2) y conserva `hash_canonical` como identidad del archivo | Con agentes que inventan nombres, el hash estructural no deduplica | `aonix-core`, `aonix-memory` |
| T-36 | 2026-12-11 | La regresión se guarda en un archivo de texto, un vector por línea | Legible, sin formato nuevo; el coordinador decidirá dónde vive cada archivo | `aonix-verify/src/suite.rs` |
| T-37 | 2026-12-11 | El catálogo de tareas vive en archivos TOML incluidos en el programa | Se revisan como la norma; la norma pide archivos tipados | `aonix-curriculum/catalog/` |
| T-38 | 2026-12-11 | En los niveles 1–5 la tabla de verdad completa sustituye a las suites y propiedades nombradas | Ninguna tarea pasa de 6 entradas | `aonix-curriculum` |
| T-39 | 2026-12-11 | Resuelta = verificador PASA sin señales muertas; dominada = además dentro del factor de compuertas, que es un criterio de avance | [06](../subsistemas/curriculo/06-sistema-curricular.md) pone el umbral en el avance, no en la tarea | `progress.rs` |
| T-40 | 2026-12-11 | Los mensajes del juego van en inglés, como el resto de la CLI; los nombres de las tareas, como en la norma | Coherencia con el código | `session.rs` |
| T-41 | 2026-12-12 | La tabla reducida es una cobertura por Quine-McCluskey: correcta, no necesariamente mínima; con más de 12 entradas no se tabula | Lo que se promete es describir bien, no minimizar | `aonix-trans-human` |
| T-42 | 2026-12-12 | Una causa cita solo los operandos que bastan para fijar el resultado | Explicación corta y comprobable: cambiando lo no citado la salida no cambia | `why.rs` |
| T-43 | 2026-12-12 | `.aonclg` es TOML (cierra P-03) | Ya es el formato de AONIX y no añade dependencias | `aonix-trans-ai/src/log.rs` |
| T-44 | 2026-12-12 | Se registra también el intento que nunca completó un circuito, sin hash | [04] pide un `.aoncir`; el ciclo de vida de [12] registra los fracasos: manda el segundo | `log.rs` |
| T-45 | 2026-12-12 | La lista legal elige un representante por nombres (`s<n>`, `g<n>`, operandos en orden) | Los nombres son libres: sin esto la lista no sería finita | `validate/state.rs` |
| T-46 | 2026-12-12 | Recompensa: la correcta vale como mínimo 1 y la incorrecta como máximo 0,5 | Jerarquía absoluta de docs/08 | `trans-ai/episode.rs` |
| T-47 | 2026-12-12 | La «búsqueda exhaustiva pequeña» de la norma es la síntesis de un BDD reducido sobre la tabla completa, probando varios órdenes | Enumerar circuitos de 52 compuertas es inviable | `aonix-coord/src/agent.rs` |
| T-48 | 2026-12-12 | La especificación es consultable como caja negra (`spec <bits>`) | docs/16 §3 lo permite; un agente externo lo necesita con más de 6 entradas | `aonix-trans-ai` |
| T-49 | 2026-12-12 | El coordinador no impone niveles cerrados; solo apunta intentos | Un nivel solo se abre cumpliendo sus condiciones | `coordinator.rs` |
| T-50 | 2026-12-12 | El primer visor es HTML/SVG sobre el modelo visual; Vulkan queda pendiente | Elegir backend (P-01) y traer sus dependencias es decisión del usuario; el modelo es independiente del backend | `aonix-vis` |
| T-51 | 2026-12-12 | Las tareas anchas nombran una función de un conjunto cerrado en Rust | Una tabla de 33 o 65 entradas no se puede escribir | `aonix-curriculum/src/reference.rs` |
| T-52 | 2026-12-12 | Por encima de 20 entradas: casos límite y aleatorios con semilla, declarados; no entra en memoria canónica | La memoria exige haberlo comprobado todo | `aonix-verify::check` |
| T-53 | 2026-12-12 | Niveles 6–10 sin factor de compuertas; se supera con todas sus tareas y el 10 pide una señal compartida | docs/06 no fija umbrales numéricos ahí; 88 % de 8 son las 8 | catálogo |
| T-54 | 2026-12-12 | El estado son cables declarados de una salida a una entrada; no hay elemento de memoria | El núcleo sigue siendo acíclico y los flip-flops se construyen con AND/OR/NOT | `[temporal]`, `aonix-sim` |
| T-55 | 2026-12-12 | Los cables se actualizan en orden hasta estabilizarse; si no, es un error | Determinista y sin modelar retardos | `simulation/temporal.rs` |
| T-56 | 2026-12-12 | Se verifica recorriendo todos los pares de estados alcanzables | Demuestra la equivalencia para cualquier secuencia en tareas de este tamaño | `aonix-verify/src/sequence.rs` |
| T-57 | 2026-12-12 | Las tareas secuenciales no entran en memoria canónica ni en el coordinador | La memoria compara funciones combinacionales | `session.rs` |
| T-58 | 2026-12-12 | Las reglas de etiquetas por nivel se aplican a archivos con `[meta]`; un circuito sin ella no tiene nivel | Nivel 0 por defecto significaría «desconocido», y lo escrito debe volver a leerse | `format/aoncir/parse.rs` |
| T-59 | 2026-12-12 | D-12 aplicada: un productor por señal, sin excepción de la regla 5, sin regla 8 | La norma dice lo que el código ya exige | docs/21 |
| T-60 | 2026-12-12 | Vulkan con `wgpu` (solo ese backend) y `winit`, en un crate aparte (`aonix-viewer`) | Menos código `unsafe` que `ash`; nada más arrastra las dependencias. Decidido por el usuario | `aonix-viewer` |
| T-61 | 2026-12-12 | Lo que se ve se decide en `aonix-vis`, sin GPU; el visor solo sube triángulos. Texto y PNG propios | Se prueba sin GPU y no añade más dependencias | `aonix-vis/src/scene.rs` |
| T-62 | 2026-12-12 | El agente recibe las compuertas posibles como producto (`new_gate`: fuentes × señales libres) y las asignaciones como `open_outputs` × fuentes, no como lista | La lista crecía con el cuadrado (H-32); el producto dice exactamente lo mismo y crece con el circuito. Decidido por Claude con autorización general del usuario | `AgentState`, `BuildState::open_signals` |
| T-63 | 2026-12-12 | Las tareas con memoria se juegan por episodios y por el coordinador; a la memoria canónica siguen sin entrar (sustituye la parte del coordinador de T-57) | Es lo que faltaba para que un agente recorra todo el currículo. Decidido por Claude con autorización general del usuario | `Goal::Sequential`, `aonix-coord` |
| T-64 | 2026-12-12 | Sustituir un archivo reintenta un segundo ante «acceso denegado», con una sola función en el crate más bajo que escribe (`aonix-verify`) | Windows rechaza el `rename` mientras otro programa tiene abierto el destino (H-31); `aonix-core` sigue sin tocar el disco | `aonix_verify::replace_file` |
| T-65 | 2026-12-12 | Identidad, aniquilación, absorción y constantes se resuelven con una sola regla por tabla de verdad (A.2, ≤ 16 entradas); solo se escriben aparte las reescrituras que crean compuertas (C.2, D.2, D.4) | Menos código y más alcance que una regla por ley; el verificador sigue comparando contra el original | `aonix-opt/src/transform.rs` |
| T-66 | 2026-12-12 | Un `.aonclg` se reproduce sobre su circuito final: aparece lo que cada línea creó | Dibujar estados a medias pediría una disposición para circuitos incompletos; así se reutiliza la misma escena | `Viewer::replaying` |
| T-67 | 2026-12-12 | La coherencia de endianness y los espacios de nombres no necesitan código: la convención es única y no hay ninguno registrado. Los avisos de U.2 quedan sin hacer | El parser ya rechaza ambos (fijado con tests); U.2 pide la familia del circuito, que el modelo no declara | `tag_levels.rs` |
| T-68 | 2026-12-12 | La IA se hace en **otro proyecto**; AONIX no contiene modelos. Se comunican por JSON por líneas en `stdin`/`stdout` (`aonix-cli serve`), con un número de protocolo | Decidido por el usuario (separarlas). El transporte lo propone Claude: sin puertos ni credenciales, desde cualquier lenguaje, y cada repositorio evoluciona por su cuenta | [protocolo](../formatos/protocolo.md), `aonix-coord/src/protocol.rs` |
| T-69 | 2026-12-12 | El proyecto es **solo Rust**: fuera los scripts de Python, la página HTML con JavaScript (sustituye T-50) y el WGSL del visor, que pasa a `naga` | Decidido por el usuario. TOML, YAML del CI y Markdown se quedan: son datos, configuración y documentación | `aonix-viewer/src/shader.rs` |
| T-70 | 2026-12-12 | La IA lo diseña **todo** (D1): instrucciones, procesador, memoria, cargador, compilador, intérprete y programas. AONIX no fija ningún juego de instrucciones | Decidido por el usuario: la pregunta es qué arquitectura inventaría una IA | [diseño](diseno-computadora.md) §2 |
| T-71 | 2026-12-12 | **Todo con compuertas** (D2), también registros y RAM: no hay elemento de memoria (T-54 sigue en pie) | Decidido por el usuario | `aonix-reference/src/blocks.rs` |
| T-72 | 2026-12-12 | **Cada compuerta tarda 1 unidad** (D3); los cables copian en el mismo instante; en `t = 0` todo vale 0. Un lazo sin compuertas se rechaza | Decidido por el usuario. Los niveles 11–12 pasan a esta física en dos fases: datos primero, `clock` y `enable` después | `aonix-sim/src/simulation/timed.rs`, [temporal](../subsistemas/simulador/temporal.md) |
| T-73 | 2026-12-12 | **Una sola computadora** desde el nivel 13 (D4): cambiarla crea una versión que vuelve a resolverlo todo | Decidido por el usuario | `Coordinator::submit` |
| T-74 | 2026-12-12 | Premio o castigo **frente a diseños humanos** en tamaño, tiempo y energía (D5) | Decidido por el usuario: que aprenda las dos dimensiones, compacto y rápido | `aonix-coord/src/computer.rs` (`reward`) |
| T-75 | 2026-12-12 | **Cada problema decide** el peso del tiempo y de la energía; el tamaño cuenta una vez, para la computadora (D6) | Decidido por el usuario | `level-13.toml` |
| T-76 | 2026-12-12 | Se construye por **rebanadas verticales**: cada entrega es un nivel de punta a punta (D7) | Decidido por el usuario | [plan de la entrega 1](plan-computadora-entrega-1.md) |
| T-77 | 2026-12-12 | Los problemas son «entra esto, debe salir esto», con entradas que AONIX genera con una semilla nueva en cada verificación (D8) | Propuesto por Claude; no se pueden memorizar | `aonix-curriculum/src/problems.rs`, `aonix_verify::inputs` |
| T-78 | 2026-12-12 | El programa entra por el puerto de entrada al encender; la IA construye su cargador y su reloj (D9) | Propuesto por Claude | `aonix_verify::run` |
| T-79 | 2026-12-12 | Energía = cambios de valor de la salida de las compuertas (D10) | Propuesto por Claude | `Timed::energy` |
| T-80 | 2026-12-12 | Las referencias humanas son diseños de libro hechos por Claude con compuertas, generados por código Rust (D11). La IA solo ve cocientes | Propuesto por Claude | `aonix-reference`, [referencia 1](../subsistemas/computadora/referencia-1.md) |
| T-81 | 2026-12-12 | Aprobar un nivel es resolverlo todo bien; la comparación con los humanos premia o castiga, no bloquea (D12) | Propuesto por Claude | `SubmitResult::levels_passed` |
| T-82 | 2026-12-12 | AONIX guarda la historia de las versiones de cada computadora (D13) | Propuesto por Claude | `aonix-data/computers/<agente>/<n>/` |
| T-83 | 2026-12-12 | La computadora se entrega entera, como carpeta; teclear compuerta a compuerta queda para los niveles 0–12 (D14) | Propuesto por Claude: una computadora ocupa megas | `submit` ([protocolo](../formatos/protocolo.md)) |
| T-84 | 2026-12-12 | **Los niveles se abren en orden**, por la partida y por el protocolo (D15) | Decidido por el usuario | `Coordinator::run`, `Coordinator::submit` |
| T-85 | 2026-12-13 | Límites del nivel 13: 1 000 000 unidades por problema, 500 000 de arranque, 1 024 bytes de programa y 20 000 compuertas | Medidos: verificar el nivel con la referencia tarda 1,1 s y unos 40 s en el peor caso; con 1 KiB de memoria (70 464 compuertas) la simulación baja a 54 000 unidades por segundo. Decidido por Claude con autorización general del usuario | `level-13.toml`, `aonix_curriculum::GATES`, [computadora](../subsistemas/computadora/interno.md) |

### Registro de cambios a la norma (docs/25)

| Fecha | Cambio | Severidad | Propone | Aprueba | Versión anterior |
|-------|--------|-----------|---------|---------|------------------|
| 2026-12-11 | T-18 y T-19 | S2 (ajustes locales, sin impacto histórico: no hay memoria canónica en uso ni agentes) | Claude (revisión estructural, D-10 y D-11) | Usuario | git, commit `8ed4ef6` |
| 2026-12-11 | Ejemplos completos 1 y 2 de docs/21: hash real y `bit_position` que faltaba | S1 (corrección de ejemplos; no cambia ninguna regla) | Claude (Etapa 3) | — (mt + registro) | git, commit `72be530` |
| 2026-12-11 | docs/20: el nivel 1 permite AND, OR y NOT; el nivel 2 se supera con 15 de 16 | S2 (sin historial afectado) | Claude (Fase 7) | Usuario (diseño aprobado) | git, commit `bcc2a3e` |
| 2026-12-12 | docs/21: sección `[temporal]` con los cables de realimentación | S2 (aditivo: ningún archivo existente cambia) | Claude (Fase 13) | Usuario (avance autorizado) | git, commit `0dec223` |
| 2026-12-12 | docs/21 §gates: un productor por señal; la salida de compuerta nunca es un puerto; sin regla sobre los ids; ciclos solo por `[temporal]` | S2 (el código ya lo exigía) | Claude (Fase 14) | Usuario (avance autorizado) | git, commit `fdff4b5` |
| 2026-12-12 | docs/08: la lista de acciones legales puede entregarse descrita como producto, si dice exactamente las mismas | S2 (sin historial afectado: los `.aonclg` guardan acciones, no listas) | Claude (H-32) | Usuario (avance autorizado) | git, rama `h32-acciones-compactas` |
| 2026-12-13 | Física con retardo de 1 (temporal); docs/06 niveles 11–13; docs/12 problemas de computadora; docs/08 premio frente a referencias; docs/16 la IA ve cocientes; T-70…T-85 | S3 (cambio de regla operativa; sin historial afectado: no hay agentes ni memoria canónica en uso) | Claude ([diseño de la computadora](diseno-computadora.md)) | Usuario (diseño aprobado el 2026-12-12) | git, rama `diseno-computadora` |

## Pendientes

| Id | Decisión | Bloquea | Detalle |
|----|----------|---------|---------|
| D-6 | Tests de integración por crate | — | [06-decisiones-abiertas](../revision/2026-12/06-decisiones-abiertas.md) |
| P-01 | ~~Backend de Vulkan~~ Resuelta: `wgpu` (T-60) | — | [interno](../subsistemas/visualizacion/interno.md) |
| P-02 | Licencia del proyecto | Publicación | — |
| P-03 | ~~Representación física de `.aonclg`~~ Resuelta: TOML (T-43) | — | [interno](../subsistemas/traduccion-ia/interno.md) |
| P-04 | Política de versionado del propio AONIX (semver o calendario) | Primera versión pública | [docs/11](11-roadmap.md) |
