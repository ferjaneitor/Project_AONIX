# 04 — Arquitectura propuesta

Objetivo: **mismas capas, mismo modelo, mismo formato**, pero con un núcleo que
no admita estados inválidos, una sola implementación de cada algoritmo de grafo
y la autoridad del verificador impuesta por tipos.

## 1. Principios de la reestructuración

1. **Si existe, es válido.** Todo `Circuit` construido con éxito se puede
   simular, medir y escribir sin errores en tiempo de ejecución.
2. **Una sola implementación por algoritmo.** Productores, orden topológico,
   niveles, alcanzabilidad y simulación viven en un único sitio.
3. **La autoridad se demuestra con tipos.** Igual que `GateKind` hace
   imposible un XOR, un valor `Verified` hace imposible promover sin verificar.
4. **Nada se pierde en el camino.** Meta, etiquetas y grupos sobreviven a
   parse → optimizar → memoria → write.
5. **Sin dependencias nuevas** salvo que una decisión de 06 lo pida.

## 2. Estructura de crates resultante

```
aonix-core
 ├── circuit_model/   Circuit, CircuitBuilder (más estricto), Gate (campos privados)
 ├── document/        CircuitDocument { meta: Meta, circuit: Circuit }      ← NUEVO
 ├── netlist/         Netlist: forma compilada con índices densos           ← NUEVO
 └── format/aoncir/   parse → CircuitDocument, write(&CircuitDocument), hash

aonix-sim       evaluación bit-paralela sobre Netlist (+ simulate/batch/exhaustive como envoltorios)
aonix-verify    Specification (datos), verify, suites (absorbe aonix-test), equivalence, Verified  ← D-4
aonix-eval      métricas leyendo Netlist; compare; ranking corregido
aonix-validate  Action + BuildState indexado
aonix-opt       transformaciones; edita vía CircuitBuilder::from_circuit; equivalencia de aonix-verify
aonix-memory    promote(key, Verified, ranking): exige verificación e interfaz idéntica
aonix           facade
aonix-cli       binario
```

Dependencias nuevas entre crates: `aonix-memory → aonix-verify` (para el tipo
`Verified`) y `aonix-opt → aonix-verify` (para la equivalencia). Ambas respetan
el sentido de capas de `docs/02`.

Las capas futuras (`aonix-curriculum`, `aonix-trans-*`, `aonix-coord`,
`aonix-vis`, `aonix-audit`) no cambian respecto al roadmap.

## 3. Núcleo hermético (`aonix-core`)

### 3.1 `Gate`
- Campos privados; lectura con `identifier()`, `kind()`, `inputs()`, `output()`.
- Única forma de crear: `Gate::new` (aridad estricta, como hoy).

### 3.2 `CircuitBuilder::finish` — invariantes nuevos
Además de los actuales (unicidad, referencias declaradas, salidas asignadas,
DAG, salidas no vacías, C1):

| Invariante | Hallazgo |
|------------|----------|
| Cada señal interna tiene **exactamente un** productor | H-02 |
| Toda señal referenciada (por compuerta o salida) tiene productor | H-03 |
| Grupos semánticos: A1–A7 y B1–B2 comprobados sobre tipos (`SemanticGroupKind`, `SemanticTag`) | H-07 |
| Detección de ciclos iterativa (Kahn), sin recursión | H-14 |

Una señal declarada sin productor **ni consumidor** sigue siendo legal (señal
muerta: la mide el evaluador, no la rechaza el modelo, según `docs/21` regla 11).

El validador de documento (`format/aoncir/validate.rs`) queda solo para reglas
que necesitan el texto original (mensajes C1/C2 con nombres exactos). Las listas
de cadenas desaparecen.

### 3.3 `CircuitBuilder::from_circuit(&Circuit)` + edición
Para que el optimizador y el validador de acciones no reconstruyan circuitos a
mano:

- `CircuitBuilder::from_circuit(&c)` — copia todo, **incluidos grupos y etiquetas**.
- `redirect(from_signal, to_reference)`, `remove_gate(id)`, `remove_signal(id)`.
- `finish()` re-valida todo. Si una edición deja un grupo incoherente, falla
  en vez de producir un circuito corrupto.

Esto sustituye a `aonix-opt/src/rewrite.rs::Working`.

### 3.4 `CircuitDocument` y `Meta`
```
CircuitDocument
 ├── meta: Meta          name, version, parameters, level, task_id, predecessor,
 │                       author, created_at, status   (lo que hoy se descarta)
 └── circuit: Circuit    la verdad técnica
```
- `parse(&str) -> CircuitDocument`; se mantiene `parse_circuit(&str) -> Circuit`
  como atajo para no romper la API.
- `write(&CircuitDocument)` escribe el meta real; secciones opacas
  (`[verification]`, `[layout]`…) se conservan si existían (decisión D-7).
- El hash **sigue calculándose solo sobre `circuit`**: el meta no altera la
  identidad técnica (incluido `predecessor`, decisión D-10).
- `Meta` se valida al parsear (H-23): `name` `snake_case` y no reservado,
  `version` SemVer, `status` dentro del conjunto de `docs/21`, `parameters`
  con valores enteros positivos o cadenas, `hash_canonical` igual al calculado
  si viene declarado.

### 3.5 `Netlist` — la forma compilada
Se construye una vez desde un `&Circuit` y es de solo lectura:

