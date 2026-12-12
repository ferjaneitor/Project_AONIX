# Revisión estructural de AONIX (diciembre 2026)

> Documento de trabajo. **Antes de escribir código.** Aquí se analiza el estado
> real del repositorio, qué se mantiene, qué se cambia y en qué orden. Nada de
> lo descrito aquí está implementado todavía.

## Estado al 2026-12-11: plan aplicado

Las etapas 0–7 están hechas. Los documentos 01 (estado) y 02 (hallazgos)
describen lo que había **antes**; cada hallazgo dice si se resolvió.

Queda abierto:

| Qué | Dónde |
|-----|-------|
| El CI no se ha ejecutado nunca (falta un pull request) | Etapa 0 |
| Copias y recursión de grafo en el validador de acciones | H-12, H-14 |
| Lista explícita de acciones legales | H-19, Fase 9 |
| Reglas de etiquetas por nivel y categoría 8 | H-26, Fases 12–13 |
| Formato de archivo para tablas y funciones por id | H-09, Fase 7 |
| Código anterior sin formatear con `rustfmt` | H-29 |
| Tests de integración por crate; reglas de `docs/21 §gates` | D-6, D-12 |

## Por qué existe esta revisión

Las fases 1–6 están marcadas como "completas y verificadas" y los 233 tests
pasan. Pero al leer el código completo aparecen:

- **Agujeros de corrección en el núcleo** que los tests no cubren (circuitos
  inválidos que el parser acepta como válidos).
- **Una violación del principio rector**: la memoria canónica puede promover a
  "oficial activo" un circuito que **nunca pasó por el verificador**.
- **La misma lógica de grafo reimplementada 5 veces** (con `String` como clave),
  lo que hace el sistema lento y propenso a divergencias.
- **Pérdida de información** en el pipeline (metadatos `[meta]`, grupos
  semánticos tras optimizar).
- **Validación incompleta del formato**: el parser no comprueba nada de
  `[meta]` (nombre, estado, versión, hash declarado).
- **Deriva entre documentación y realidad** (criterios de aceptación rebajados,
  ranking por defecto distinto al normativo, tabla duplicada en el progreso) y
  **contradicciones dentro de la propia norma**.

En total, 30 hallazgos (4 críticos); 16 de ellos reproducidos ejecutando la CLI
o un programa de prueba. Resumen en
[02-hallazgos.md](02-hallazgos.md#resumen).

Seguir con la Fase 7 (currículo) encima de esto multiplicaría el coste de
arreglarlo después. Por eso se para aquí.

## Documentos

| # | Documento | Qué responde |
|---|-----------|--------------|
| 01 | [Estado actual](01-estado-actual.md) | Qué hay hoy, cómo fluye la información, qué está realmente probado |
| 02 | [Hallazgos](02-hallazgos.md) | Cada problema encontrado, con evidencia y severidad |
| 03 | [Mantener / cambiar / eliminar](03-mantener-cambiar-eliminar.md) | Veredicto por componente |
| 04 | [Arquitectura propuesta](04-arquitectura-propuesta.md) | Cómo debe quedar la estructura |
| 05 | [Plan de migración](05-plan-de-migracion.md) | Orden de los cambios, cada uno verificable |
| 06 | [Decisiones abiertas](06-decisiones-abiertas.md) | Lo que el usuario debe decidir antes de empezar |

## Resumen ejecutivo

**Veredicto general:** la base es buena y **no hay que reescribir desde cero**.
El modelo de tipos (`GateKind` cerrado, identificadores validados), el formato
`.aoncir` en TOML, el hash `blake3`, la separación en crates por capa y la
batería de fixtures son decisiones correctas y se mantienen.

Lo que sí hay que reestructurar es **el interior**, en cuatro ejes:

1. **Núcleo hermético.** Un `Circuit` que existe debe ser siempre simulable:
   un único productor por señal, toda señal usada tiene productor, campos de
   `Gate` privados, grupos semánticos validados en el modelo y no solo en el
   documento TOML.
2. **Una sola representación compilada del grafo** (índices densos, orden
   topológico calculado una vez) que usen simulador, evaluador, optimizador y
   validador, en vez de cinco copias con `BTreeMap<String, …>`.
3. **Simulación bit-paralela** (64 vectores por pasada con `u64`) como única
   vía para verificar, ejecutar suites y comprobar equivalencias.
4. **Autoridad a nivel de tipos.** Igual que `GateKind` impide XOR, un tipo
   `Verified` (solo construible por `aonix-verify`) debe impedir que la memoria
   promueva algo no verificado.

Después de eso se retoma el roadmap (Fase 7) sobre una base fiable, y se
re-ejecutan los criterios de aceptación originales (sumadores de 4 y 8 bits),
que hoy se dieron por cumplidos con circuitos más pequeños.

## Cómo usar estos documentos

1. Leer 02 (hallazgos) y 06 (decisiones abiertas).
2. Responder las decisiones de 06.
3. Ajustar 04 y 05 según esas respuestas.
4. Solo entonces empezar la Etapa 0 del plan (05).
