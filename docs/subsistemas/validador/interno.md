# Validador de acciones — funcionamiento interno

**Acciones como texto y lista legal (Fase 9):** `parse_action` y `Display` de
`Action`; `BuildState::legal_actions` devuelve cada acción concreta que el
validador aceptaría (ver [traducción para IA](../traduccion-ia/interno.md)).

Código: `crates/aonix-validate/src/`

| Archivo | Contenido |
|---------|-----------|
| `action.rs` | `Action`, `ActionKind`, `Action::create_gate` |
| `validate.rs` | `ValidationError` |
| `state.rs` | `BuildState`: validar, aplicar, acciones legales, finalizar |

## 1. Acciones

```rust
pub enum Action {
    DeclareSignal { id: String, semantic_tag: Option<SemanticTag>, group: Option<String> },
    CreateGate    { id: String, kind: GateKind, inputs: Vec<String>, output: String },
    AssignOutput  { port: String, source: String },
    DeleteSignal  { id: String },
    DeleteGate    { id: String },
    StopConstruction,
}
```

`ActionKind` es el mismo enum sin datos. `Action::create_gate(id, "XOR", …)`
convierte el nombre de compuerta y devuelve `ForbiddenGateKind` para todo lo que
no sea `AND`/`OR`/`NOT`: el rechazo de R2 ocurre ya en la capa de acción.

Los puertos **no** se crean con acciones: se fijan al crear el estado
(`BuildState::new(input_ports, output_ports)`), porque los define la tarea.

## 2. Estado

`BuildState` guarda todo con `String`: nombres de puertos de entrada y salida,
señales declaradas (en orden), compuertas (`BTreeMap<String, GateRecord>`),
asignaciones, el conjunto de identificadores usados y los grupos semánticos de
la interfaz. Los grupos vienen de la tarea, como los puertos:
`BuildState::new(inputs, outputs).with_semantic_groups(groups)`.

## 3. Reglas de `validate(&Action)`

| Acción | Reglas, en orden | Errores |
|--------|------------------|---------|
| `DeclareSignal` | identificador `snake_case`; no usado | `InvalidIdentifier`, `DuplicateIdentifier` |
| `CreateGate` | identificador válido y libre; aridad (NOT 1, AND/OR 2); la salida es una señal declarada; esa señal no tiene ya productor; ninguna entrada es puerto de salida; toda entrada es puerto de entrada o señal; sin auto-bucle; sin ciclo | `InvalidIdentifier`, `DuplicateIdentifier`, `InvalidArity`, `GateOutputNotDeclaredSignal`, `SignalAlreadyProduced`, `GateInputReferencesOutputPort`, `UndefinedReference`, `SelfLoop`, `CycleIntroduced` |
| `AssignOutput` | el puerto es de salida; sin asignación previa; la fuente es puerto de entrada o señal | `UnknownOutputPort`, `DuplicateOutputAssignment`, `UndefinedReference` |
| `DeleteSignal` | existe; no la produce ni la consume nadie | `UndefinedReference`, `SignalNotDead` |
| `DeleteGate` | existe; su salida no la consume nadie | `UnknownGate`, `GateOutputStillConsumed` |
| `StopConstruction` | siempre legal | — |

Detección de ciclo (`would_create_cycle`): si nadie lee aún la salida no puede
haber ciclo; si no, se recorre hacia atrás por los productores, con una pila, en
tiempo lineal.

`CircuitBuilder::finish` impone la misma regla de un solo productor a cualquier
circuito (`MultipleDrivers`).

## 4. `apply(&Action)`

Llama a `validate` y, si pasa, modifica el estado. `apply` nunca deja el estado
a medias: o valida y aplica, o devuelve el error sin cambios.

## 5. `legal_action_kinds()`

Devuelve qué **tipos** de acción tienen al menos una instancia legal:

| Tipo | Condición |
|------|-----------|
| `DeclareSignal`, `StopConstruction` | siempre |
| `CreateGate` | hay alguna fuente (puerto o señal) y alguna señal sin productor |
| `AssignOutput` | hay fuente y algún puerto de salida sin asignar |
| `DeleteSignal` | hay alguna señal sin productor ni consumidor |
| `DeleteGate` | hay alguna compuerta cuya salida nadie consume |

No enumera las acciones concretas.

## 6. Acciones concretas

| Función | Qué da |
|---------|--------|
| `legal_actions()` | Todas, una por elección de nombres equivalente (cuadrática) |
| `single_actions()` | Solo las que no combinan una salida con fuentes |
| `sources()` | Puertos de entrada y señales: lo que se puede leer |
| `open_signals()` | Señales sin productor, cada una con lo que no puede leer |
| `open_outputs()` | Puertos de salida sin asignar |
| `fresh_id("g")` | El nombre que toma lo nuevo |

## 6. `finalize()`

Construye un `Circuit` con `CircuitBuilder` a partir del estado (puertos,
señales con su etiqueta y grupo, compuertas vía `Gate::new`, asignaciones) y
llama a `finish()`. Los errores son `AonixError`: por ejemplo, una salida sin
asignar → `UnassignedOutputPort`, o una señal declarada que se usa sin que
ninguna compuerta la produzca → `UndrivenSignal` (las acciones permiten
referenciarla antes de producirla).

## 7. Tests

- Unitarios: 12.
- `hermetic_core.rs`: `finalize` rechaza una señal sin productor y acepta una
  interfaz con grupos.
- Integración: `crates/aonix/tests/phase2_pipeline.rs` (6): half adder construido
  acción por acción, finalizado y verificado; rechazo de XOR.
