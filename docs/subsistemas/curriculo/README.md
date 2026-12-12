# Currículo y tareas (capa 10)

**Crate previsto:** `aonix-curriculum`.
**Estado:** sin implementar. Es la **Fase 7**, la siguiente del roadmap.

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

## Entregables previstos (docs/11, Fase 7)

1. Tipos `Task`, `Level`, `Progress`.
2. Niveles 0–5 con sus tareas catalogadas.
3. Condiciones de avance medibles.
4. Persistencia del progreso por agente.

**Criterio de aceptación:** un agente humano recorre los niveles 0–5 por la CLI
proponiendo acciones y recibiendo retroalimentación.

## Dependencias con la revisión

- `ReferenceCircuit` ya es serializable; faltan el formato de archivo de las
  tablas y las funciones por id de catálogo (H-09).
- La memoria ya exige verificación; las tareas fijarán qué especificación
  corresponde a cada clave.
- Las suites por nivel necesitan casos límite por familia (docs/22).
