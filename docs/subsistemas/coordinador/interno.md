# Coordinador — interno

Fase 10. Norma: [10 — Coordinador](10-coordinador.md). Diseñado el 2026-12-12.

## Ciclo de un episodio (`Coordinator::run`)

1. Se abre un `AgentEpisode` ([traducción para IA](../traduccion-ia/interno.md)).
2. El agente da líneas hasta `stop`, hasta abandonar o hasta un límite: 100 000
   pasos o 100 rechazos seguidos.
3. Si el verificador pasa: se optimiza, **se vuelve a verificar** (si no pasa,
   queda la versión del agente) y se ofrece a la memoria bajo su bloqueo. Las
   tareas con cables de realimentación no se ofrecen (T-63).
4. Si la tarea es del currículo, se apunta en el progreso del agente.
5. Se escribe el `.aonclg` en `<carpeta>/learning/<tarea>/<agente>-<n>.aonclg`,
   con lo ocurrido después del `stop` en `[aftermath]`.

Un fallo de la plataforma (disco) se anota en el registro y se devuelve como
error: no penaliza al agente.

## Agentes

| Agente | Cómo |
|--------|------|
| `SearchAgent` | La base de comparación: pregunta `spec <bits>` para todas las entradas, sintetiza un BDD reducido y lo teclea como acciones. Prueba varios órdenes de variables y se queda el menor. Hasta 16 entradas; las tareas con memoria las abandona |
| `StreamAgent` | Persona o programa externo: recibe el estado en TOML, una línea `---`, y responde una acción por línea |

Un agente solo usa la interfaz pública del episodio; la búsqueda no lee la
especificación por dentro.

`spec <bits>` es la consulta de caja negra que [16](../traduccion-ia/16-limites-de-visibilidad.md)
permite: la salida esperada para una entrada.

## La IA de otro proyecto

`serve` (`protocol.rs`, `aonix-cli serve`) atiende el
[protocolo](../../formatos/protocolo.md): cada episodio es un `Agent` más, cuyas
líneas llegan por JSON, así que pasa por el mismo ciclo que cualquier otro. Un
proceso juega muchos episodios seguidos.

El número del `.aonclg` se busca duplicando y bisecando, no probando desde 1: un
bucle de entrenamiento deja miles de registros por tarea.

## Concurrencia

La memoria ya promociona con un bloqueo por clave. El progreso de un agente se
actualiza con `progress/<agente>.lock`, y el nombre del registro se reserva con
`create_new`. Un test lanza 8 episodios a la vez sobre la misma tarea.

## Decisiones

- **Niveles en orden** (D15): `run` rechaza una tarea del catálogo de un nivel
  que el agente aún no ha abierto. Una tarea que no es del catálogo no tiene
  nivel y se juega siempre.
- La partida humana (`aonix-curriculum`) sigue promocionando por sí misma; hace
  de coordinador para quien juega.

## Fuera de alcance

Límite de tiempo, visualización durante el episodio (Fase 11) y memorias de
fallos, experimental u optimización como almacenes propios: el `.aonclg`
contiene esos datos.
