# Modelo de circuito — funcionamiento interno

Código: `crates/aonix-core/src/circuit_model/`

| Archivo | Contenido |
|---------|-----------|
| `error.rs` | `AonixError` (enum único de errores del núcleo), `AonixResult<T>` |
| `value.rs` | `Bit`, `InputVector`, `OutputVector` |
| `port.rs` | Identificadores de puerto y grupo, `SemanticTag`, `PortRole`, `Port`, validación `snake_case` |
| `signal.rs` | `SignalIdentifier`, `Signal` |
| `gate.rs` | `GateKind`, `GateIdentifier`, `SignalReference`, `Gate` |
| `semantic_group.rs` | Tipos de grupos semánticos |
| `circuit.rs` | `Circuit`, `CircuitBuilder` y la detección de ciclos |

## 1. Identificadores

`PortIdentifier`, `SignalIdentifier`, `GateIdentifier`, `GroupIdentifier`,
`SemanticGroupIdentifier` y `SemanticGroupMember` son *newtypes* sobre `String`
que solo se crean con `::new`, que valida `^[a-z][a-z0-9_]*$`
(`validate_snake_case_identifier`). Error: `InvalidIdentifierSyntax`.
Todos implementan `Ord`, por lo que sirven de clave en `BTreeMap`.

Los identificadores son **únicos en todo el circuito**: un puerto, una señal y
una compuerta no pueden compartir nombre.

## 2. Valores

- `Bit(pub bool)` con `Bit::ZERO`, `Bit::ONE`, `is_one()`, `is_zero()`.
- `InputVector` / `OutputVector`: `Vec<Bit>` con `len`, `get`, `as_slice`. El
  índice `i` corresponde al puerto `i` en orden declarado.

## 3. Puertos

```rust
pub struct Port {
    pub identifier: PortIdentifier,
    pub role: PortRole,              // Input | Output
    pub semantic_tag: Option<SemanticTag>,
    pub group: Option<GroupIdentifier>,
    pub bit_position: Option<u32>,
}
```

`SemanticTag` — catálogo cerrado de 26 etiquetas en 5 categorías (docs/24):

| Categoría | Etiquetas |
|-----------|-----------|
| 1. Datos | `data_bit`, `operand_bit`, `sum_bit`, `difference_bit`, `parity_bit`, `pattern_match` |
| 2. Acarreo / signo | `carry`, `borrow`, `sign_bit` |
| 3. Flags | `zero_flag`, `carry_flag`, `overflow_flag`, `negative_flag`, `parity_flag`, `equal_flag`, `greater_flag`, `less_flag` |
| 4. Selección | `select`, `select_output`, `comparison` |
| 5. Temporal / control | `clock`, `reset`, `enable`, `write_enable`, `read_enable`, `control_signal` |

`canonical_name()` / `from_canonical_name()` convierten a y desde el texto del
`.aoncir`. Etiqueta desconocida → `UnknownSemanticTag`.

## 4. Señales

`Signal { identifier, semantic_tag: Option<SemanticTag>, group: Option<GroupIdentifier> }`.
Una señal es un cable interno; su valor lo produce una compuerta.

## 5. Compuertas

```rust
pub enum GateKind { And, Or, Not }          // cerrado: R2

pub enum SignalReference {
    Port(PortIdentifier),                    // puerto de entrada
    InternalSignal(SignalIdentifier),        // señal interna
}                                            // no hay constantes (decisión T-04)

pub struct Gate {
    pub identifier: GateIdentifier,
    pub kind: GateKind,
    pub inputs: Vec<SignalReference>,
    pub output: SignalIdentifier,
}
```

`Gate::new` impone la aridad: NOT = 1, AND = 2, OR = 2 → si no,
`InvalidGateArity`. **Los campos son `pub`**, así que la aridad se puede saltar
creando el struct directamente (hallazgo H-04).

## 6. Grupos semánticos

```rust
pub enum SemanticGroupKind { Bus, AddressBus, DataBus, SelectBus, ControlBus, Operand, Flags }
pub struct SemanticGroup { identifier, kind, members: Vec<SemanticGroupMember>, width: u32 }
```

`is_ordered()` es verdadero para `Bus`, `AddressBus`, `DataBus`, `SelectBus` y
`Operand` (exigen `bit_position`). El modelo **no valida** los grupos: lo hace
el validador del documento `.aoncir` (ver
[formatos/aoncir/interno.md](../../formatos/aoncir/interno.md) §3).

