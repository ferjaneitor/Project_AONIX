# Coordinador central (capa 15)

**Crate:** `aonix-coord`.
**Estado:** implementado (Fase 10).
**Cómo funciona:** [interno.md](interno.md).

```powershell
cargo run -q -p aonix-cli -- run func2_6
```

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