```
Netlist
 ├── input_count, output_count
 ├── gates: Vec<(GateKind, a: u32, b: u32)>   en orden topológico
 │          índices: 0..inputs = puertos de entrada; después, salida de cada compuerta
 ├── outputs: Vec<u32>                        índice que alimenta cada puerto de salida
 ├── levels: Vec<u32>                         profundidad de cada nodo
 ├── fanout: Vec<u32>
 ├── live: bitset                             alcanzable desde alguna salida
 └── names: tabla índice ↔ identificador      solo para reportes
```

Todo algoritmo de grafo del workspace lee de aquí. Orden topológico
determinista (Kahn con desempate por identificador, como hoy) para que los
resultados sigan siendo reproducibles.

### 3.6 Hash
- `hash_canonical` (actual, estructural, depende de nombres) — se mantiene.
- Si se aprueba D-2: `hash_functional_form` — hash de la `Netlist` con nombres
  internos sustituidos por su posición topológica canónica. La memoria
  deduplica con este; el estructural queda para identificar el archivo exacto.

## 4. Simulación bit-paralela (`aonix-sim`)

Núcleo único:

```
eval_block(netlist, input_words: &[u64]) -> Vec<u64>
```

Cada `u64` lleva 64 vectores distintos de una misma entrada; AND/OR/NOT son
`&`, `|`, `!` sobre palabras. Un recorrido lineal por `netlist.gates` evalúa 64
vectores a la vez, sin mapas ni cadenas.

Encima, sin lógica nueva:

| Función | Implementación |
|---------|---------------|
| `simulate(c, v)` | un bloque con un solo vector |
| `simulate_batch` | bloques de 64 |
| `simulate_exhaustive` | genera los bloques del contador directamente (los 6 bits bajos son patrones fijos) |
| equivalencia de dos circuitos | mismos bloques en ambas `Netlist`, comparar palabras |

Límite exhaustivo: **una sola constante** para todo el workspace.

## 5. Verificación con autoridad tipada (`aonix-verify`)

### 5.1 Especificación como datos (modelo de `docs/12`)
```
Specification                                       (docs/12 §Specification)
 ├── TruthTable { rows, coverage: complete | partial }
 ├── ReferenceCircuit { circuit_hash }               ← circuito de referencia en AND/OR/NOT
 ├── ReferenceFunction { impl: software_function_id } ← función Rust registrada en un catálogo por id
 ├── PropertyList { properties }                     ← fase posterior
 └── TemporalSpec { … }                              ← niveles ≥ 11
```
Orden de implementación: D-3.
- Una tabla con menos de 2ⁿ filas y `coverage: complete` es **error de spec**;
  con `coverage: partial`, se verifica solo lo declarado y el informe lo dice.
- El puntero `fn` actual se sustituye por el id de catálogo; las funciones
  siguen escritas en Rust, pero la spec guarda solo su id.
- `ReferenceCircuit` convierte la verificación en una equivalencia de
  `Netlist` → reutiliza el punto 4 y escala igual. Respeta R2 (la referencia
  también es AND/OR/NOT) y `docs/16` decide si el agente la ve.

### 5.2 `Verified`
```
pub struct Verified { document, spec_fingerprint, report }   // campos privados
```
- Solo `aonix_verify::verify(…)` puede construirlo, y solo si la decisión es PASA
  y la cobertura fue completa (exhaustiva o la exigida por la matriz de `docs/07`).
- `aonix-memory` y el futuro coordinador **solo aceptan `Verified`**.

### 5.3 Suites
`run_suite` se mantiene con la misma configuración, pero genera bloques `u64`
en vez de `Vec<Vec<bool>>` y la regresión se persiste (formato a definir en la
Fase 7 junto a la tarea; por ahora un archivo de vectores junto a la clave de
memoria).

## 6. Memoria (`aonix-memory`)

`promote(key, verified: Verified, ranking: &[Criterion]) -> PromotionOutcome`

Orden de comprobación:
1. Tomar bloqueo de la clave (archivo `.lock` creado con `create_new`).
2. Si hay activo: la **interfaz** (puertos, orden, etiquetas) debe coincidir;
   si no, `RejectedInterfaceMismatch`.
3. El candidato no tiene señales muertas (`docs/13` regla 26; si las tiene,
   va a `experimental/`).
4. Dedupe por hash (funcional si D-2).
5. Comparar con el ranking **de la tarea** (no el por defecto).
6. Archivar el incumbente (append-only), escribir temporal único, `fsync`,
   `rename`.
7. Guardar el documento con meta real: `predecessor` = hash del anterior,
   `status = official_active`; el archivado pasa a `historical`.

## 7. Optimizador (`aonix-opt`)

- Edición vía `CircuitBuilder::from_circuit` (conserva grupos).
- Cada transformación expone `opportunities(&Netlist) -> Vec<Opportunity>`;
  el bucle prueba la siguiente si una se rechaza.
- Equivalencia contra el original con la simulación bit-paralela; por encima
  del límite exhaustivo, la garantía es la de D-1 y el reporte lo **declara**
  (`guarantee: Exhaustive | Sampled { vectors } | Formal`), en vez de afirmar
  "doble garantía" sin matiz.

## 8. Lo que NO cambia

- Reglas R1/R2 y el catálogo cerrado de compuertas.
- Sintaxis `.aoncir` 1.0.0 (los archivos existentes siguen siendo válidos,
  salvo los que tengan productores múltiples o señales sin productor, que hoy
  ya son incorrectos).
- Convención LSB-first, orden de puertos como contrato.
- Rutas públicas de la facade (`aonix::circuit_model`, `aonix::simulation`, …).
- Decisión PASA/FALLA binaria y reportes con casos concretos.
