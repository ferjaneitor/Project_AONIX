# Verificador — funcionamiento interno

Código: `crates/aonix-verify/src/`

| Archivo | Contenido |
|---------|-----------|
| `spec.rs` | `Specification`, `TruthTable`, `ReferenceFunction`, `SpecError` |
| `verify.rs` | `verify`, `verify_inputs` y funciones auxiliares |
| `report.rs` | `Decision`, `FailingCase`, `VerificationReport`, `VerifyError` |

Los vectores se manejan como `Vec<bool>` (no `Bit`), en orden de puertos
declarado.

## 1. Especificaciones

### `TruthTable`
- `input_arity`, `output_arity` y `rows: BTreeMap<Vec<bool>, Vec<bool>>`.
- Construcción: `new(in, out)` + `with_row(input, output)`, o
  `from_rows(in, out, iter)`.
- Al insertar una fila: anchura de entrada → `RowInputArity`; de salida →
  `RowOutputArity`; entrada repetida → `DuplicateRow`.
- `is_complete()` (¿hay `2^n` filas?) existe pero **nadie lo usa**.

### `ReferenceFunction`
- `input_arity`, `output_arity` y un puntero `fn(&[bool]) -> Vec<bool>`.
- No es serializable ni comparable; sirve para tests y para el código Rust.

### Accesores comunes de `Specification`
`input_arity()`, `output_arity()`, `expected_output(input) -> Option<Vec<bool>>`
(`None` si la tabla no tiene esa fila).

## 2. `verify(circuit, spec)`

1. Comprueba aridad del circuito contra la spec → `InputArityMismatch` /
   `OutputArityMismatch`.
2. Según la spec:
   - **Tabla:** simula **solo las filas presentes**. Una tabla con 1 fila de 8
     posibles se verifica con 1 caso (H-08).
   - **Función:** si hay más de 20 entradas → `NotExhaustivelyVerifiable`;
     si no, recorre las `2^n` combinaciones (LSB-first) y compara con la
     función.
3. Las tablas (y `verify_inputs`) pasan todos sus casos a `simulate_batch` de
   una vez; la función de referencia compila una `Netlist` y recorre
   `exhaustive_blocks` sin guardar la tabla completa. Un error de simulación →
   `VerifyError::Simulation`.

## 3. `verify_inputs(circuit, spec, inputs)`

Igual, pero solo sobre los vectores dados. Si la spec no tiene valor esperado
para un vector, ese vector **se salta en silencio** y no cuenta.

## 4. Informe

```rust
pub enum Decision { Pass, Fail }
pub struct FailingCase { input: Vec<bool>, expected: Vec<bool>, produced: Vec<bool> }
pub struct VerificationReport { decision, cases_evaluated: usize, failing_cases: Vec<FailingCase> }
```

`decision = Pass` si y solo si no hay casos fallidos. Se recogen **todos** los
casos fallidos, no solo el primero. `passed()` es un atajo.

`VerifyError`: `InputArityMismatch`, `OutputArityMismatch`,
`NotExhaustivelyVerifiable`, `Simulation(AonixError)`.

## 5. Tests

- Unitarios: 5.
- Integración: `phase2_pipeline.rs` (half adder construido y verificado; full
  adder contra función de referencia; circuito incorrecto da FALLA con caso
  concreto) y `phase5_testing.rs`.
