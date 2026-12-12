# 06 — Decisiones abiertas

Cada decisión trae una recomendación. Las marcadas **bloquea** deben responderse
antes de empezar la etapa indicada; el resto puede esperar.

| # | Decisión | Bloquea | Recomendación |
|---|----------|---------|---------------|
| D-1 | Garantía por encima del límite exhaustivo | — | **Aceptada y aplicada** el 2026-12-11: muestreo declarado |
| D-2 | Hash independiente de nombres para deduplicar | — | **Aceptada y aplicada** el 2026-12-11 |
| D-3 | Qué formas de especificación de docs/12 implementar primero | — | **Aceptada y aplicada** el 2026-12-11 |
| D-4 | Fusionar `aonix-test` en `aonix-verify` | — | **Aceptada y aplicada** el 2026-12-11 |
| D-5 | Ranking por defecto | — | **Aceptada y aplicada** el 2026-12-11: según la norma |
| D-6 | Tests de integración por crate | — | Solo al tocar cada crate |
| D-7 | Secciones opacas al reescribir `.aoncir` | — | **Aceptada y aplicada** el 2026-12-11: conservar `[layout]`; descartar `[metrics]`/`[verification]`/`[history]` |
| D-8 | CI | — | **Aceptada y aplicada** el 2026-12-11: GitHub Actions |
| D-9 | Estado de la documentación normativa | — | **Aplicada** el 2026-12-11: bloque de estado en cada documento |
| D-12 | Qué hacer con `docs/21 §gates` (H-30) | — | Añadir la regla de un solo productor; quitar la excepción de la regla 5; aplicar la regla 8 o quitarla |
| D-10 | ¿El hash incluye `predecessor`? | — | **Aceptada y aplicada** el 2026-12-11: no lo incluye |
| D-11 | Qué lado manda en cada contradicción de la norma (H-27) | — | **Aceptada y aplicada** el 2026-12-11 (la fila del ranking depende de D-5) |

---

### D-1. ¿Qué garantía dar por encima de 20 entradas?

Con simulación bit-paralela, la verificación exhaustiva de 20–24 entradas pasa
a ser barata. Por encima (sumador de 16 bits = 33 entradas) no hay exhaustiva
posible.

- **(a) Muestreo declarado.** Vectores aleatorios con semilla + casos límite,
  y el reporte dice `Sampled { vectors }`. Cero dependencias. Es lo que exige
  hoy la matriz de `docs/07` para niveles medianos.
- **(b) Solver SAT** (crate externo, p. ej. `varisat` o `splr`). Prueba formal
  de equivalencia. Añade una dependencia y complejidad.
- **(c) BDD propio.** Prueba formal sin dependencia, pero es un subproyecto
  entero y explota en multiplicadores.

**Recomendación:** (a) ahora; reconsiderar (b) al llegar a la Fase 12 (ALU,
sumadores de 16/32 bits).

### D-2. ¿Deduplicar por forma funcional en lugar de por nombres?

Hoy dos circuitos idénticos con una señal interna renombrada tienen hash
distinto y se guardan dos veces. Con agentes que inventan nombres, la
deduplicación será casi nula.

**Recomendación:** sí. Mantener el hash actual (identifica el archivo exacto) y
añadir uno sobre la `Netlist` con nombres internos canónicos para deduplicar.
No es equivalencia funcional completa (dos circuitos distintos que calculan lo
mismo siguen siendo distintos), solo invariancia al renombrado.

### D-3. ¿Qué formas de especificación implementar primero?

La norma ya fija el modelo: `docs/12` define cinco formas de `Specification`.
La decisión es solo el orden en que se implementan.

| Forma (docs/12) | Hoy en el código | Para qué sirve |
|-----------------|------------------|----------------|
| `TruthTable { rows, coverage: complete \| partial }` | Sin campo `coverage` (H-08) | Hasta ~16 entradas |
| `ReferenceCircuit { circuit_hash }` | No existe | Escala como la simulación; verificar = comprobar equivalencia. Si el agente lo ve, ve la solución: lo controla `docs/16` |
| `ReferenceFunction { impl: software_function_id }` | Existe como puntero `fn`, no por id de catálogo (H-09) | Familias parametrizadas (`adder`, `comparator`…) |
| `PropertyList` | No existe | Propiedades cuantificadas (simetría de la suma, salida one-hot…) |
| `TemporalSpec` | No existe | Niveles ≥ 11 |

**Recomendación:** en la Etapa 4, `TruthTable` con `coverage` y
`ReferenceCircuit`; `ReferenceFunction` por catálogo cuando la Fase 7 lo
necesite (el catálogo de docs/20 la usa); `PropertyList` y `TemporalSpec`
en las fases que las requieren.

### D-4. ¿Fusionar `aonix-test` dentro de `aonix-verify`?

`aonix-test` solo elige entradas y llama a `verify_inputs`; ambos deciden PASA
o FALLA. Separados obligan a exponer detalles internos de `verify` y a mantener
dos crates para una responsabilidad.

