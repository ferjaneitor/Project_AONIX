# Optimizador — funcionamiento interno

Código: `crates/aonix-opt/src/`

| Archivo | Contenido |
|---------|-----------|
| `transform.rs` | `TransformId`, trait `Transform`, las 4 transformaciones, `mvp_transforms` |
| `optimize.rs` | Bucle a punto fijo, `OptReport`, `OptStep`, `StepOutcome` |
| `error.rs` | `OptError::{Internal, Verification}` |

Las ediciones se hacen con `CircuitBuilder::from_circuit` (que vuelve a validar
todo en `finish`) y la comparación de comportamiento con
`aonix_verify::compare_behaviour`: el crate no tiene lógica propia de grafo ni
de equivalencia.

## 1. Transformaciones

```rust
pub trait Transform {
    fn id(&self) -> TransformId;
    fn apply(&self, circuit: &Circuit, skip: usize) -> Result<Option<Circuit>, OptError>;
}
```

`apply` reescribe el circuito en la oportunidad número `skip` (desde 0), o
devuelve `None` si no hay más.

| `TransformId` | Id docs/23 | Busca | Hace |
|---------------|-----------|-------|------|
| `DoubleNegationElimination` | A.3 | `NOT` cuya entrada la produce otro `NOT` | Lo que leía la salida externa lee la entrada del `NOT` interno; borra el `NOT` externo |
| `Idempotence` | B.1 | `AND(x,x)` u `OR(x,x)` | Lo que leía la salida lee `x`; borra la compuerta |
| `CommonSubexpressionElimination` | E.1 | Dos compuertas con el mismo tipo y operandos (ordenados: es conmutativa) | Lo que leía el duplicado lee la primera; borra el duplicado |
| `DeadSignalElimination` | A.1 | Lo que no alcanza ninguna salida ni ningún grupo (`Netlist::cone`) | Lo borra todo de una vez |

`mvp_transforms()` las devuelve en el orden: A.3, B.1, E.1, A.1.

### Qué no se puede perder (`may_replace`)

Las tres primeras solo sustituyen una señal si:
- **no pertenece a ningún grupo** (su compuerta debe seguir existiendo), y
- **no tiene etiqueta**, o el sustituto lleva **la misma** (docs/24 §U.3).

Límite: CSE solo borra el duplicado posterior, así que si ese es el que debe
quedarse no se fusiona.

## 2. Bucle (`optimize_with`)

```
actual = original
repetir (máx. 1000 rondas):
    cambiado = no
    para cada transformación en orden:
        para omitir = 0, 1, 2, …:
            candidato = t.apply(actual, omitir)     si None → siguiente transformación
            comparar candidato con el ORIGINAL
            distinto (o puertos distintos) → RejectedRegression { contraejemplo }
            mejora estricta (ranking)      → Accepted; actual = candidato; siguiente transformación
            si no                          → RejectedNoImprovement
    si no cambiado → parar
```

- Una oportunidad rechazada no tapa las siguientes.
- La comparación es siempre contra el original, así que los errores no se
  acumulan.
- `optimize(c)` = `optimize_with(c, &mvp_transforms(), DEFAULT_RANKING)`.

## 3. Garantía (D-1)

`compare_behaviour` prueba **todas** las entradas hasta 20 (`Guarantee::Exhaustive`).
Por encima usa los casos límite más una muestra con semilla fija de 10 000
vectores (21–24 entradas), 20 000 (25–32) o 50 000 (más), los mínimos de
docs/07, y el informe lo declara: `Guarantee::Sampled { vectors }`.

## 4. Informe

```rust
pub struct OptReport {
    pub circuit: Circuit,            // resultado
    pub improved: bool,              // estrictamente mejor que el original
    pub iterations: usize,
    pub metrics_initial: Metrics,
    pub metrics_final: Metrics,
    pub log: Vec<OptStep>,           // append-only, incluye rechazos
    pub guarantee: Guarantee,        // cómo se comparó el resultado
}
```

## 5. Tests

- Unitarios: 4 (incluye una transformación deliberadamente errónea que se
  descarta).
- `optimizer_fidelity.rs` (4): la segunda oportunidad se prueba; una etiqueta no
  se pierde; un sumador redundante de 4 bits vuelve al canónico; por encima de
  20 entradas el informe dice que muestreó.
- `phase6_optimizer.rs` (3) y `hermetic_core.rs` (grupos).
