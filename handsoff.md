# AONIX — relevo de sesión (`handsoff.md`)

Generado el **2026-12-12**. Con este archivo basta para empezar: **no hace falta
leer toda la documentación**, solo abrir el documento concreto que se cite cuando
toque.

## 0. Primeros pasos de una sesión nueva

1. Lee este archivo entero.
2. Comprueba que la realidad sigue como dice la §3 (el usuario hace commits por
   su cuenta):

   ```powershell
   git status --short; git branch --show-current; git log --oneline -5
   ```

3. Responde en **español** y pregunta qué toca, o toma lo siguiente de la §5.

## 1. Qué es AONIX

Un mundo formal, 2D, determinista y verificable donde personas, buscadores y
modelos de IA construyen circuitos digitales usando **solo AND, OR y NOT**. No
es una IA ni una herramienta CAD: es el entorno.

> **«La IA propone, pero AONIX determina la verdad técnica.»**

**La IA es otro proyecto** (decidido por el usuario, T-68). Aquí no entra ningún
modelo, entrenamiento ni dependencia de ML; lo único compartido es el
[protocolo](docs/formatos/protocolo.md) (`aonix-cli serve`) y los formatos.

Reglas absolutas (nunca se relajan):

- **R1:** el mundo es 2D.
- **R2:** las únicas compuertas son `AND` (2 entradas), `OR` (2) y `NOT` (1).
  XOR, NAND, etc. existen como *comportamientos* a construir o como nombre en
  una explicación, jamás como compuerta ni como acción.

## 2. Cómo trabaja el usuario (importante)

- Escribe en **español**; responde en español.
- **Solo Rust** en el proyecto (decidido por el usuario, T-69): nada de Python,
  JavaScript, HTML, lenguajes de *shaders* ni scripts en otro lenguaje, tampoco
  embebidos en cadenas. TOML, el YAML del CI y Markdown sí valen.
- **Documentar en `.md` antes y junto con el código.** Quiere todo claro.
- **No hacer commit ni push sin que lo pida.** Suele hacerlos él mismo, a veces
  desde la app mientras todavía se está trabajando: mira `git log` antes de
  commitear y **no reescribas sus commits**.
- Si dice «no te detengas» o «continúa sin parar»: vale para esa tanda; entonces
  una rama por fase, commit y push, sin pedir permiso en cada una. Sin PR ni
  merge a `master` salvo que lo pida.
- Para decisiones: preséntalas **con una recomendación**; suele aceptarla.
- Cuando diga **«hasta aquí»**: regenerar este archivo (ver §12).

## 3. Dónde estamos

| | |
|---|---|
| Rama de trabajo | `computadora-entrega-1`: contiene todo |
| `master` | `0c529e2` (hecho por el usuario), subido a `origin`; **no tiene** lo de las ramas de abajo |
| CI | **Verde** en `0c529e2`. Solo corre en `master` y en PRs: las ramas se han verificado en local con los cuatro comandos de §6 |
| Tests | 451 en verde, 9 omitidos a propósito |
| Roadmap | Fases 0–13 hechas; Fase 14 (robustez, continua); computadora: entrega 1 (nivel 13) hecha |

**Ramas sin fusionar, apiladas** (cada una contiene las anteriores), todas
subidas. Sin PR ni merge porque el usuario no lo ha pedido:

| Rama | Qué trae |
|------|----------|
| `h32-acciones-compactas` | H-32: el estado de la IA describe las jugadas |
| `agentes-temporales` | Niveles 11–13 para agentes y coordinador |
| `h31-archivos-abiertos` | Guardar no falla con el archivo abierto por otro |
| `optimizador-transformaciones` | A.2, C.2, D.2, D.4 |
| `visor-caminos` | Caminos entrada→salida y reproducción de `.aonclg` |
| `h26-etiquetas` | Endianness y namespaces, fijados con tests |
| `fase-14-optimizador` | Fuzzing del optimizador y de tareas con memoria |
| `optimizador-profundidad` | F.1 |
| `optimizador-escala` | Coste cuadrático corregido |
| `relevo-sesion` | Conteos, README y relevo |
| `protocolo-ia` | `aonix-cli serve`: el contrato con el proyecto de la IA |
| `solo-rust` | Fuera Python, la página HTML y el WGSL |
| `diseno-computadora` | [Diseño](docs/proyecto/diseno-computadora.md) aprobado de la computadora y [plan](docs/proyecto/plan-computadora-entrega-1.md) de la entrega 1 |
| `computadora-entrega-1` | Física con retardo de 1, el nivel 13 como una computadora entera, referencia humana, `submit` |

