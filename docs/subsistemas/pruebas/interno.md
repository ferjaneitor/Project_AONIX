# Pruebas escalables — funcionamiento interno

Código: `crates/aonix-verify/src/` (`generators.rs` y `suite.rs`)

| Archivo | Contenido |
|---------|-----------|
| `generators.rs` | `exhaustive`, `random`, `edge_cases`, `EXHAUSTIVE_LIMIT` (= el límite del simulador, 20) |
| `suite.rs` | `SuiteConfig`, `SuiteReport`, `run_suite`, `RegressionSuite` |

## 1. PRNG

`SplitMix64::new(seed)`, `next_u64()`, `next_bool()` (bit bajo de
`next_u64`). Determinista y sin dependencias. Vive en `aonix-sim` (lo usa
también el optimizador) y este crate lo re-exporta.

## 2. Generadores

Todos devuelven `Vec<Vec<bool>>` (materializan todos los vectores en memoria).

| Generador | Salida |
|-----------|--------|
| `exhaustive(n)` | las `2^n` combinaciones, LSB-first |
| `random(n, count, seed)` | `count` vectores con `SplitMix64(seed)` |
| `edge_cases(n)` | todo-0, todo-1, cada bit encendido solo (n), cada bit apagado solo (n), `1010…`, `0101…` → `2n + 4` vectores (con duplicados posibles para n pequeño); para `n = 0` devuelve `[[]]` |

## 3. `run_suite(circuit, spec, config)`

```rust
pub struct SuiteConfig {
    pub exhaustive_if_feasible: bool,   // defecto true
    pub random_samples: usize,          // defecto 1000
    pub seed: u64,                      // defecto 0
    pub edge_cases: bool,               // defecto true
    pub regression: Vec<Vec<bool>>,     // defecto vacío
}
```

1. Si `exhaustive_if_feasible` y `n ≤ 20` → añade la exhaustiva.
   **Si no**, y `random_samples > 0` → añade la aleatoria. (Nunca las dos.)
2. Si `edge_cases` → añade los casos límite.
3. Añade los vectores de regresión.
4. Deduplica todo con un `BTreeSet` (el orden final es el del conjunto, no el
   de inserción).
5. Llama a `aonix_verify::verify_inputs` una sola vez.

`SuiteReport { decision, total_cases, failing_cases, breakdown }`, donde
`breakdown` es `Vec<(&'static str, usize)>` con el número de vectores aportado
por cada fuente **antes** de deduplicar (`"exhaustive"`, `"random"`, `"edge"`,
`"regression"`).

## 4. `RegressionSuite`

Conjunto en memoria (`BTreeSet<Vec<bool>>`) de entradas que alguna vez
fallaron: `record`, `record_failures(&SuiteReport)`, `cases`, `contains`,
`len`. Para que un caso "reaparezca" hay que pasar `suite.cases()` como
`SuiteConfig::regression` en la siguiente ejecución. **No se guarda en disco.**

### En disco

`RegressionSuite::load(archivo)` / `save(archivo)`: un vector de `0`/`1` por
línea; sin archivo no hay casos. `save` escribe un temporal y renombra.
`run_recorded_suite(circuit, spec, config, archivo)` carga los casos, los
añade a la suite, apunta los fallos nuevos y guarda: un caso que falló una
vez vuelve en todas las ejecuciones siguientes. Sin bloqueo: dos ejecuciones
que compartan archivo no deben solaparse.

## 5. Tests

- Unitarios: 3 (`generators.rs`); los 2 del PRNG están en `aonix-sim`.
- Integración: `crates/aonix/tests/phase5_testing.rs` (5): suite PASA sobre AND
  y full adder; FALLA con spec incorrecta; un caso registrado reaparece;
  aleatoria reproducible con la misma semilla.
