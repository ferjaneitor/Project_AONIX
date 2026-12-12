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

Reglas absolutas (nunca se relajan):

- **R1:** el mundo es 2D.
- **R2:** las únicas compuertas son `AND` (2 entradas), `OR` (2) y `NOT` (1).
  XOR, NAND, etc. existen como *comportamientos* a construir o como nombre en
  una explicación, jamás como compuerta ni como acción.

## 2. Cómo trabaja el usuario (importante)

- Escribe en **español**; responde en español.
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
| Rama | `master` |
| Último commit al generar | `93d59a7` (documentación, hecho por el usuario), subido a `origin` |
| CI | **Verde** en `93d59a7` y en `29a1d9c` (formato, tests, clippy, doc; Windows, Rust 1.89.0) |
| Tests | 377 en verde, 6 omitidos a propósito |
| Roadmap | Fases 0–13 hechas; Fase 14 (robustez, continua) con una primera tanda |
| Revisión estructural | Etapas 0–7 aplicadas; quedan 4 hallazgos abiertos (§5) |

**Sin commit al generar este archivo** (compruébalo con `git status`):

- `handsoff.md` y `CLAUDE.md` (nuevos).
- `tools/status_blocks.py` y `tools/counts.py` (nuevos en el repo; antes vivían
  en una carpeta temporal de la sesión).
- Correcciones de documentación que había quedado atrás: bloques de estado,
  `docs/README.md`, `docs/desarrollo/README.md`, `docs/arquitectura/README.md`.

**Ramas.** Las de cada fase (`etapa-*`, `etapas-5-a-7`, `fase-*`) siguen en local
y en `origin`; **todas están contenidas en `master`** y se pueden borrar si el
usuario quiere. `origin/claude/stupefied-ishizaka-f35394` es trabajo antiguo (mayo
de 2026, cimientos de la Fase 1) que **no** está en `master`: no tocar sin
preguntar. Quedan referencias locales `refs/snapshots/etapa-5` y `etapa-6`,
ya inútiles.

## 4. Qué está hecho

| Fase | Qué es | Crate | Cómo probarlo |
|------|--------|-------|---------------|
| 1 | Modelo, formato `.aoncir`, simulador, hash | `aonix-core`, `aonix-sim` | `aonix-cli truth-table <archivo>` |
| 2 | Validador de acciones y verificador exhaustivo | `aonix-validate`, `aonix-verify` | |
| 3 | Evaluador (métricas y ranking) | `aonix-eval` | |
| 4 | Memoria canónica e histórica | `aonix-memory` | `aonix-cli mem …` |
| 5 | Suites de prueba y regresión guardada | `aonix-verify` | |
| 6 | Optimizador (4 transformaciones) | `aonix-opt` | |
| 7 | Currículo y partida | `aonix-curriculum` | `aonix-cli play yo` |
| 8 | Explicaciones | `aonix-trans-human` | `aonix-cli explain <archivo> [bits]` |
| 9 | Interfaz para IA y registro `.aonclg` | `aonix-trans-ai` | |
| 10 | Coordinador | `aonix-coord` | `aonix-cli run func2_6` |
| 11 | Visor Vulkan y página HTML | `aonix-vis`, `aonix-viewer` | `aonix-viewer <archivo>`, `aonix-cli view` |
| 12 | Niveles 6–10 (buses, aritmética, flags, ALU) | en el currículo | `play`, `tasks` |
| 13 | Tiempo: latches, flip-flops, memoria, CPU mínima | en el currículo y el simulador | `aonix-cli simulate <cpu> 01 11 00 10` |
| 14 | *Fuzzing*, cadenas largas, etiquetas por nivel | varios | |

## 5. Qué falta para continuar

No hay nada a medias: el código compila, los tests pasan y el CI está en verde.
Lo que sigue es lo pendiente, ordenado.

### 5.1 Decisiones que solo puede tomar el usuario

| Tema | Detalle |
|------|---------|
| Licencia (P-02) | Necesaria antes de publicar |
| Versionado del propio AONIX (P-04) | semver o calendario |
| Idioma de los mensajes | Hoy la CLI, el juego y las explicaciones hablan **inglés** (decisión T-40, tomada sin consultarle); los nombres de las tareas, español |
| Tests por crate (D-6) | Hoy casi todos están en `crates/aonix/tests/` |
| Lista de acciones compacta (H-32) | Cambia la interfaz de la IA |

