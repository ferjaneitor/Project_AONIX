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

pub struct Gate {                            // campos privados
    identifier: GateIdentifier,
    kind: GateKind,
    inputs: Vec<SignalReference>,
    output: SignalIdentifier,
}
```

`Gate::new` impone la aridad: NOT = 1, AND = 2, OR = 2 → si no,
`InvalidGateArity`. Es la **única** forma de crear una compuerta (un doctest
`compile_fail` lo garantiza). Lectura: `identifier()`, `kind()`, `inputs()`,
`output()`. Para recablear existe `inputs_mut()`, que devuelve un *slice* y por
tanto no puede cambiar la aridad.

## 6. Grupos semánticos

```rust
pub enum SemanticGroupKind { Bus, AddressBus, DataBus, SelectBus, ControlBus, Operand, Flags }
pub struct SemanticGroup { identifier, kind, members: Vec<SemanticGroupMember>, width: u32 }
```

`is_ordered()` es verdadero para `Bus`, `AddressBus`, `DataBus`, `SelectBus` y
`Operand` (exigen `bit_position`). `accepts(tag)` dice qué etiquetas admite cada
tipo (tabla de docs/24 §C.3).

`validate_groups` (en `semantic_group.rs`) la llama `CircuitBuilder::finish`, así
que vale para cualquier circuito, venga de un archivo, de acciones o del
optimizador:

| Regla | Qué comprueba | Error |
|-------|---------------|-------|
| A1 | `id` de grupo único | `DuplicateIdentifier { scope: "semantic_groups" }` |
| A3 | Cada miembro existe como puerto o señal | `GroupMemberNotFound` |
| A4 | `width` = número de miembros | `GroupWidthMismatch` |
| A5 | En grupos ordenados todo miembro tiene `bit_position` (las señales internas no pueden tenerlo) | `MissingBitPosition` |
| A6 | `bit_position` único dentro del grupo | `DuplicateBitPosition` |
| A7 | Posiciones exactamente `0..width` (LSB-first) | `NonContiguousBitPosition` |
| B1 | Todo `group` citado por un puerto o señal está declarado | `UndeclaredGroupReference` |
| B2 | La etiqueta del miembro es compatible con el tipo; sin etiqueta, siempre | `GroupTagInconsistency` |

La regla A2 (tipos de grupo cerrados) la impone el propio enum
(`UnknownGroupKind` al convertir el nombre).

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
| `add_semantic_group` | nada (lo comprueba `finish`) | — |

Comprobaciones de `finish()`, en este orden:

0. Grupos semánticos coherentes (§6).
1. Al menos un puerto de salida → `RequiredListEmpty { what: "ports.outputs" }`.
2. Ninguna entrada de compuerta lee un puerto de salida (regla C1) →
   `GateInputReferencesOutputPort`.
3. Toda entrada de compuerta es un puerto de entrada o una señal declarada →
   `UndefinedIdentifier`.
4. Todo puerto de salida tiene asignación y su fuente existe →
   `UnassignedOutputPort` / `UndefinedIdentifier`.
5. No hay asignaciones a puertos no declarados → `UndefinedIdentifier`.
6. La salida de toda compuerta es una señal declarada → `UndefinedIdentifier`.
7. Cada señal tiene **a lo sumo un** productor → `MultipleDrivers`.
8. Toda señal **leída** (por una compuerta o por una salida) tiene productor →
   `UndrivenSignal`. Una señal declarada que nadie produce ni lee es legal
   (señal muerta).
9. El grafo es acíclico: búsqueda en profundidad con **pila explícita**
   (`ensure_acyclic`), que no desborda en cadenas largas → `CycleDetected`.

Consecuencia: todo `Circuit` que existe se puede simular.

### Editar un circuito

`CircuitBuilder::from_circuit(&c)` copia todo (grupos y etiquetas incluidos) y
permite `redirect(señal, por)`, `remove_gate(id)` y `remove_signal(id)`;
`finish` vuelve a validar el resultado.

## 9. Errores (`AonixError`)

Enum único con `thiserror`, `Clone`, `PartialEq`. Grupos de variantes:

| Origen | Variantes |
|--------|-----------|
| Identificadores | `InvalidIdentifierSyntax`, `DuplicateIdentifier`, `UndefinedIdentifier` |
| Compuertas | `InvalidGateArity`, `UnknownGateKind` |
| Etiquetas | `UnknownSemanticTag` |
| Grafo | `MultipleDrivers`, `UndrivenSignal`, `CycleDetected`, `UnassignedOutputPort`, `DuplicateOutputAssignment`, `RequiredListEmpty`, `PortRoleMismatch`, `GateInputReferencesOutputPort`, `GateOutputCollidesWithPort` |
| Formato | `TomlSyntax`, `UnsupportedFormatVersion` |
| Grupos | `InvalidBitPosition`, `UnknownGroupKind`, `GroupMemberNotFound`, `GroupWidthMismatch`, `MissingBitPosition`, `DuplicateBitPosition`, `NonContiguousBitPosition`, `UndeclaredGroupReference`, `GroupTagInconsistency` |
| Simulación | `InputVectorLengthMismatch`, `ExhaustiveInputTooLarge` |

Las variantes se alinean con el nivel de rechazo L3 de
[docs/14](../../arquitectura/14-rechazo.md).

## 10. Tests

- Unitarios en cada archivo del módulo (83 en todo `aonix-core`, incluido el
  formato) y 1 doctest `compile_fail` sobre `Gate`.
- `crates/aonix/tests/hermetic_core.rs` (8): grupos, optimizador, cadena de
  50 000 compuertas, todos los fixtures válidos se simulan.
- Integración: `crates/aonix/tests/semantic_groups_model.rs` (9),
  `parse_valid.rs` (13), `parse_invalid.rs` (13), `roundtrip.rs` (15).

## 11. `Netlist` — el circuito compilado (`netlist.rs`)

Forma de solo lectura con índices densos sobre la que trabajan el simulador, el
evaluador, el verificador y la equivalencia del optimizador. Se crea con
`Netlist::new(&circuit)`; no puede fallar, porque un `Circuit` ya es acíclico y
toda señal leída tiene un productor.

Nodo `i < input_count` = puerto de entrada `i`; nodo `input_count + g` = salida
de la compuerta `g`.

| Método | Contenido |
|--------|-----------|
| `gates()` | `NetlistGate { kind, a, b }` en orden topológico (`b = a` en NOT) |
| `gate_ids()` | Identificador de cada compuerta, en el mismo orden |
| `outputs()` | Nodo que alimenta cada puerto de salida |
| `levels()` | Profundidad: entradas 0; compuerta = 1 + máximo de sus operandos |
| `fan_out()` | Cuántas entradas de compuerta y puertos de salida leen cada nodo |
| `live()` | Si el nodo llega a algún puerto de salida |
| `cone(raíces)` | De qué nodos dependen las raíces, ellas incluidas |
| `input_count()`, `node_count()` | Tamaños |

El orden es el de Kahn con la cola de listas ordenada por identificador, así que
depende solo del circuito. No hay recursión: la compilación hace una pasada
hacia delante (niveles) y una hacia atrás (vivos).

Tests: 4 en `netlist.rs`.
