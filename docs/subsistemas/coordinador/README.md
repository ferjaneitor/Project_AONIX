# Coordinador central (capa 15)

**Crate previsto:** `aonix-coord`.
**Estado:** sin implementar (**Fase 10**).

## Qué es

Orquesta todas las capas durante un episodio: carga la tarea, recibe acciones,
las pasa al validador, simula, verifica, mide, optimiza, decide la promoción y
cierra el episodio con persistencia completa. **No es una IA**: aplica reglas
formales. Es el **único** que puede mutar la memoria canónica, y solo a través
del verificador.

## Norma

| Documento | Contenido |
|-----------|-----------|
| [10 — Coordinador](10-coordinador.md) | Responsabilidades, flujo operativo completo, criterios de cierre, garantías, errores y recuperación, interfaz pública, concurrencia |

**Criterios de aceptación (docs/11):** episodio completo sobre
`four_bit_full_adder` con un agente de búsqueda exhaustiva pequeña (tarea →
construcción → verificación → optimización → comparación → promoción →
`.aonclg` → cierre); episodios concurrentes sin condiciones de carrera en la
memoria canónica.

## Dependencias con la revisión

- Hoy cualquiera puede llamar a `MemoryStore::promote` sin verificar (H-01).
  La propuesta es exigir un valor `Verified` que solo produce el verificador.
- La memoria no tiene bloqueo entre procesos (H-18), requisito para episodios
  concurrentes.
