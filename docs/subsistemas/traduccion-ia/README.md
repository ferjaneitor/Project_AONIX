# Traducción para IA (capa 12)

**Crate previsto:** `aonix-trans-ai`.
**Estado:** sin implementar (**Fase 9**).

## Qué es

Convierte el mundo formal en lo que consume un modelo de IA: estado del
episodio, **lista explícita de acciones legales**, recompensa parcial, errores y
pruebas fallidas, métricas y progreso. La IA responde con acciones formales que
pasan por el [validador](../validador/README.md), nunca con texto libre. Esta
capa no genera acciones: solo describe el estado.

## Norma

| Documento | Contenido |
|-----------|-----------|
| [16 — Límites de visibilidad](16-limites-de-visibilidad.md) | Qué ve el agente siempre, bajo modo explícito y nunca; pruebas de filtración; reward hacking |
| [08 — Acciones y recompensas](../validador/08-acciones-y-recompensas.md) | Función de recompensa: jerarquía absoluta, componentes, shaping; "la recompensa no es la verdad" |
| [04 — `.aonclg`](../../formatos/aonclg/04-especificacion.md) | Formato donde se capturan las trayectorias |

## Entregables previstos (docs/11, Fase 9)

Serialización del estado (parcial y completo), lista enumerable de acciones
legales, serialización de recompensa parcial, captura de trayectoria para
`.aonclg`.

**Criterio de aceptación:** una IA externa consume el estado, elige una acción
legal y el coordinador la procesa; la trayectoria permite reconstruir el
episodio bit a bit.

## Dependencias con la revisión

`BuildState::legal_action_kinds` devuelve tipos, no acciones concretas (H-19).
