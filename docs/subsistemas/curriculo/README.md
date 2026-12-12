# Currículo y tareas (capa 10)

**Crate:** `aonix-curriculum`.
**Estado:** niveles 0–10 implementados (Fases 7 y 12). Niveles 11–13, pendientes.
**Cómo funciona:** [interno.md](interno.md) · [plan seguido](plan-fase-7.md).

```powershell
cargo run -q -p aonix-cli -- play yo
```

Dentro, `tasks` lista las tareas y `play <tarea>` empieza una. El progreso y la
memoria quedan en `aonix-data/` (ignorada por git).

## Qué es

Organiza el aprendizaje en niveles tipo videojuego (0 a 13 mínimo), define las
tareas de cada nivel y decide cuándo un agente avanza. Una tarea es una misión:
interfaz (puertos), especificación, pruebas requeridas, criterios de éxito y
fallo, y qué ve el agente.

## Norma

| Documento | Contenido |
|-----------|-----------|
| [06 — Sistema curricular](06-sistema-curricular.md) | Anatomía de nivel y tarea; niveles 0–13; criterios de avance; retroceso; matriz normativa de avance por nivel |
| [12 — Especificación de tareas](12-especificacion-de-tareas.md) | Estructura formal de `Task`, `Specification`, `SuccessCriteria`, `FailureCriteria`, `AgentVisibilitySet`; ciclo de vida; reglas absolutas de una tarea |
| [20 — Catálogo niveles 0–5](20-catalogo-tareas-0-5.md) | Las 41 tareas obligatorias de los niveles 0–5, cada una con interfaz, spec, pruebas y solución óptima esperada |

## Pendiente

- Niveles 11–13 (Fase 13 del [roadmap](../../proyecto/11-roadmap.md)).
- Versión y hash por tarea, para el registro `.aonclg` (Fase 11).
- Explicación humana, que la matriz recomienda en los niveles 4 y 5 (Fase 8).
- Estabilidad por semillas, diversidad y repaso de niveles anteriores.
