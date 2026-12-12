# Validador de acciones (capa 4)

**Crate:** `aonix-validate` (`crates/aonix-validate/src/`), re-exportado como `aonix::validate`.
**Estado:** implementado (Fase 2).
**Funcionamiento interno:** [interno.md](interno.md).

## Qué es

Decide si una acción propuesta por un agente es legal **antes** de aplicarla.
Un agente construye un circuito acción por acción sobre un `BuildState`; al
final, `finalize()` produce un `Circuit`. Los rechazos son de nivel **L0**
([docs/14](../../arquitectura/14-rechazo.md)).

## Norma aplicable

| Documento | Contenido |
|-----------|-----------|
| [08 — Acciones y recompensas](08-acciones-y-recompensas.md) | Catálogo de acciones permitidas y prohibidas, lista de acciones legales, función de recompensa (esta última la usará la [traducción para IA](../traduccion-ia/README.md)) |
| [14 — Rechazo](../../arquitectura/14-rechazo.md), nivel L0 | Causas y retroalimentación |
| [16 — Visibilidad](../traduccion-ia/16-limites-de-visibilidad.md) | La lista de acciones legales es la cara visible del agente |

## Norma vs realidad

| Requisito | Estado |
|-----------|--------|
| Rechazar compuertas distintas de AND/OR/NOT | ✅ `Action::create_gate` y `GateKind` |
| Señales indefinidas, nombres duplicados, aridad, ciclos | ✅ |
| Lista **explícita** de acciones legales | 🟡 solo tipos de acción (`legal_action_kinds`) — H-19 |
| Acciones de control e introspección (simular, consultar métricas…) | ⬜ |
| Acciones incompatibles con el nivel actual | ⬜ (necesita currículo) |
| Bloquear escritura de memoria sin validación | ⬜ (necesita coordinador) |
