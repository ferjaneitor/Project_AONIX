# Traducción para IA — interno

Fase 9. Norma: [16 — Visibilidad](16-limites-de-visibilidad.md),
[08 — Acciones y recompensa](../validador/08-acciones-y-recompensas.md),
[04 — `.aonclg`](../../formatos/aonclg/04-especificacion.md). Diseñado el
2026-12-12.

## Piezas

| Pieza | Dónde | Qué hace |
|-------|-------|----------|
| Forma de texto de una acción | `aonix-validate` | `signal s0`, `and g0 s0 a b`, `not g1 s1 s0`, `out y s1`, `del-gate g0`, `del-signal s0`, `stop`. La comparten el juego y la IA |
| `BuildState::legal_actions` | `aonix-validate` | La lista explícita (cierra H-19) |
| `AgentEpisode` | `aonix-trans-ai` | Un intento de un agente: estado, acciones, recompensa y registro |
| `AgentState` | `aonix-trans-ai` | Lo único que el agente recibe, en TOML |
| `LearningLog` | `aonix-trans-ai` | El `.aonclg`: escribir, leer y **reproducir** |

## Acciones legales

Los nombres son libres, así que la lista elige un representante: las señales y
compuertas nuevas toman el siguiente `s<n>` / `g<n>` libre y los operandos de
`AND`/`OR` van en orden de nombre. Todo lo listado lo acepta el validador, y
todo lo que el validador aceptaría con esos nombres está listado (un test lo
compara contra la fuerza bruta). Las consultas `test <bits>` y `why <bits>` no
se enumeran: se ofrecen como órdenes con parámetro.

Escrita entera, la lista crece con el cuadrado de las señales (H-32), así que
el agente la recibe **descrita** (T-62):

| Campo de `AgentState` | Acciones que determina |
|-----------------------|------------------------|
| `legal_actions` | Las que no combinan nada: `signal`, `del-gate`, `del-signal`, `stop` |
| `new_gate.id`, `.sources`, `.outputs` | `not <id> <salida> <fuente>` y `and\|or <id> <salida> <fuente> <fuente>`, para cada salida de `outputs` y cada fuente que no esté en su lista |
| `open_outputs` | `out <puerto> <fuente>`, con cualquier fuente |
| `moves` | Estas tres plantillas, para que el estado se explique solo |

`AgentEpisode::legal_actions` sigue dando la lista entera a quien la quiera, y
un test comprueba en episodios aleatorios que ambas formas coinciden.

## Lo que ve el agente

| Sí | No |
|----|----|
| Id, nivel e interfaz de la tarea | La versión oficial ni sus métricas |
| La tabla completa hasta 6 entradas; más arriba, solo consultas (`test`) | Memoria de otros agentes |
| Su circuito parcial y las acciones legales | El mínimo de compuertas |
| La respuesta a su última acción y su recompensa | |
| Las reglas absolutas, en cada estado | |

`AgentState` se construye solo con la tarea y el circuito parcial: no lee la
memoria, así que no puede filtrarla.

## Tareas con memoria (T-63)

`EpisodeTask.goal` es `Combinational(Specification)` o `Sequential` (cables,
salidas observadas, máquina de referencia y definición en palabras).

| Lo que cambia | En una tarea con memoria |
|---------------|--------------------------|
| Estado | Sin tabla; `wires` (`q -> q_previous`) y `goal` |
| `spec <paso> <paso>…` | Lo que muestra la máquina desde el estado 0; un grupo de bits por paso, solo de las entradas que no mueve un cable; `-` si la entrada no está definida |
| `run <paso> <paso>…` | Lo mismo, pero con el circuito propio |
| `test`, `why` | Siguen valiendo sobre el circuito sin tiempo, con todas sus entradas |
| `stop` | `verify_sequence`: todas las secuencias. Si falla se dice la longitud, no los valores |
| Registro | El `.aoncir` guardado lleva `[temporal]` |
| Memoria canónica | Nunca (la memoria compara funciones) |

`SearchAgent` las abandona sin preguntar: preguntando entrada por entrada no se
aprende una máquina. Un test resuelve todas las de `solutions_11_13.txt` por el
coordinador y reproduce cada registro.

## Recompensa

| Momento | Evento | Valor |
|---------|--------|-------|
| Cada paso | Acción aceptada | +0,01 (suma máxima 0,5) |
| | Acción rechazada | −0,05 |
| | Compuerta prohibida | −0,5 |
| Cierre correcto | Correctitud | +10 |
| | Optimización | +2 · min(1, mínimo / compuertas) |
| | Elegancia | +0,5 · señales compartidas / compuertas |
| | Penalización | −0,2 por señal muerta |

**La correctitud domina:** el total de un intento correcto es como mínimo 1; el
de uno incorrecto, como máximo 0,5. No hay crédito parcial.

## `.aonclg`

Representación elegida: **TOML** (cierra P-03). Contiene la tarea, el agente, la
versión de AONIX, cada paso (orden, aceptada, respuesta, recompensa,
compuertas) y el resultado, con el `.aoncir` final si el circuito llegó a
completarse.

- Se crea una sola vez (`create_new`): un registro cerrado no se sobrescribe.
- `replay(tarea)` vuelve a ejecutar los pasos y exige las mismas respuestas, la
  misma recompensa y el mismo hash: esa es la reconstrucción bit a bit.
- Un intento que nunca completó un circuito se registra sin hash. [04] pide que
  todo registro apunte a un `.aoncir`, pero el ciclo de vida de [12] registra
  también los fracasos; manda el segundo (T-44).

## Fuera de alcance

Modos de estudio, rasgos estructurales por estado y marcas de tiempo. El
protocolo para otro proceso está en
[protocolo](../../formatos/protocolo.md) y lo sirve el coordinador.

[04]: ../../formatos/aonclg/04-especificacion.md
[12]: ../curriculo/12-especificacion-de-tareas.md
