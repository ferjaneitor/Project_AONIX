# 01 — Estado actual del repositorio

Fotografía tomada el 2026-12-11 sobre `master` (commit `8a4cd58`, 11 commits).

## Tamaño

| Parte | Líneas |
|-------|--------|
| Documentación normativa (`docs/00`–`25`, glosario, PROGRESS) | ~9 100 |
| Código Rust (fuente + tests, 10 crates) | ~9 850 |
| Tests | 233, todos en verde (`cargo test --workspace`) |
| Fixtures `.aoncir` | 9 válidos + 23 inválidos |
| CI | **no existe** (no hay `.github/` ni equivalente) |

La documentación describe 15 capas y 10 tipos de memoria; el código implementa
7 capas (1, 2, 4, 5, 6, 7, 8, 9 parcial) más el optimizador.

## Grafo de dependencias entre crates

```
aonix-core  (modelo + .aoncir: parse, validate, write, hash)
   ▲
   ├── aonix-sim        (simulación)
   │      ▲
   │      ├── aonix-verify   (spec + verificación exhaustiva)
   │      │      ▲
   │      │      └── aonix-test   (generadores + suites + regresión)
   │      └── aonix-opt      (optimizador)  ──► también aonix-eval
   ├── aonix-validate   (acciones + BuildState)
   ├── aonix-eval       (métricas + comparador)
   │      ▲
   │      └── aonix-memory   (store flat-file)
   │
aonix (facade: re-exporta todo; aquí viven TODOS los tests de integración)
   ▲
aonix-cli (binario `aonix-cli`)
```

Las dependencias respetan las reglas de `docs/02` (las capas bajas no dependen
de las altas). Esto **se mantiene**.

## Qué hace cada crate (realidad, no intención)

| Crate | Hace | No hace (aunque los docs lo describen) |
|-------|------|----------------------------------------|
| `aonix-core` | Tipos del modelo, `CircuitBuilder` con chequeos de unicidad, referencias, ciclos; parser TOML estricto (`deny_unknown_fields`); validación de grupos semánticos **sobre el documento TOML**; writer; hash `blake3` | No conserva `[meta]` (el writer emite `name = "unnamed_circuit"`); no comprueba productor único por señal; no comprueba que cada señal usada tenga productor |
| `aonix-sim` | Simulación de un vector, por lotes y tabla de verdad completa (≤ 20 entradas) | Recalcula el orden topológico **en cada vector**; sin modos incremental, por cono ni trazado |
| `aonix-validate` | `Action` (6 tipos), `BuildState` con validación previa y `finalize()` | Devuelve tipos de acción legales, no la **lista concreta** de acciones legales que pide `docs/08`/`docs/16`; sin persistencia de episodio |
| `aonix-verify` | `Specification` = tabla de verdad o `fn` de referencia; PASA/FALLA con casos fallidos | Una tabla de verdad **parcial** pasa si las filas presentes coinciden; la spec por función no es serializable |
| `aonix-eval` | Conteos, profundidad, muertas, fan-in/out, reuso, costo; comparador lexicográfico | El ranking por defecto no coincide con `docs/13`/`docs/19` |
| `aonix-memory` | `active.aoncir` + `history/` + `experimental/`, rename atómico, dedupe por hash | **No exige verificación** ni igualdad de interfaz; sin bloqueo entre procesos; guarda meta genérico |
| `aonix-test` | Exhaustiva / aleatoria con semilla / casos límite genéricos / regresión en memoria | La regresión no persiste entre ejecuciones; no hay casos límite por familia (`docs/22`) |
| `aonix-opt` | 4 transformaciones (A.1, A.3, B.1, E.1), punto fijo, equivalencia contra el original | **Pierde los grupos semánticos**; equivalencia solo muestreada por encima de 16 entradas |
| `aonix` | Re-exporta; aloja los 13 archivos de tests de integración | — |
| `aonix-cli` | `validate`, `hash`, `canon`, `simulate`, `truth-table`, `mem …` | `mem promote` promueve sin spec ni verificación |

## Flujo de datos real

```
 .aoncir (texto)
     │ parse()                       ← valida TOML, versión, grupos, C1/C2
     ▼
 Circuit (inmutable, sin meta)       ← CircuitBuilder::finish(): unicidad,
     │                                  referencias, salidas asignadas, DAG
     ├──► simulate()   (topo-sort por vector, mapas de String)
     ├──► verify()     (llama simulate 2^n veces)
     ├──► evaluate()   (recorre el grafo otra vez)
     ├──► optimize()   (reconstruye el circuito vía Working → builder,
     │                  sin grupos semánticos; equivalencia = 2·2^n simulaciones
     │                  por cada candidato)
     └──► MemoryStore::promote()  (write() con meta genérico, compara métricas,
                                   NO verifica)
```

Cada flecha reconstruye por su cuenta los mapas "señal → compuerta productora",
alcanzabilidad u orden topológico. Ver hallazgo H-12.

## Qué está realmente probado

- Parser: cada regla de rechazo tiene su fixture inválido. Bien cubierto.
- Roundtrip `parse ∘ write`: probado sobre los fixtures, no sobre circuitos
  generados al azar.
- Simulador: tablas de verdad de los fixtures pequeños (≤ 3 entradas).
- Verificador / suites / optimizador / memoria: probados con AND, half adder y
  full adder de 1 bit.

**No hay ningún test con más de 3 entradas**, ni con circuitos de más de ~15
compuertas, ni de rendimiento. Los criterios de aceptación del roadmap hablaban
de `four_bit_full_adder` (Fases 2 y 6) y `eight_bit_full_adder` (Fase 5); se
dieron por cumplidos con versiones de 1 bit. Ver hallazgo H-20.