### 5.2 Problemas abiertos conocidos

| Id | Problema | Por dónde empezar | Hecho cuando |
|----|----------|-------------------|--------------|
| H-31 | La partida completa falló **una vez** en los tests y no se ha podido repetir | Si reaparece, guardar la salida entera antes de tocar nada. Sospecha **sin comprobar**: `rename` sobre un archivo que Windows tiene abierto (`progress.rs`, `store.rs`) | Se reproduce, se entiende y tiene test |
| H-32 | La lista de acciones legales crece con el cuadrado (200 compuertas ≈ 40 000; 5 000 ≈ 25 millones) | `aonix-validate/src/state.rs` (`legal_actions`), `aonix-trans-ai/src/episode.rs` | El estado de un sumador de 16 bits es manejable y el test de fuerza bruta de `agent.rs` sigue valiendo |
| H-26 (resto) | Falta comprobar coherencia de *endianness* entre grupos, canal de avisos y espacios de nombres | [24](docs/formatos/aoncir/24-etiquetas-semanticas.md), `format/aoncir/parse.rs` | Cada regla con fixture y test |
| H-22 / D-6 | Tests de integración concentrados en la fachada | Mover solo al tocar un crate | — |

### 5.3 Lo que la norma pide y todavía no existe

- **Optimizador:** 4 de 25 transformaciones ([23](docs/subsistemas/optimizador/23-transformaciones.md)).
- **IA:** las tareas temporales (niveles 11–13) no se ofrecen a agentes ni al
  coordinador (`EpisodeTask` es combinacional); faltan los modos de estudio; un
  programa externo solo puede conectarse por `stdin`.
- **Visor:** trazar un camino entrada→salida, reproducir un `.aonclg`,
  disposiciones a mano, «puentes» en cruces, modos de memoria y currículo, otras
  disposiciones (por fuerzas, por buses), nivel de detalle para 10⁵ nodos.
- **Verificación:** propiedades, casos límite por familia
  ([22](docs/subsistemas/pruebas/22-casos-limite.md)), señales semánticas.
- **Memorias:** la norma define 10 ([05](docs/subsistemas/memoria/05-sistema-de-memorias.md));
  hay canónica, histórica, experimental, progreso y `.aonclg`. Los circuitos
  secuenciales no entran en la memoria canónica.
- **Currículo:** estabilidad, diversidad y repaso de niveles; versión y hash por
  tarea.
- **Coordinador:** límite de tiempo y visualización durante el episodio.
- **Auditoría (capa 14):** nada.
- **Visión lejana:** niveles 14+ (pipeline, cachés), varios relojes.

### 5.4 Por dónde seguiría (recomendación, no decidido)

1. Tareas temporales para agentes y coordinador, junto con H-32: es lo que más
   acerca el objetivo de entrenar modelos.
2. Más transformaciones del optimizador.
3. Lo que falta del visor.

## 6. Entorno y comandos

