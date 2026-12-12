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

## Versiones

`protocol` es un entero. **No cambia** al añadir campos, órdenes o valores: el
cliente ignora lo que no conozca. **Sube** si algo se quita, se renombra o cambia
de significado. El cliente lo comprueba con `hello` y se niega a seguir si no es
el que conoce.

Las mismas líneas dan las mismas respuestas (salvo la ruta del registro): AONIX
no usa la hora ni el azar.

## Cliente mínimo

[`crates/aonix-cli/examples/client.rs`](../../crates/aonix-cli/examples/client.rs):
arranca AONIX, comprueba la versión y resuelve el inversor con las líneas fijas
donde un modelo elegiría. Se compila con el proyecto, así que no se queda atrás.

```powershell
cargo build --release -p aonix-cli; cargo run --release -p aonix-cli --example client -- target/release/aonix-cli
```
