# `.aoncir` — funcionamiento interno

Código: `crates/aonix-core/src/format/aoncir/`
API pública: `parse`, `parse_document`, `write`, `write_document`,
`hash_canonical`, `CircuitDocument`, `MetaSection`, `SUPPORTED_FORMAT_VERSION`,
y los tipos del esquema (`AoncirDocument`, `FormatSection`, `MetaSection`, …).

| Archivo | Responsabilidad |
|---------|-----------------|
| `schema.rs` | Estructuras `serde` que reflejan el TOML |
| `document.rs` | `CircuitDocument` y las reglas de `[meta]` |
| `parse.rs` | Texto → `Circuit` |
| `validate.rs` | Reglas que operan sobre el documento completo |
| `write.rs` | `Circuit` → texto |
| `hash.rs` | `Circuit` → `"blake3:<hex>"` |

## 1. Esquema (`schema.rs`)

Todas las estructuras llevan `#[serde(deny_unknown_fields)]`: un campo
desconocido en cualquier sección es error (fixture `invalid/unknown_field`).

| Sección TOML | Struct | Campos (obligatorios en **negrita**) |
|--------------|--------|--------------------------------------|
| `[format]` | `FormatSection` | **`format_version`**, `encoding` (defecto `"utf-8"`) |
| `[meta]` | `MetaSection` | **`name`**, **`version`**, **`level`**, `parameters` (tabla), `task_id`, `hash_canonical`, `predecessor`, `author`, `created_at`, `status` |
| `[[ports.inputs]]` / `[[ports.outputs]]` | `PortEntry` | **`name`**, `semantic_tag` (`""` = ninguna), `group` (`""` = ninguno), `bit_position` |
| `[[semantic_groups]]` | `SemanticGroupEntry` | **`id`**, **`kind`**, **`members`**, **`width`** |
| `[[signals]]` | `SignalEntry` | **`id`**, `semantic_tag`, `group` |
| `[[gates]]` | `GateEntry` | **`id`**, **`kind`**, **`inputs`**, **`output`** |
| `[[outputs]]` | `OutputAssignmentEntry` | **`port`**, **`source`** |
| `[layout]` | `Option<toml::Table>` | No se interpreta; se conserva al reescribir (D-7) |
| `[verification]`, `[metrics]`, `[history]` | `Option<toml::Value>` | Se aceptan, nunca se leen y **no se reescriben** (D-7) |

### Reglas de `[meta]` (`MetaSection::validate`)

| Campo | Regla | Error |
|-------|-------|-------|
| `name` | `snake_case` y no reservado (`and_gate`, `or_gate`, `not_gate`, `xor_gate`, `xnor_gate`, `nand_gate`, `nor_gate`) | `InvalidMeta { field: "name" }` |
| `version` | `MAJOR.MINOR.PATCH` sin ceros a la izquierda, con `-pre` y `+build` opcionales | `InvalidMeta { field: "version" }` |
| `status` | Ausente, o uno de `official_active`, `historical`, `experimental`, `withdrawn`, `imported`, `degraded` | `InvalidMeta { field: "status" }` |
| `parameters` | Cada valor es un entero positivo o una cadena | `InvalidMeta { field: "parameters" }` |
| `hash_canonical` | Vacío, ausente, o exactamente el hash del circuito | `HashMismatch { declared, computed }` |

No se comprueban: `level` (la norma dice "0..13 alcance inicial"),
`created_at`, `task_id`, `author`, que `predecessor` exista, ni la prohibición
de nombres con prefijo de compuerta derivada (la norma la deja abierta).

## 2. Parser (`parse.rs`)

`parse_document(input) -> AonixResult<CircuitDocument>` en este orden
(`parse` es lo mismo y devuelve solo el circuito):

1. `toml::from_str` → `AoncirDocument`. Error → `AonixError::TomlSyntax`.
2. `format_version` debe ser exactamente `"1.0.0"` →
   `UnsupportedFormatVersion`.
3. Reglas de `[meta]` (§1).
4. `validate_document` (sección 3).
5. Construcción con `CircuitBuilder`, en este orden: puertos de entrada,
   puertos de salida, señales, compuertas, asignaciones de salida, grupos.
   - Cada nombre se valida como identificador `snake_case`
     (`^[a-z][a-z0-9_]*$`).
   - `kind` de compuerta: solo `"AND"`, `"OR"`, `"NOT"` (mayúsculas). Cualquier
     otro, incluidos `XOR`, `NAND`, `NOR`, `XNOR`, → `UnknownGateKind`.
   - Aridad comprobada en `Gate::new` → `InvalidGateArity`.
   - Resolución de referencias: un nombre se resuelve primero como **puerto de
     entrada**, después como **señal declarada**; si no es ninguno →
     `UndefinedIdentifier`.
   - `semantic_tag` desconocida → `UnknownSemanticTag`.
