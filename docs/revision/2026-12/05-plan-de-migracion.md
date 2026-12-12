# 05 — Plan de migración

Reglas para todas las etapas:

- **Una etapa = un commit (o PR) con todos los tests en verde.** Nunca se
  mezclan dos etapas.
- Cada etapa empieza escribiendo los tests que demuestran el problema (rojos) y
  termina cuando están verdes junto con los 233 existentes.
- `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`
  y `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` al cerrar cada etapa.
- `progreso.md` recibe una entrada por etapa.
- Las fases nuevas del roadmap (7 en adelante) **no empiezan** hasta cerrar la
  Etapa 7.

Tamaño orientativo: **S** = horas, **M** = un día, **L** = varios días.

---

## Etapa 0 — Red de seguridad y documentación honesta (S)

**Estado (2026-12-11):** hechos los cinco puntos (se declara `rust-version` en
lugar de `rust-toolchain.toml`, que descargaría otro toolchain). Para cerrar
la etapa falta ver el CI en verde en GitHub: aún no se ha ejecutado.

Sin cambiar comportamiento.

1. `progreso.md`: quitar las filas duplicadas de Fases 5–7; anotar en las
   Fases 2, 5 y 6 que el criterio se validó con 1 bit y que queda pendiente
   re-certificarlo (Etapa 7).
2. Corregir la norma según D-10 y D-11 (contradicciones de H-27): `docs/03`,
   `docs/05`, `docs/08`, `docs/11`, `docs/17`, `docs/21`. Cada corrección
   actualiza también el bloque de estado del documento.
3. Fijar el toolchain con `rust-toolchain.toml` y corregir los 15 avisos
   `collapsible_if` (H-28; cambio mecánico, sin efecto en el comportamiento).
   Después, CI según D-8: `test`, `clippy -D warnings`, `doc -D warnings`.
4. Línea base de rendimiento: un test `#[ignore]` (sin dependencias) que mida
   tabla de verdad exhaustiva de 16 y 20 entradas y la equivalencia del
   optimizador sobre un circuito de 16 entradas. Los valores de referencia ya
   medidos fuera del repo están en H-13 (11,8 s para 20 entradas; 2,5 s para
   optimizar 16 entradas); el test los reproduce dentro del repo.
5. Generador de fixtures de prueba (helper de test, no API pública):
   sumador ripple-carry de N bits en AND/OR/NOT, para N = 4 y 8.

**Hecho cuando:** CI verde; tiempos base anotados; fixtures de 4 y 8 bits
cargan y simulan.

## Etapa 1 — Núcleo hermético (M) · H-02, H-03, H-04, H-07, H-14

**Estado (2026-12-11):** completa. Además resolvió H-05 (de la Etapa 5) y
añadió `BuildState::with_semantic_groups`. De H-14 quedan las recursiones del
evaluador (Etapa 2) y del validador.

1. Tests rojos: fixtures `invalid/multiple_drivers.aoncir`,
   `invalid/undriven_signal.aoncir`; test de builder con grupo incoherente.
2. `Gate`: campos privados + getters. Arreglar todos los usos en el workspace.
3. `CircuitBuilder::finish`: productor único, toda señal referenciada tiene
   productor, validación de grupos tipada, ciclos con Kahn iterativo.
4. Mover las reglas A/B de `format/aoncir/validate.rs` al modelo; borrar las
   listas de cadenas duplicadas.
5. Comprobar que los 24 fixtures inválidos siguen fallando **con el mismo
   error** (el tipo de error es parte del contrato de `docs/14`).

**Hecho cuando:** ningún `Circuit` válido puede fallar al simular (test que lo
recorre sobre todos los fixtures válidos); los fixtures nuevos se rechazan.

## Etapa 2 — `Netlist` y simulación bit-paralela (L) · H-12, H-13, H-15

**Estado (2026-12-11):** completa. La equivalencia del optimizador ya usa los
bloques (parte del punto 4 de la Etapa 5) y su límite subió a 20. Mejora
medida: ~100× en tabla exhaustiva, ~1000× en `optimize`.

1. Test dorado antes de tocar nada: guardar la tabla de verdad de cada fixture
   válido con el simulador actual.
2. `aonix-core::netlist`: construcción desde `&Circuit`, orden topológico,
   niveles, fanout, vivos. Iterativo.
3. `aonix-sim`: `eval_block` sobre `u64`; reimplementar `simulate`,
   `simulate_batch`, `simulate_exhaustive` encima. Borrar `topological_order.rs`
   (o dejar `compute_topological_order` como envoltorio de `Netlist` si alguien
   externo lo usa).
4. `aonix-eval`: métricas leyendo `Netlist`; borrar sus recorridos recursivos.
5. Una sola constante de límite exhaustivo; un solo `SplitMix64`.

**Hecho cuando:** las tablas doradas coinciden bit a bit; las métricas de los
fixtures no cambian; el benchmark de la Etapa 0 mejora (se anota el factor).

## Etapa 3 — Documento con meta (M) · H-06, H-23

**Estado (2026-12-11):** completa. `parse`/`write` conservan su firma y se
añaden `parse_document`/`write_document` (T-26). La memoria conservará el
meta en la Etapa 4.

1. Test rojo: `parse → write → parse` conserva `name`, `version`, `level`,
   `task_id`, `predecessor`, `status`, `author`, `created_at`, `parameters`.
2. Tests rojos de validación de meta (H-23): `name` no `snake_case` o
   reservado, `status` fuera del conjunto normado, `version` no SemVer,
   `parameters` con valores no permitidos, `hash_canonical` declarado distinto
   del calculado → errores L3 de `docs/14`.
