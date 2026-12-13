# Protocolo AONIX ↔ IA (versión 1)

El contrato entre **este proyecto** y el **proyecto de la IA**, que vive en otro
repositorio. Quien escriba ese proyecto solo necesita este documento.

> **AONIX no contiene ningún modelo.** Es el mundo y el juez. La IA propone
> líneas; AONIX dice si valen.

## Qué vive dónde

| AONIX (este repositorio) | Proyecto de la IA |
|--------------------------|-------------------|
| Reglas, tareas y niveles | El modelo |
| Qué acciones son legales | Qué acción elegir |
| Simular, verificar, medir, optimizar | Entrenar |
| Recompensa, registro y memoria canónica | Sus datos, pesos y métricas de aprendizaje |

El proyecto de la IA **no** enlaza crates de AONIX, **no** lee el catálogo ni la
memoria, y **no** decide qué es correcto. Se comunica por este protocolo y puede
leer los archivos [`.aonclg`](aonclg/README.md) como datos de entrenamiento.

`SearchAgent`, que sí está aquí, no es una IA: es una búsqueda determinista que
sirve de base de comparación.

## Conexión

El proyecto de la IA arranca AONIX como proceso hijo:

```powershell
aonix-cli serve --data aonix-data
```

- Escribe en su `stdin` **un objeto JSON por línea**.
- Por cada línea recibe **exactamente una línea** JSON en `stdout`.
- `stderr` queda para diagnósticos; no es parte del contrato.
- Cerrar `stdin` termina el proceso. Un episodio abierto queda como abandonado.

No hay puertos ni credenciales y sirve desde cualquier lenguaje. Para jugar en
paralelo se arrancan varios procesos: pueden compartir la carpeta de datos, que
se bloquea al escribir. Cada proceso juega un episodio a la vez.

## Peticiones

| `cmd` | Campos | Cuándo | Respuesta |
|-------|--------|--------|-----------|
| `hello` | — | entre episodios | `protocol`, `aonix` |
| `tasks` | — | entre episodios | `tasks` |
| `start` | `task`, `agent` | entre episodios | `state` |
| `act` | `line` | dentro de un episodio | `step` y `state`; o `step` y `result` |
| `finish` | — | dentro de un episodio | `result` (se abandona) |
| `game` | `agent`, `line` | entre episodios | `text`: la respuesta de la partida de ese agente |
| `problems` | — | entre episodios | `problems`: los de las computadoras (nivel 13 en adelante) |
| `try` | `folder`, `problem`, `input` | entre episodios | `output`, `expected`, `time`, `energy` |
| `submit` | `agent`, `folder` | entre episodios | la versión verificada y premiada (ver abajo) |

**Los niveles se abren en orden.** `start` rechaza una tarea de un nivel que el
agente aún no ha abierto, y `submit` exige el 13 abierto. Los niveles de
preguntas (el 0) y los que se teclean se juegan también con `game`, que lleva la
partida del agente línea a línea (`tasks`, `play <tarea>`, la respuesta…).
Cualquier otra orden cierra antes la partida y la guarda (una tarea a medias
cuenta como dejada): así ningún `start` ni `submit` ve un progreso viejo ni lo
pierde.

Toda respuesta trae `ok`. **El episodio termina cuando la respuesta trae
`result`.**

```text
→ {"cmd":"hello"}
← {"ok":true,"protocol":1,"aonix":"0.1.0"}
→ {"cmd":"tasks"}
← {"ok":true,"tasks":[{"id":"inverter","level":1,"inputs":["a"],"outputs":["y"],"memory":false}, …]}
→ {"cmd":"start","task":"inverter","agent":"mi_modelo"}
← {"ok":true,"state":{…}}
→ {"cmd":"act","line":"signal s0"}
← {"ok":true,"step":{"accepted":true,"feedback":"ok","reward":0.01,"done":false},"state":{…}}
→ {"cmd":"act","line":"not g0 s0 a"}
← {"ok":true,"step":{…},"state":{…}}
→ {"cmd":"act","line":"out y s0"}
← {"ok":true,"step":{…},"state":{…}}
→ {"cmd":"act","line":"stop"}
← {"ok":true,"step":{…,"done":true},"result":{…}}
```

`agent` nombra archivos, así que va en `snake_case`.

### Errores

`{"ok":false,"error":"…"}`: la línea no era JSON, el `cmd` no existe o no toca
ahora, la tarea no existe… La sesión sigue y **nada cambia**.

La excepción trae además `"ended":true`: un fallo de la plataforma (disco) al
cerrar el episodio. El episodio se perdió; no es culpa del agente.

Una acción ilegal **no** es un error del protocolo: llega con `ok` verdadero,
`step.accepted` falso y el motivo en `step.feedback`.

## `state`

| Campo | Contenido |
|-------|-----------|
| `task`, `level`, `rules` | La tarea y las reglas absolutas |
| `inputs`, `outputs` | Nombres de los puertos |
| `truth_table` | `"01 -> 1"`, la primera entrada a la izquierda. Vacía con más de 6 entradas o con memoria |
| `wires` | Cables de realimentación (`"q -> q_previous"`); vacío sin memoria |
| `goal` | Qué hay que hacer, en palabras. Solo en tareas con memoria |
| `circuit` | El circuito propio, una línea por elemento |
| `last_feedback`, `reward` | Respuesta a la última línea y recompensa acumulada |
| `legal_actions` | Las acciones que no combinan nada, ya escritas |
| `new_gate` | `id`, `sources` y `outputs` (señal libre → fuentes que no puede leer) |
| `open_outputs` | Puertos de salida sin asignar |
| `moves`, `queries` | Plantillas, para que el estado se explique solo |

