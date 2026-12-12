# Verificador — funcionamiento interno

Código: `crates/aonix-verify/src/`

| Archivo | Contenido |
|---------|-----------|
| `spec.rs` | `Specification`, `TruthTable`, `ReferenceFunction`, `Coverage`, `SpecError` |
| `verify.rs` | `verify`, `verify_inputs`, `certify`, `Verified` |
| `report.rs` | `Decision`, `FailingCase`, `VerificationReport`, `VerifyError` |
| `generators.rs`, `suite.rs` | Suites de prueba (capa 8): ver [pruebas](../pruebas/interno.md) |

Los vectores se manejan como `Vec<bool>`, en orden de puertos declarado.

## 1. Especificaciones (modelo de docs/12)

| Forma | Contenido | Estado |
|-------|-----------|--------|
| `TruthTable` | Filas y `coverage: Complete \| Partial` | ✅ |
| `ReferenceCircuit(Box<Circuit>)` | El circuito debe comportarse igual que este | ✅ |
| `ReferenceFunction` | Puntero `fn(&[bool]) -> Vec<bool>`; docs/12 pide un id de catálogo | 🟡 |
| `PropertyList`, `TemporalSpec` | — | ⬜ |

`TruthTable::new` / `from_rows` crean una tabla que se declara **completa**;
`.partial()` declara que las filas que faltan son deliberadas. Errores al
insertar: `RowInputArity`, `RowOutputArity`, `DuplicateRow`.

## 2. `verify(circuit, spec)`

1. Aridad del circuito contra la spec → `InputArityMismatch` /
   `OutputArityMismatch`.
2. Según la spec:
   - **Tabla:** si se declara completa y le faltan filas →
     `IncompleteTruthTable`. Simula todas sus filas en un lote.
   - **Función o circuito de referencia:** más de 20 entradas →
     `NotExhaustivelyVerifiable`. Recorre `exhaustive_blocks` y compara bloque a
     bloque sin guardar la tabla.

## 3. `verify_inputs(circuit, spec, inputs)`

Solo sobre los vectores dados (la usan las suites). Una tabla incompleta que se
declara completa es el mismo error. En una tabla parcial, las entradas sin fila
no se cuentan. El circuito de referencia se simula en un solo lote.

## 4. Informe

```rust
pub struct VerificationReport {
    decision: Decision,            // Pass si no hay casos fallidos
    cases_evaluated: usize,
    failing_cases: Vec<FailingCase>,  // todos, no solo el primero
    coverage: Coverage,            // Complete solo si se evaluaron las 2^n entradas
}
```

`VerifyError`: `InputArityMismatch`, `OutputArityMismatch`,
`NotExhaustivelyVerifiable`, `IncompleteTruthTable`, `PartialCoverage`,
`Failed(VerificationReport)`, `Simulation(AonixError)`.

## 5. `certify` y `Verified`

`certify(documento, spec) -> Result<Verified, VerifyError>`:

1. `verify` del circuito del documento.
2. Algún caso falla → `Failed(informe)`.
3. Cobertura parcial → `PartialCoverage`.
4. Si no, `Verified { documento, informe }`.

Los campos de `Verified` son **privados** (un doctest `compile_fail` lo
garantiza): `certify` es la única forma de obtenerlo, y la memoria solo acepta
`Verified`.

Qué **no** prueba un `Verified`: que la especificación sea la correcta para una
clave de memoria. Por eso la memoria compara además con la versión oficial.

Nada con más de 20 entradas puede certificarse hoy (el muestreo de docs/07 no
cuenta como cobertura completa).

## 5 bis. `compare_behaviour`

`compare_behaviour(referencia, candidato) -> (Guarantee, Option<contraejemplo>)`:
todas las entradas hasta 20; por encima, casos límite y muestra de docs/07 con
semilla fija, declarada como `Sampled { vectors }`. La usa el optimizador.

## 6. Tests

- Unitarios: 8 (`spec.rs` 5, `generators.rs` 3).
- Doctest: `Verified` no se puede fabricar.
- Integración: `certification.rs` (7), `phase2_pipeline.rs`, `phase5_testing.rs`,
  `adders.rs`, `differential.rs` (orden de los casos fallidos).