Para llevarlo todo a `master`:

```powershell
git switch master; git merge --ff-only computadora-entrega-1; git push
```

Las ramas antiguas (`etapa-*`, `etapas-5-a-7`, `fase-7` … `fase-13`,
`fase-14-robustez`) están contenidas en `master` y se pueden borrar si el usuario
quiere. `origin/claude/stupefied-ishizaka-f35394` es trabajo antiguo (mayo de
2026) que **no** está en `master`: no tocar sin preguntar. Quedan referencias
locales `refs/snapshots/etapa-5` y `etapa-6`, ya inútiles.

## 4. Qué está hecho

| Fase | Qué es | Crate | Cómo probarlo |
|------|--------|-------|---------------|
| 1 | Modelo, formato `.aoncir`, simulador, hash | `aonix-core`, `aonix-sim` | `aonix-cli truth-table <archivo>` |
| 2 | Validador de acciones y verificador exhaustivo | `aonix-validate`, `aonix-verify` | |
| 3 | Evaluador (métricas y ranking) | `aonix-eval` | |
| 4 | Memoria canónica e histórica | `aonix-memory` | `aonix-cli mem …` |
| 5 | Suites de prueba y regresión guardada | `aonix-verify` | |
| 6 | Optimizador (9 reglas, 13 transformaciones del catálogo) | `aonix-opt` | |
| 7 | Currículo y partida | `aonix-curriculum` | `aonix-cli play yo` |
| 8 | Explicaciones | `aonix-trans-human` | `aonix-cli explain <archivo> [bits]` |
| 9 | Interfaz para IA (jugadas descritas, tareas con memoria) y registro `.aonclg` | `aonix-trans-ai` | |
| 10 | Coordinador | `aonix-coord` | `aonix-cli run func2_6`; `run sr_latch --agent stdin` |
| — | Protocolo para la IA de otro proyecto | `aonix-coord` (`protocol.rs`) | `aonix-cli serve` |
| 11 | Visor Vulkan (caminos, reproducción) | `aonix-vis`, `aonix-viewer` | `aonix-viewer <archivo o .aonclg>` |
| 12 | Niveles 6–10 (buses, aritmética, flags, ALU) | en el currículo | `play`, `tasks` |
| 13 | Tiempo: latches, flip-flops, memoria, CPU mínima | en el currículo y el simulador | `aonix-cli simulate <cpu> 01 11 00 10` |
| 14 | *Fuzzing*, cadenas largas, etiquetas por nivel | varios | |
| — | Computadora, entrega 1: retardo de 1, nivel 13 entero, referencia, premio | `aonix-sim` (`Timed`), `aonix-verify` (`computer.rs`), `aonix-reference`, `aonix-coord` (`computer.rs`) | `aonix-cli submit <agente> crates/aonix-curriculum/reference/level-13` |

## 5. Qué falta para continuar

No hay nada a medias: el código compila y los tests pasan.

### 5.1 Decisiones que solo puede tomar el usuario

| Tema | Detalle |
|------|---------|
| Fusionar las ramas | Ver §3 |
| Revisar lo decidido sin consultarle | T-62 a T-68. La que más pesa: **T-62 cambia la interfaz de la IA** (`new_gate` y `open_outputs` en vez de una lista). De la computadora: las marcadas «Claude» en T-77…T-83 y los límites medidos de T-85 |
| Licencia (P-02) | Necesaria antes de publicar |
| Versionado del propio AONIX (P-04) | semver o calendario |
| Idioma de los mensajes | Hoy la CLI, el juego y las explicaciones hablan **inglés** (T-40, sin consultarle); los nombres de las tareas, español |
| Tests por crate (D-6) | Hoy casi todos están en `crates/aonix/tests/` |

### 5.2 Problemas abiertos conocidos