## 7. `Circuit`

```rust
pub struct Circuit {
    inputs_in_order: Vec<Port>,
    outputs_in_order: Vec<Port>,
    signals: BTreeMap<SignalIdentifier, Signal>,
    gates: BTreeMap<GateIdentifier, Gate>,
    output_assignments: BTreeMap<PortIdentifier, SignalReference>,
    semantic_groups: Vec<SemanticGroup>,
}
```

Campos privados, sin métodos de mutación. Lectura:
`inputs_in_order()`, `outputs_in_order()`, `signals()`, `gates()` (en orden de
identificador, **no** topológico), `signal(id)`, `gate(id)`,
`output_assignment(port)`, `semantic_groups()`, y los contadores
`input_count`, `output_count`, `signal_count`, `gate_count`,
`semantic_group_count`.

`Circuit` implementa `Clone`, `PartialEq`, `Eq`: dos circuitos son iguales si
todos sus campos lo son (incluidos nombres).

## 8. `CircuitBuilder`

Comprobaciones **inmediatas** (al añadir):

| Método | Comprueba | Error |
|--------|-----------|-------|
| `add_input_port` | rol `Input`; nombre único | `PortRoleMismatch`, `DuplicateIdentifier` |
| `add_output_port` | rol `Output`; nombre único | ídem |
| `add_signal` | nombre único | `DuplicateIdentifier` |
| `add_gate` | nombre único (la aridad ya la comprobó `Gate::new`) | `DuplicateIdentifier` |
| `assign_output` | una sola asignación por puerto | `DuplicateOutputAssignment` |
| `add_semantic_group` | nada | — |

Comprobaciones de `finish()`, en este orden:

0. Al menos un puerto de salida → `RequiredListEmpty { what: "ports.outputs" }`.
1. Ninguna entrada de compuerta lee un puerto de salida (regla C1) →
   `GateInputReferencesOutputPort`.
2. Toda entrada de compuerta es un puerto de entrada o una señal declarada →
   `UndefinedIdentifier`.
3. Todo puerto de salida tiene asignación y su fuente existe →
   `UnassignedOutputPort` / `UndefinedIdentifier`.
4. No hay asignaciones a puertos no declarados → `UndefinedIdentifier`.
5. La salida de toda compuerta es una señal declarada → `UndefinedIdentifier`.
6. El grafo es acíclico: DFS **recursivo** de tres colores sobre
   "señal → compuerta productora" → `CycleDetected`.

**No comprueba** (hallazgos H-02, H-03, H-07):
- que cada señal tenga **un único** productor (si hay dos, el mapa se queda con
  el último);
- que cada señal referenciada tenga **algún** productor;
- la coherencia de los grupos semánticos.

## 9. Errores (`AonixError`)

Enum único con `thiserror`, `Clone`, `PartialEq`. Grupos de variantes:

| Origen | Variantes |
|--------|-----------|
| Identificadores | `InvalidIdentifierSyntax`, `DuplicateIdentifier`, `UndefinedIdentifier` |
| Compuertas | `InvalidGateArity`, `UnknownGateKind` |
| Etiquetas | `UnknownSemanticTag` |
| Grafo | `CycleDetected`, `UnassignedOutputPort`, `DuplicateOutputAssignment`, `RequiredListEmpty`, `PortRoleMismatch`, `GateInputReferencesOutputPort`, `GateOutputCollidesWithPort` |
| Formato | `TomlSyntax`, `UnsupportedFormatVersion` |
| Grupos | `InvalidBitPosition`, `UnknownGroupKind`, `GroupMemberNotFound`, `GroupWidthMismatch`, `MissingBitPosition`, `DuplicateBitPosition`, `NonContiguousBitPosition`, `UndeclaredGroupReference`, `GroupTagInconsistency` |
| Simulación | `InputVectorLengthMismatch`, `ExhaustiveInputTooLarge` |

Las variantes se alinean con el nivel de rechazo L3 de
[docs/14](../../arquitectura/14-rechazo.md).

## 10. Tests

- Unitarios en cada archivo del módulo (84 en todo `aonix-core`, incluido el
  formato).
- Integración: `crates/aonix/tests/semantic_groups_model.rs` (9),
  `parse_valid.rs` (13), `parse_invalid.rs` (13), `roundtrip.rs` (15).