- Windows 11; PowerShell y Git Bash. Rust **1.89.0** (mínimo declarado; el CI usa
  exactamente ese). Python 3.13 para `tools/`.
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
cargo run -q -p aonix-cli -- view crates/aonix/tests/data/one_bit_full_adder.aoncir target/sumador.html
cargo run -q -p aonix-cli -- simulate crates/aonix/tests/data/temporal/minimal_cpu.aoncir 01 11 00 10
cargo run --release -q -p aonix-viewer -- crates/aonix-viewer/demo/four_bit_full_adder.aoncir
```

Dentro de `play`: `tasks`, `play <tarea>`, `status`; construyendo: `signal`,
`and|or <compuerta> <salida> <a> <b>`, `not <compuerta> <salida> <a>`,
`out <puerto> <fuente>`, `del-gate`, `del-signal`, `show`, `test`, `why`,
`spec`, `run`, `stop`, `quit`.

## 7. Mapa del código

Workspace de 15 crates en `crates/`. **Una capa inferior nunca depende de una
superior.** `aonix` es la fachada que lo reexporta todo y aloja los tests.

| Crate | Archivos clave | Tipos y funciones |
|-------|----------------|-------------------|
| `aonix-core` | `circuit_model/`, `netlist.rs`, `format/aoncir/` | `Circuit`, `CircuitBuilder`, `Netlist` (forma compilada: `cone`, niveles, *fan-out*), `parse_document`, `write_document`, `CircuitDocument`, `Temporal`, `hash_canonical`, `hash_form` |
| `aonix-sim` | `simulation/evaluation.rs`, `temporal.rs`, `prng.rs` | `eval_block`, `eval_nodes`, `simulate`, `Sequential`, `SplitMix64`; límite exhaustivo 20 entradas |
| `aonix-validate` | `action.rs`, `state.rs` | `Action`, `parse_action`, `BuildState` (`validate`, `apply`, `legal_actions`, `finalize`) |
| `aonix-verify` | `spec.rs`, `verify.rs`, `suite.rs`, `sequence.rs` | `Specification`, `verify`, `check` (muestrea por encima de 20), `certify` → `Verified`, `compare_behaviour`, `verify_sequence` |
| `aonix-eval` | `metrics.rs`, `compare.rs` | `evaluate`; ranking: compuertas, profundidad, señales muertas, *fan-out* |
| `aonix-memory` | `store.rs` | `MemoryStore::promote` (exige `Verified`, con bloqueo por clave) |
| `aonix-opt` | `transform.rs`, `optimize.rs` | A.1, A.3, B.1, E.1 |
| `aonix-curriculum` | `catalog/`, `catalog.rs`, `session.rs`, `episode.rs`, `quiz.rs`, `progress.rs`, `reference.rs`, `machine.rs`, `sequential.rs` | `Catalog`, `Session::handle(línea)`, `Progress` |
| `aonix-trans-human` | `behaviour.rs`, `why.rs`, `report.rs` | `describe`, `why`, `explain_*` |
| `aonix-trans-ai` | `episode.rs`, `log.rs` | `AgentEpisode`, `AgentState`, `LearningLog::replay` |
| `aonix-coord` | `agent.rs`, `coordinator.rs` | `Agent`, `SearchAgent` (sintetiza un BDD), `StreamAgent`, `Coordinator::run` |
| `aonix-vis` | `model.rs`, `scene.rs`, `font.rs`, `interaction.rs`, `render.rs` | `layout`, `tessellate`, `Viewer`, `page` (**sin GPU**) |
| `aonix-viewer` | `main.rs`, `gpu.rs`, `window.rs`, `headless.rs`, `png.rs` | `wgpu` solo Vulkan + `winit` |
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

### Currículo (71 tareas; `crates/aonix-curriculum/catalog/level-N.toml`)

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
| 12 | Registros y memoria | 3 | 3 |
| 13 | CPU mínima | 3 | 3 |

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
| Núcleo y simulación | `hermetic_core`, `differential`, `simulate*`, `golden`, `adders`, `temporal` |
| Verificar, medir, optimizar, memoria | `certification`, `phase2`–`phase6_*`, `optimizer_fidelity`, `recertification` |
| Capas altas | `curriculum`, `explain`, `agent`, `coordinator`, `visual`, `viewer` |

- `tests/data/solutions_6_10.txt` y `solutions_11_13.txt` resuelven cada tarea
  como lo teclearía una persona: **si cambias el catálogo, cambian con él**.
- `golden` graba la tabla de todos los `.aoncir` de `tests/data/`; los
  secuenciales van en `tests/data/temporal/`.
- Primero el test que falla, después el código.

## 11. Documentación: dónde está cada cosa

| Quiero saber… | Archivo |
|---------------|---------|
| Estado y bitácora | [docs/proyecto/progreso.md](docs/proyecto/progreso.md) |
| Decisiones (la última es T-61) | [docs/proyecto/decisiones.md](docs/proyecto/decisiones.md) |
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
4. Bloques de estado: editar `BLOCKS` en `tools/status_blocks.py` y ejecutar
   `python tools/status_blocks.py` (no editar a mano entre los marcadores).
5. Conteos de tests: `python tools/counts.py TOTAL UNITARIOS INTEGRACION DOCTESTS`
   y la tabla de [tests-y-fixtures](docs/desarrollo/tests-y-fixtures.md).

## Trampas conocidas

- Muchos archivos están en **CRLF**. Si editas con scripts, normaliza y conserva
  el final de línea.
- `rustfmt` reordena líneas e imports: relee antes de sustituir texto exacto.
- En Python bajo Windows, imprimir emojis falla sin `PYTHONIOENCODING=utf-8`.
- `cargo doc` puede fallar por caché tras añadir un módulo a la fachada:
  `cargo clean`.
- Las rutas tienen espacios (`C:\Visual Studio\…`): entrecomillar.
- El visor se mide y se usa en `--release`.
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