| Id | Problema | Estado |
|----|----------|--------|
| H-31 | La partida completa falló **una vez** | Mecanismo probable provocado y corregido (T-64); no demostrado que fuera aquel. Si reaparece, guardar la salida entera antes de tocar nada |
| H-26 (resto) | Avisos de coherencia familia → etiqueta (U.2) | El circuito no declara familia: habría que decidir de dónde sale |
| H-22 / D-6 | Tests de integración concentrados en la fachada | Mover solo al tocar un crate |

### 5.3 Lo que la norma pide y todavía no existe

- **Optimizador:** faltan 12 de 25 ([23](docs/subsistemas/optimizador/23-transformaciones.md)):
  B.5, C.1, C.3, D.1, D.3, E.2, F.2, F.3, G.2, H.2, I.1 (H.1 está deshabilitada a
  propósito). A.2 solo mira hasta 16 entradas.
- **IA:** modos de estudio. La IA en sí es **otro proyecto** y no va aquí.
- **Visor:** disposiciones a mano, «puentes» en cruces, modos de memoria y
  currículo, otras disposiciones, nivel de detalle para 10⁵ nodos.
- **Verificación:** propiedades, casos límite por familia
  ([22](docs/subsistemas/pruebas/22-casos-limite.md)), señales semánticas.
- **Memorias:** la norma define 10 ([05](docs/subsistemas/memoria/05-sistema-de-memorias.md));
  hay canónica, histórica, experimental, progreso y `.aonclg`. Los circuitos
  secuenciales no entran en la memoria canónica.
- **Currículo:** estabilidad, diversidad y repaso de niveles; versión y hash por
  tarea.
- **Coordinador:** límite de tiempo y visualización durante el episodio.
- **Auditoría (capa 14):** nada.
- **Computadora:** entregas 2 en adelante, una por nivel (14: memoria, con 256
  bytes; ver el [diseño](docs/proyecto/diseno-computadora.md) §9 y §10).

### 5.4 Por dónde seguiría (recomendación, no decidido)

1. Fusionar en `master` y ver el CI.
2. Planear la entrega 2 (nivel 14, memoria) con su referencia; antes, si se
   quieren computadoras de 1 KiB, simular las entradas en paralelo de bits.
3. Empezar el proyecto de la IA en su propio repositorio, a partir de
   [protocolo.md](docs/formatos/protocolo.md).
4. Aquí, versión y hash por tarea (en `tasks` y en el `.aonclg`): la IA sabrá si
   el catálogo cambió entre dos entrenamientos.

## 6. Entorno y comandos

- Windows 11; PowerShell y Git Bash. Rust **1.89.0** (mínimo declarado; el CI usa
  exactamente ese). No hace falta ningún otro lenguaje.
- Remoto: `https://github.com/ferjaneitor/Project_AONIX` (**público**). `gh` no
  está instalado.
- GPU: NVIDIA RTX 4050 y AMD integrada, ambas con Vulkan.

**Antes de dar algo por terminado** (lo mismo que hace el CI):

```powershell
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
$env:RUSTDOCFLAGS = "-D warnings"; cargo doc --workspace --no-deps --locked
```

Aparte:

| Qué | Comando |
|-----|---------|
| Test que necesita GPU | `cargo test -p aonix-viewer -- --ignored` |
| Mediciones | `cargo test --release -p aonix --test performance_baseline -- --ignored --nocapture --test-threads=1` |
| Regrabar la referencia dorada (solo si cambia un fixture) | `cargo test -p aonix --test golden -- --ignored` |
| Medir el visor | `cargo run --release -q -p aonix-viewer -- <archivo> --bench 600` |
| Dibujar sin ventana (para revisar el dibujo) | `cargo run --release -q -p aonix-viewer -- <archivo> --screenshot target/v.png` |
| Ver el CI sin iniciar sesión | `curl -s "https://api.github.com/repos/ferjaneitor/Project_AONIX/actions/runs?per_page=3"` |

**Probar el producto:**