Las jugadas legales son `legal_actions`, más:

- por cada señal `o` de `new_gate.outputs`, y con las fuentes de
  `new_gate.sources` que no estén en la lista de `o`:
  `not <id> o x`, `and <id> o x y`, `or <id> o x y`;
- `out p x` por cada `p` de `open_outputs` y cada fuente `x`.

## Líneas que admite `act`

| Acción | Forma |
|--------|-------|
| Declarar señal | `signal <id>` |
| Compuerta | `and <compuerta> <salida> <a> <b>`, `or …`, `not <compuerta> <salida> <a>` |
| Asignar salida | `out <puerto> <fuente>` |
| Borrar | `del-gate <compuerta>`, `del-signal <id>` |
| Terminar y verificar | `stop` |
| Preguntar lo esperado | `spec <bits>`; con memoria, `spec <paso> <paso>…` |
| Probar lo propio | `test <bits>`, `why <bits>`; con memoria, `run <paso> <paso>…` |

Solo existen `AND`, `OR` y `NOT`: intentar otra compuerta se penaliza.

## `step` y recompensa

`step`: `accepted`, `feedback`, `reward` (la de esta línea), `done`.

| Momento | Evento | Valor |
|---------|--------|-------|
| Cada línea | Acción aceptada | +0,01 (suma máxima 0,5) |
| | Acción rechazada | −0,05 |
| | Compuerta prohibida | −0,5 |
| Cierre correcto | Correctitud | +10 |
| | Optimización | +2 · min(1, mínimo conocido / compuertas) |
| | Elegancia | +0,5 · señales compartidas / compuertas |
| | Señal muerta | −0,2 cada una |

Un intento correcto suma como mínimo 1; uno incorrecto, como máximo 0,5.

## `result`

| Campo | Contenido |
|-------|-----------|
| `verdict` | `solved`, `failed` o `abandoned` |
| `reward` | Total del episodio |
| `gates` | Compuertas del circuito del agente |
| `offered_gates` | Las de la versión optimizada ofrecida a memoria, o `null` |
| `promotion` | `installed_first`, `replaced`, `already_active`, `rejected_not_better`, `rejected_dead_signals`, `rejected_interface_mismatch`, `rejected_regression` o `null` |
| `log` | Ruta del `.aonclg` escrito |

Un episodio se corta solo a las 100 000 líneas o tras 100 rechazos seguidos: esa
respuesta ya trae `result`.

## Computadoras (nivel 13 en adelante)

Desde el nivel 13 no se teclean compuertas: se entrega **una computadora
entera** en una carpeta, con `computer.aoncir` y `programs/<problema>.bin`. La
interfaz de la computadora, el arranque y la medida están en
[computadora](../subsistemas/computadora/interno.md).

`problems` dice, por problema: `id`, `level`, `goal`, `time_weight`,
`energy_weight`, `run_ticks`, `boot_ticks`, `program_bytes`, `gates` (máximo) y
`tests` (cuántas entradas se prueban).

`submit` responde `version`, `gates`, `area_ratio` (compuertas de los humanos
entre las propias), `levels_passed`, `reward`, `record` (dónde quedó guardada) y
`problems`: por cada uno `passed`, `mean_time`, `max_time`, `mean_energy`,
`time_ratio`, `energy_ratio` (humanos entre IA: por encima de 1, mejor que los
humanos) y `failure` (`input`, `expected`, `got`) o `null`. Las entradas se
generan con una semilla nueva en cada entrega: no se pueden memorizar.

```text
→ {"cmd":"try","folder":"mi_cpu","problem":"suma","input":[3,1,2,3]}
← {"ok":true,"output":[6],"expected":[6],"time":4798,"energy":…}
→ {"cmd":"submit","agent":"mi_modelo","folder":"mi_cpu"}
← {"ok":true,"version":1,"levels_passed":[13],"reward":30.0, …}
```

## Versiones

`protocol` es un entero. **No cambia** al añadir campos, órdenes o valores: el
cliente ignora lo que no conozca. **Sube** si algo se quita, se renombra o cambia
de significado. El cliente lo comprueba con `hello` y se niega a seguir si no es
el que conoce.

Las mismas líneas dan las mismas respuestas (salvo la ruta del registro): AONIX
no usa la hora ni el azar.

## Cliente mínimo

[`crates/aonix-cli/examples/client.rs`](../../crates/aonix-cli/examples/client.rs):
arranca AONIX, comprueba la versión, lista los problemas de computadora, prueba
una computadora con `try` y la entrega con `submit`. Entregar pide un agente que
haya llegado al nivel 13 (tercer argumento); a cualquier otro se le dice. Se
compila con el proyecto, así que no se queda atrás.

```powershell
cargo build --release -p aonix-cli; cargo run --release -p aonix-cli --example client -- target/release/aonix-cli crates/aonix-curriculum/reference/level-13
```
