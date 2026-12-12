# Optimizador — funcionamiento interno

Código: `crates/aonix-opt/src/`

| Archivo | Contenido |
|---------|-----------|
| `transform.rs` | `TransformId`, trait `Transform`, las 4 transformaciones, `mvp_transforms` |
| `rewrite.rs` | `Working`: copia editable de un circuito |
| `equivalence.rs` | Comprobación de equivalencia de comportamiento |
| `optimize.rs` | Bucle a punto fijo, `OptReport`, `OptStep`, `StepOutcome` |
| `error.rs` | `OptError::Internal(AonixError)` |

## 1. Transformaciones

```rust
pub trait Transform {
    fn id(&self) -> TransformId;
    fn apply_once(&self, circuit: &Circuit) -> Result<Option<Circuit>, OptError>;
}
```

`apply_once` busca la **primera** oportunidad y devuelve el circuito
transformado, o `None` si no hay ninguna.

| `TransformId` | Id docs/23 | Busca | Hace |
|---------------|-----------|-------|------|
| `DoubleNegationElimination` | A.3 | `NOT` cuya entrada la produce otro `NOT` | Redirige los consumidores de la salida externa a la entrada del `NOT` interno; borra el `NOT` externo |
| `Idempotence` | B.1 | `AND(x,x)` u `OR(x,x)` | Redirige los consumidores a `x`; borra la compuerta |
| `CommonSubexpressionElimination` | E.1 | Dos compuertas con el mismo tipo y las mismas entradas (ordenadas, así que es conmutativa) | Redirige los consumidores del duplicado a la primera; borra el duplicado |
| `DeadSignalElimination` | A.1 | Señales/compuertas no alcanzables desde ninguna salida | Las borra todas de una vez |

`mvp_transforms()` las devuelve en el orden: A.3, B.1, E.1, A.1.

La señal de salida de una compuerta borrada queda declarada sin productor hasta
que A.1 la elimina.

## 2. Edición (`rewrite.rs`)

`Working` guarda puertos, señales, compuertas, asignaciones y grupos en `Vec`.
Ofrece
`producers()`, `reachable_signal_ids()`, `redirect(from, to)` (reescribe
entradas de compuertas y asignaciones), `remove_gate(id)`,
`eliminate_dead()`. `into_circuit()` reconstruye con `CircuitBuilder`.

Los grupos semánticos se conservan. Una señal que pertenece a un grupo cuenta
como **viva** aunque no llegue a ninguna salida, y ninguna transformación borra
la compuerta que la produce (`is_grouped`). Límite: CSE solo borra el duplicado
posterior, así que si ese es el agrupado no se fusiona.

Pendiente (docs/24 §U.3): una señal con etiqueta pero **sin grupo** puede
desaparecer al fusionarse con otra que no lleva la etiqueta.

## 3. Equivalencia (`equivalence.rs`)

`behaviourally_equivalent(a, b) -> (bool, Option<contraejemplo>)`:
- Interfaz distinta (número de entradas o salidas) → no equivalentes.
- Compila una `Netlist` de cada circuito y compara sus salidas bloque a bloque
  (64 vectores por pasada); el contraejemplo es el primer vector que difiere.
- Hasta `MAX_EXHAUSTIVE_INPUT_BITS` (20) entradas: todas las combinaciones.
- Más de 20: 4 096 vectores de `SplitMix64` con semilla fija
  `0x1234_5678_9ABC_DEF0`. Están por debajo de los mínimos de docs/07 y el
  informe no dice que fueron muestreados (H-10, Etapa 5).

## 4. Bucle (`optimize_with`)

```
actual = original
repetir (máx. 1000 iteraciones):
    cambiado = no
    para cada transformación en orden:
        candidato = t.apply_once(actual)     si None → siguiente
        equivalente = behaviourally_equivalent(ORIGINAL, candidato)
        si no equivalente          → RejectedRegression { contraejemplo }
        si mejora estricta (ranking) → Accepted; actual = candidato; cambiado = sí
        si no                       → RejectedNoImprovement
        registrar OptStep (hashes y métricas antes/después, resultado)
    si no cambiado → parar
```

- La equivalencia se comprueba siempre contra el **original**, no contra el
  paso anterior.
- Si la primera oportunidad de una transformación se rechaza, en la siguiente
  iteración se vuelve a encontrar la misma; las demás de ese tipo no se prueban
  (H-17).
- `optimize(c)` = `optimize_with(c, &mvp_transforms(), DEFAULT_RANKING)`.

## 5. Informe

```rust
pub struct OptReport {
    pub circuit: Circuit,            // resultado
    pub improved: bool,              // estrictamente mejor que el original
    pub iterations: usize,
    pub metrics_initial: Metrics,
    pub metrics_final: Metrics,
    pub log: Vec<OptStep>,           // append-only, incluye rechazos
}
pub enum StepOutcome { Accepted, RejectedNoImprovement, RejectedRegression { counterexample } }
```

## 6. Tests

- Unitarios: 4 (incluye una transformación deliberadamente errónea que se
  descarta).
- Integración: `crates/aonix/tests/phase6_optimizer.rs` (3): el full adder
  redundante de 1 bit se optimiza al canónico (14 → 13 compuertas, mismo hash);
  CSE fusiona una subexpresión duplicada; el resultado solo contiene
  AND/OR/NOT.
- `hermetic_core.rs`: conserva los grupos y las compuertas de señales agrupadas.