```powershell
cargo run -q -p aonix-cli -- help
cargo run -q -p aonix-cli -- play yo
cargo run -q -p aonix-cli -- explain crates/aonix/tests/data/one_bit_full_adder.aoncir
cargo run -q -p aonix-cli -- run func2_6
cargo run -q -p aonix-cli -- simulate crates/aonix/tests/data/temporal/minimal_cpu.aoncir 01 11 00 10
cargo run -q -p aonix-cli -- run half_adder --data target/prueba
cargo run --release -q -p aonix-viewer -- target/prueba/learning/half_adder/search-1.aonclg
cargo run --release -q -p aonix-viewer -- crates/aonix-viewer/demo/four_bit_full_adder.aoncir
```

Dentro de `play`: `tasks`, `play <tarea>`, `status`; construyendo: `signal`,
`and|or <compuerta> <salida> <a> <b>`, `not <compuerta> <salida> <a>`,
`out <puerto> <fuente>`, `del-gate`, `del-signal`, `show`, `test`, `why`,
`spec`, `run`, `stop`, `quit`.

## 7. Mapa del código

Workspace de 16 crates en `crates/`. **Una capa inferior nunca depende de una
superior.** `aonix` es la fachada que lo reexporta todo y aloja los tests.

| Crate | Archivos clave | Tipos y funciones |
|-------|----------------|-------------------|
| `aonix-core` | `circuit_model/`, `netlist.rs`, `format/aoncir/` | `Circuit`, `CircuitBuilder`, `Netlist` (forma compilada: `cone`, niveles, *fan-out*), `parse_document`, `write_document`, `CircuitDocument`, `Temporal`, `hash_canonical`, `hash_form` |
| `aonix-sim` | `simulation/evaluation.rs`, `timed.rs`, `temporal.rs`, `prng.rs` | `eval_block`, `eval_nodes`, `simulate`, `Timed` (retardo de 1, energía, calma), `Sequential` (dos fases sobre `Timed`), `SplitMix64`; límite exhaustivo 20 entradas |
| `aonix-validate` | `action.rs`, `state.rs` | `Action`, `parse_action`, `BuildState` (`validate`, `apply`, `legal_actions`, `finalize`) |
| `aonix-verify` | `spec.rs`, `verify.rs`, `suite.rs`, `sequence.rs`, `computer.rs` | `Specification`, `verify`, `check` (muestrea por encima de 20), `certify` → `Verified`, `compare_behaviour`, `verify_sequence`, `replace_file`; el mundo de la computadora: `run`, `Limits`, `verify_problem` |
| `aonix-reference` | `net.rs`, `blocks.rs`, `acc8.rs`, `programs.rs` | `Net` (construir con compuertas), bloques (latch, flip-flop, registro, sumador, RAM, oscilador), `acc8::computer(bytes)` y sus programas. Lo usa solo para generar `aonix-curriculum/reference/` y en tests |
| `aonix-eval` | `metrics.rs`, `compare.rs` | `evaluate`; ranking: compuertas, profundidad, señales muertas, *fan-out* |
| `aonix-memory` | `store.rs` | `MemoryStore::promote` (exige `Verified`, con bloqueo por clave) |
| `aonix-opt` | `transform.rs`, `optimize.rs` | A.1–A.3, B.1, C.2, D.2, D.4, E.1, F.1 |
| `aonix-curriculum` | `catalog/`, `catalog.rs`, `session.rs`, `episode.rs`, `quiz.rs`, `progress.rs`, `reference.rs`, `machine.rs`, `sequential.rs` | `Catalog`, `Session::handle(línea)`, `Progress` |
| `aonix-trans-human` | `behaviour.rs`, `why.rs`, `report.rs` | `describe`, `why`, `explain_*` |
| `aonix-trans-ai` | `episode.rs`, `log.rs` | `AgentEpisode`, `EpisodeTask.goal` (`Goal`), `AgentState`, `NewGate`, `LearningLog::replay` |
| `aonix-coord` | `agent.rs`, `coordinator.rs`, `computer.rs`, `protocol.rs` | `Agent`, `SearchAgent` (sintetiza un BDD), `StreamAgent`, `Coordinator::run`, `Coordinator::submit` / `try_problem` (versiones, historia, premio), `serve` |
| `aonix-vis` | `model.rs`, `scene.rs`, `font.rs`, `interaction.rs` | `layout`, `tessellate`, `Viewer` (**sin GPU**) |
| `aonix-viewer` | `main.rs`, `gpu.rs`, `shader.rs`, `window.rs`, `headless.rs`, `png.rs` | `wgpu` solo Vulkan + `winit` |
| `aonix-cli` | `main.rs` | Solo pasa argumentos y líneas a las bibliotecas |