6. `builder.finish()` (ver [modelo-circuito/interno.md](../../subsistemas/modelo-circuito/interno.md)).
7. Si se declaró `hash_canonical`, se compara con `hash_canonical(circuito)`.
   El valor declarado no se guarda: el writer lo vuelve a calcular.

`CircuitDocument { meta: MetaSection, layout: Option<toml::Table>, circuit: Circuit }`.

## 3. Validación de documento (`validate.rs`)

Se ejecuta **antes** de construir el `Circuit`, sobre los nombres del archivo.
Solo contiene lo que necesita esos nombres:

| Regla | Qué comprueba | Error |
|-------|---------------|-------|
| C1 | Ninguna entrada de compuerta lee un puerto de **salida** | `GateInputReferencesOutputPort` |
| C2 | La salida de una compuerta no es un nombre de puerto | `GateOutputCollidesWithPort` |

Todo lo demás (identificadores, referencias, productores, ciclos y grupos
semánticos) lo comprueba `CircuitBuilder::finish`: ver
[modelo-circuito/interno.md](../../subsistemas/modelo-circuito/interno.md) §6 y §8.

Aplazado a propósito: detección de señales muertas (la mide el evaluador).

## 4. Writer (`write.rs`)

`write_document(&CircuitDocument) -> String`; `write(&Circuit)` es lo mismo con
un `[meta]` neutro (`name = "unnamed_circuit"`, `version = "1.0.0"`,
`level = 0`) y sin layout. Determinista. Emite en este orden:

1. `[format]` con `format_version = "1.0.0"` y `encoding = "utf-8"`.
2. `[meta]` del documento, serializado con `serde` (las cadenas quedan
   escapadas), con `hash_canonical` **calculado** a partir del circuito.
3. Puertos de entrada y salida en orden declarado (siempre escribe
   `semantic_tag` y `group`, aunque estén vacíos; `bit_position` solo si existe).
4. Grupos semánticos en orden declarado.
5. Señales en orden de identificador.
6. Compuertas en orden de identificador.
7. Asignaciones `[[outputs]]` en orden de puertos de salida.
8. `[layout]`, si lo hay.

Nunca emite `[verification]`, `[metrics]` ni `[history]`. Garantía:
`parse_document(write_document(d)) == d` (`tests/document.rs`) y
`parse(write(c))` es estructuralmente igual a `c` (`tests/roundtrip.rs`). No
garantiza igualdad de bytes con el archivo original (se pierden los
comentarios).

## 5. Hash canónico (`hash.rs`)

`hash_canonical(circuit) -> String` = `"blake3:" + hex(blake3(preimagen))`.

Preimagen (`canonical_serialization`, visible en el crate para tests):

```
AONIX-CANON-v1
INPUTS:<n>
P|<nombre>|<etiqueta>|<grupo>|<bit_position>      ← en orden declarado
OUTPUTS:<n>
P|…                                               ← en orden declarado
GROUPS:<n>
G|<id>|<kind>|<width>|<miembro,miembro,…>         ← ordenados por id
SIGNALS:<n>
S|<id>|<etiqueta>|<grupo>                         ← ordenadas por id
GATES:<n>
X|<id>|<AND|OR|NOT>|<entrada,entrada>|<salida>    ← ordenadas por id
ASSIGN:<n>
A|<puerto>|<fuente>                               ← en orden de puertos de salida
```

Propiedades:
- Invariante al orden textual de `[[gates]]`, `[[signals]]`, `[[semantic_groups]]`,
  a comentarios y espacios.
- Sensible al orden de puertos (es el contrato de los vectores), a etiquetas y a
  **los nombres internos** (señales y compuertas).
- Excluye `[meta]` (incluido `predecessor`, decisión T-18) y las secciones
  opacas.

Tests: `crates/aonix/tests/hash.rs` (7) y tests unitarios del módulo.

### `hash_form(circuit)`: la forma, sin nombres (D-2)

Igual para dos circuitos que solo difieren en los **nombres de compuertas y
señales internas**. Cada nodo de la `Netlist` recibe una etiqueta calculada
de su tipo, etiqueta semántica, grupo, número de lectores y las etiquetas de
sus operandos (ordenadas); la forma reúne los puertos con sus nombres, de qué
nodo sale cada uno, el conjunto de compuertas, las señales sin productor y los
grupos. **No** es equivalencia funcional: dos estructuras distintas que
calculan lo mismo siguen siendo distintas. La memoria la usa para deduplicar;
`hash_canonical` sigue identificando el archivo exacto.