**Recomendación:** sí, como módulo `aonix_verify::suite`. La facade sigue
ofreciendo `aonix::testing`, así que nada externo cambia.

### D-5. ¿Qué ranking por defecto?

- Norma (`docs/13`, `docs/19`): `gate_count, depth, dead_signals, fan_out_max, …`
- Código: `gate_count, depth, dead_signals, reuse`

**Recomendación:** seguir la norma (cambiar el código). Si se prefiere el
criterio `reuse`, entonces cambiar la norma y dejarlo escrito.

### D-6. ¿Mover los tests de integración a cada crate?

**Recomendación:** no como tarea aparte. Cuando una etapa toque un crate, sus
tests propios se mueven a ese crate; los de pipeline completo se quedan en la
facade.

### D-7. ¿Qué pasa con `[verification]`, `[metrics]`, `[layout]`, `[history]` al reescribir?

Hoy se aceptan al leer y se pierden al escribir.

**Recomendación:**
- `[layout]`: conservar tal cual (la visualización, Fase 11, lo necesitará).
- `[metrics]` y `[verification]`: no conservar; se recalculan y, guardados,
  podrían contradecir la verdad técnica.
- `[history]`: sustituido por `predecessor` + directorio `history/` de la memoria.

### D-8. ¿CI?

El repositorio tiene remoto en GitHub.

**Recomendación:** GitHub Actions con un único job: `cargo test --workspace`,
`cargo clippy --workspace --all-targets -- -D warnings`,
`cargo doc --workspace --no-deps` con `RUSTDOCFLAGS=-D warnings`.

### D-9. ¿Cómo distinguir norma vigente de visión futura en `docs/`?

Hay 9 100 líneas de documentación normativa para 7 capas implementadas; un
lector no sabe qué se cumple hoy.

**Recomendación:** no reescribir el texto normativo. Añadir al inicio de cada
documento un bloque con su estado de implementación.

**Aplicada el 2026-12-11** a petición del usuario ("dejar absolutamente todo
claro"). Cada documento normativo empieza con un bloque delimitado por
`<!-- estado:inicio -->` y `<!-- estado:fin -->` que dice qué partes están
implementadas, cuáles no, qué afirmaciones están desactualizadas y con qué
hallazgo se relacionan. El texto normativo debajo del bloque no se tocó.

### D-10. ¿El hash canónico incluye `predecessor`?

- `docs/21` (§meta y garantía 4): sí, "topología abstracta y `predecessor`".
- `docs/03`, `docs/19` y el código: no, solo topología.

Si lo incluyera, el mismo circuito tendría hashes distintos según su historia:
la deduplicación de `docs/19` ("dos versiones con el mismo hash son la misma
versión estructural") dejaría de funcionar, y el hash de un archivo dependería
de en qué memoria se guardó.

**Recomendación:** no lo incluye. Corregir `docs/21` (cambio de norma, auditable
según `docs/25`).

### D-11. ¿Qué lado manda en cada contradicción de la norma?

Las contradicciones están en H-27. Recomendación fila por fila:

| Tema | Recomendación | Motivo |
|------|---------------|--------|
| Circuitos sin compuertas | Permitirlos; corregir `docs/21` validación 3 | Una salida conectada a una entrada es un circuito legítimo (nivel 0, `pass_through`) |
| Hash y `predecessor` | Ver D-10 | — |
| Ranking por defecto | Ver D-5 | — |
| Borrar señal | Mantener el código (sin productor ni consumidor) y precisar `docs/08` | La versión de la norma borraría señales con productor, rompiendo el grafo |
| Borrar compuerta | Mantener el código y quitar "batch" de `docs/08` hasta que existan acciones por lotes | No hay acciones por lotes |
| Campos de puerto obligatorios | Mantener el código (opcionales, `""` por defecto) y corregir `docs/21` P.2 | Mismo significado, menos ruido en los archivos |
| Límite exhaustivo de Fase 2 | Corregir `docs/11` a 20 | El valor real y el de `docs/07` (≤ 20) coinciden |
| Fase 0 y decisiones "pendientes" | Corregir `docs/03`, `docs/05`, `docs/11`, `docs/17` | Ya se decidieron (T-01, T-02, T-09) |

---

### Pendientes heredados (sin cambios)

- Backend de Vulkan (`ash` / `wgpu` / `vulkano`) — Fase 11.
- Licencia del proyecto.

### D-12. Reglas de `docs/21 §gates` (H-30)

| Regla | Recomendación | Motivo |
|-------|---------------|--------|
| "Una señal tiene un solo productor" (no está escrita) | Añadirla | Ya se exige en el código |
| 5: la salida de una compuerta puede ser un puerto de salida | Quitar la excepción | `[[outputs]]` ya conecta señales a puertos; una sola forma de hacerlo |
| 8: ids de compuerta `xor*`, `nand*`… prohibidos | Quitarla | Un id es un nombre; R2 ya la impone el tipo de compuerta, y las señales ya admiten esos nombres |

No bloquea ninguna etapa.