## 8. Ideas e invariantes que no hay que romper

1. `GateKind` es un enum cerrado de tres variantes. Nunca añadir una.
2. Un `Circuit` es **siempre acíclico**. El tiempo son **cables de
   realimentación** declarados en `[temporal]` (salida → entrada): los latches y
   flip-flops se construyen con compuertas; no hay elemento de memoria.
3. Solo `aonix-verify` dice que algo es correcto. La memoria canónica solo
   acepta `Verified`, es decir, comprobado en **todas** las entradas; una muestra
   nunca promociona.
4. Determinismo: `BTreeMap`/`BTreeSet`, azar solo con `SplitMix64` y semilla,
   nada depende de la hora ni del hilo.
5. El agente de IA solo recibe `AgentState`, que no lee la memoria: la solución
   oficial no se filtra.
6. En la recompensa, un intento correcto vale como mínimo 1 y uno incorrecto
   como máximo 0,5.
7. `hash_canonical` identifica el archivo; `hash_form` (sin nombres internos)
   evita guardar dos veces lo mismo.
8. La visualización observa: no escribe en la memoria ni decide nada.
9. AONIX no contiene la IA. Lo que otro programa ve es el protocolo: no quitar
   ni renombrar nada de él sin subir `PROTOCOL`.

## 9. Formatos y datos en disco

- **`.aoncir`** (TOML): `[format]`, `[meta]`, `[[ports.inputs|outputs]]`,
  `[[semantic_groups]]`, `[[signals]]`, `[[gates]]`, `[[outputs]]`, opcional
  `[temporal]` y `[layout]`. Sintaxis: [21](docs/formatos/aoncir/21-sintaxis.md);
  etiquetas: [24](docs/formatos/aoncir/24-etiquetas-semanticas.md). Las reglas de
  etiquetas por nivel no se aplican a un circuito `unnamed_circuit`.
- **`.aonclg`** (TOML): tarea, agente, cada paso y el resultado; reproducible.
- **Carpeta de datos** (`aonix-data/`, ignorada por git):
  `progress/<agente>.toml`, `learning/<tarea>/<agente>-<n>.aonclg`,
  `memory/<nombre>/<parámetros>/{active.aoncir, history/, experimental/, .lock}`.

### Currículo (74 tareas; `crates/aonix-curriculum/catalog/level-N.toml`)

| Nivel | Nombre | Tareas | Para superarlo |
|-------|--------|--------|----------------|
| 0 | Mundo formal (preguntas) | 4 | las 4 |
| 1 | Una entrada | 4 | 4; inválidas ≤ 20 % |
| 2 | Dos entradas (`func2_0`…`func2_15`) | 16 | 15; ≤ 15 % |
| 3 | Tres entradas | 6 | 6; ≤ 15 %; compuertas ≤ 120 % del mínimo |
| 4 | Multi-salida | 5 | 5; 3 soluciones comparten señal |
| 5 | Circuitos canónicos | 6 | 6; ≤ 12 %; ≤ 130 % |
| 6 | Buses | 3 | 3 |
| 7 | Aritmética pequeña | 4 | 4 |
| 8 | Sumadores 4–32, restadores, comparadores | 8 | 8 |
| 9 | Flags | 3 | 3 |
| 10 | ALU de 4 bits | 2 | 2 |
| 11 | Latches y flip-flops | 4 | 4 |
| 12 | Registros, memoria y piezas de CPU | 6 | 6 |
| 13 | Una computadora (`eco`, `suma`, `maximo`; se entrega con `submit`) | 3 | 3 |

Cada tarea de construcción declara su especificación de una de tres formas:
`truth` (tabla, una cadena por salida, **primera entrada = bit más
significativo**), `reference` + `width` (función de `reference.rs`, **bit 0
primero**) o `machine` + `feedback` (secuencial, `machine.rs`). Un campo
desconocido invalida el archivo.