3. `CircuitDocument { meta, circuit }`; `parse` lo devuelve; `parse_circuit`
   como atajo compatible.
4. Validación de `Meta` en el parser. `hash_canonical` vacío o ausente se
   acepta (se calcula); si viene, debe coincidir. Los fixtures dejan de usar
   `"blake3:placeholder"`.
5. `write(&CircuitDocument)` escribe el `hash_canonical` real; secciones
   opacas según D-7.
6. El hash no cambia (test: mismo hash antes y después para todos los fixtures).

**Hecho cuando:** roundtrip completo de meta; meta inválido rechazado; hashes
idénticos a la Etapa 2.

## Etapa 4 — Verificación con autoridad (L) · H-01, H-08, H-09, H-11, H-25

**Estado (2026-12-11):** completa. Además: la memoria exige la misma función
que la versión oficial (T-29) y ya escribe `status` y `predecessor` (parte
del punto 4 de la Etapa 6).

1. Tests rojos: promover una AND sobre el full adder debe fallar; tabla
   parcial sin `coverage: partial` declarado debe ser error; entrada sin fila
   no se salta en silencio; promover un circuito con señales muertas como
   oficial activo debe fallar (H-25).
2. `Specification` según `docs/12` y D-3: `TruthTable` con `coverage`,
   `ReferenceCircuit`.
3. `Verified` con constructor privado; `verify` lo devuelve en PASA con
   cobertura completa.
4. Fusionar `aonix-test` en `aonix-verify` si D-4 = sí (la facade sigue
   exponiendo `aonix::testing`).
5. `aonix-memory::promote` exige `Verified` + interfaz idéntica + cero señales
   muertas (`docs/13` regla 26) + ranking de la tarea. El test
   `phase4_memory.rs`, que hoy instala el full adder redundante como primer
   oficial activo, se ajusta: el redundante va a `experimental/`.
6. CLI: `mem promote <root> <name> <params> <file> --spec <archivo>`.
7. `DEFAULT_RANKING` según D-5.

**Hecho cuando:** no compila ninguna llamada a `promote` con un `Circuit` sin
verificar; los tests rojos están verdes.

## Etapa 5 — Optimizador fiel (M) · H-05, H-10, H-17

**Estado (2026-12-11):** completa.

1. (Los grupos ya se conservan desde la Etapa 1; queda la etiqueta de señales
   sin grupo, docs/24 §U.3.) Tests rojos: una
   transformación cuya primera oportunidad se rechaza prueba la siguiente.
2. `CircuitBuilder::from_circuit` + `redirect`/`remove_*`; borrar `Working`.
3. Transformaciones devuelven lista de oportunidades.
4. Equivalencia vía `aonix-verify`/`aonix-sim`; borrar `equivalence.rs`.
5. `OptReport` declara el tipo de garantía obtenida (D-1).

**Hecho cuando:** el sumador redundante de **4 bits** se reduce al canónico y
conserva grupos; el reporte dice `Exhaustive`.

## Etapa 6 — Memoria robusta e identidad funcional (M) · H-16, H-18

**Estado (2026-12-11):** completa. El temporal conserva un nombre fijo: el
bloqueo por clave ya serializa a los escritores (T-34).

1. Bloqueo por clave, temporal único, `fsync`, validación de `hash_hex`.
2. Test de concurrencia: N hilos promoviendo a la vez → histórico completo,
   un único activo.
3. Si D-2 = sí: hash de forma funcional; dedupe con él. Test: mismo circuito
   con nombres internos distintos → `AlreadyActive`.
4. `predecessor`/`status` escritos en el meta.

**Hecho cuando:** el test de concurrencia pasa 100 de 100 ejecuciones.

## Etapa 7 — Re-certificación (S)

**Estado (2026-12-11):** completa (`recertification.rs` y
`optimizer_fidelity.rs`). Faltaba persistir la regresión: se añadió.

Re-ejecutar los criterios **originales** del roadmap:

| Fase | Criterio original |
|------|-------------------|
| 2 | Construir `four_bit_full_adder` acción por acción y verificarlo exhaustivamente |
| 5 | `eight_bit_full_adder`: exhaustiva + aleatoria + límite + regresión **persistida** |
| 6 | `four_bit_full_adder` redundante → canónico, sin regresiones |
| 4 | Promoción, reemplazo y recuperación con circuitos **verificados** |

Actualizar `progreso.md` y `README.md` (estado, número de tests). Después,
retomar la **Fase 7 — Currículo** sobre esta base.

---

## Dependencias entre etapas

```
0 ──► 1 ──► 2 ──► 3 ──► 4 ──► 5 ──► 7
                        │
                        └──► 6 ──► 7
```

- 1 antes que 2: la `Netlist` asume productor único.
- 3 antes que 4: `Verified` transporta el documento con meta.
- 5 y 6 son independientes entre sí; ambas necesitan 4.

## Riesgos

| Riesgo | Mitigación |
|--------|------------|
| Cambiar la API pública rompe la CLI y los tests | Mantener envoltorios con la firma actual (`parse_circuit`, `simulate`) mientras se migra |
| La simulación bit-paralela introduce un error sutil | Tablas doradas de la Etapa 2 + test diferencial viejo-vs-nuevo antes de borrar el simulador viejo |
| Un fixture inválido cambia de tipo de error | Los tests de `parse_invalid.rs` ya comprueban la variante exacta; no se relajan |
| Alcance que crece (tentación de empezar la Fase 7 a la vez) | Regla: ninguna fase nueva hasta cerrar la Etapa 7 |