## 10. Tests

Todos en `crates/aonix/tests/` (la CLI en `crates/aonix-cli/tests/`). Por tema:

| Tema | Archivos |
|------|----------|
| Formato | `parse_valid`, `parse_invalid`, `roundtrip`, `document`, `hash`, `tag_levels`, `fuzz_parser` |
| Núcleo y simulación | `hermetic_core`, `differential`, `simulate*`, `golden`, `adders`, `temporal`, `timed` |
| Computadora | `computer_run`, `computer_problems`, `computer_submit`; la referencia en `crates/aonix-reference/tests/acc8.rs` |
| Verificar, medir, optimizar, memoria | `certification`, `phase2`–`phase6_*`, `optimizer_fidelity`, `recertification` |
| Capas altas | `curriculum`, `explain`, `agent`, `coordinator`, `visual`, `viewer` |
| Robustez | `fuzz_parser`, `fuzz_optimizer`, `optimizer_laws`, `held_files` |

- `tests/data/solutions_6_10.txt` y `solutions_11_13.txt` resuelven cada tarea
  como lo teclearía una persona: **si cambias el catálogo, cambian con él**.
- `golden` graba la tabla de todos los `.aoncir` de `tests/data/`; los
  secuenciales van en `tests/data/temporal/`.
- Primero el test que falla, después el código.

## 11. Documentación: dónde está cada cosa

| Quiero saber… | Archivo |
|---------------|---------|
| Estado y bitácora | [docs/proyecto/progreso.md](docs/proyecto/progreso.md) |
| Decisiones (la última es T-69) | [docs/proyecto/decisiones.md](docs/proyecto/decisiones.md) |
| Hallazgos (el último es H-32) | [docs/revision/2026-12/02-hallazgos.md](docs/revision/2026-12/02-hallazgos.md) |
| Fases | [docs/proyecto/11-roadmap.md](docs/proyecto/11-roadmap.md) |
| Cómo funciona una parte | `docs/subsistemas/<parte>/interno.md` (temporal: [temporal.md](docs/subsistemas/simulador/temporal.md)) |
| La norma de una parte | los `NN-*.md` de cada carpeta (el código los cita como `docs/NN`) |
| Convenciones de código | [docs/desarrollo/convenciones.md](docs/desarrollo/convenciones.md) |

**Al cambiar algo:**

1. `interno.md` de la parte afectada.
2. Entrada en la bitácora de `progreso.md` (y su tabla de fases si aplica).
3. Fila en `decisiones.md` si se decidió algo; si cambia la norma, también en su
   «Registro de cambios a la norma».
4. Bloques de estado de los documentos: se editan a mano, entre sus marcadores.
5. Conteos de tests: la tabla de [tests-y-fixtures](docs/desarrollo/tests-y-fixtures.md),
   `README.md`, `docs/desarrollo/README.md` y `progreso.md`.

## Trampas conocidas

- Muchos archivos están en **CRLF**. Si editas con scripts, normaliza y conserva
  el final de línea.
- `rustfmt` reordena líneas e imports: relee antes de sustituir texto exacto.
- `cargo doc` puede fallar por caché tras añadir un módulo a la fachada:
  `cargo clean`.
- Las rutas tienen espacios (`C:\Visual Studio\…`): entrecomillar.
- El visor se mide y se usa en `--release`.
- Las ramas no disparan el CI: antes de fusionar, los cuatro comandos de §6.
- Probar el visor con ratón y teclado requiere pedir permiso de control sobre
  `aonix-viewer.exe` (no figura en el menú de inicio; pide por ese nombre).

## 12. Cuando el usuario diga «hasta aquí»

Regenerar **este archivo** (mismo nombre, en la raíz), sin hacer commit:

1. Comprobar el estado real: `git status`, `git log --oneline -5`, rama, si está
   subido, y el último CI.
2. Ejecutar los tests; anotar los números que salgan, no los recordados.
3. Actualizar la fecha, la §3 (dónde estamos), la §4 (hecho) y la §5 (qué falta,
   con lo que haya quedado a medias y el siguiente paso concreto).
4. Revisar que las demás secciones sigan siendo verdad.
5. Decirle qué cambió respecto a la versión anterior.
