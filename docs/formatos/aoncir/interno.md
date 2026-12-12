# `.aoncir` — funcionamiento interno

Código: `crates/aonix-core/src/format/aoncir/`
API pública: `parse`, `write`, `hash_canonical`, `SUPPORTED_FORMAT_VERSION`,
y los tipos del esquema (`AoncirDocument`, `FormatSection`, `MetaSection`, …).

| Archivo | Responsabilidad |
|---------|-----------------|
| `schema.rs` | Estructuras `serde` que reflejan el TOML |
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
| `[verification]`, `[metrics]`, `[layout]`, `[history]` | `Option<toml::Value>` | Opacas: se aceptan y **nunca se leen** |

Notas:
- De `[meta]` solo se comprueba que existan `name`, `version` y `level` y que
  los tipos TOML sean correctos (cadena, entero). **Ningún valor se valida**
  (H-23): se aceptan `name = "XOR Gate!"`, `status = "cualquier_cosa"`,
  `version = "no-es-semver"`, `level = 999`, parámetros negativos.
- `[meta]` **no pasa al `Circuit`**: se descarta tras el parseo (H-06).
- `meta.hash_canonical` no se compara con el hash calculado (los fixtures usan
  `"blake3:placeholder"`).

## 2. Parser (`parse.rs`)

`parse(input: &str) -> AonixResult<Circuit>` en este orden:

1. `toml::from_str` → `AoncirDocument`. Error → `AonixError::TomlSyntax`.
2. `format_version` debe ser exactamente `"1.0.0"` →
   `UnsupportedFormatVersion`.
3. `validate_document` (sección 3).
4. Construcción con `CircuitBuilder`, en este orden: puertos de entrada,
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
5. `builder.finish()` (ver [modelo-circuito/interno.md](../../subsistemas/modelo-circuito/interno.md)).

## 3. Validación de documento (`validate.rs`)

Se ejecuta **antes** de construir el `Circuit`, sobre cadenas.

| Regla | Qué comprueba | Error |
|-------|---------------|-------|
| A1 | `id` de grupo único | `DuplicateIdentifier { scope: "semantic_groups" }` |
| A2 | `kind` ∈ {`bus`, `address_bus`, `data_bus`, `select_bus`, `operand`, `control_bus`, `flags`} | `UnknownGroupKind` |
| A3 | Cada miembro existe como puerto o señal | `GroupMemberNotFound` |
| A4 | `width` = número de miembros | `GroupWidthMismatch` |
| A5 | En grupos ordenados (los 5 primeros tipos) todo miembro tiene `bit_position` (las señales internas no pueden tenerlo) | `MissingBitPosition` |
| A6 | `bit_position` único dentro del grupo | `DuplicateBitPosition` |
| A7 | Posiciones exactamente `0..width` (LSB-first) | `NonContiguousBitPosition` |
| B1 | Todo `group` citado por un puerto/señal está declarado | `UndeclaredGroupReference` |
| B2 | Etiqueta del miembro compatible con el tipo de grupo (tabla de docs/24 §C.3); etiqueta vacía siempre compatible | `GroupTagInconsistency` |
| C1 | Ninguna entrada de compuerta lee un puerto de **salida** | `GateInputReferencesOutputPort` |
| C2 | La salida de una compuerta no es un nombre de puerto | `GateOutputCollidesWithPort` |

Tabla B2 (tipo de grupo → etiquetas admitidas):

| Grupo | Etiquetas |
|-------|-----------|
| `bus` | `data_bit`, `operand_bit`, `sum_bit`, `difference_bit` |
| `address_bus`, `data_bus` | `data_bit` |
| `select_bus` | `select` |
| `operand` | `operand_bit` |
| `control_bus` | `control_signal`, `clock`, `reset`, `enable`, `write_enable`, `read_enable` |
| `flags` | las 8 etiquetas `*_flag` |

Aplazado a propósito: detección de señales muertas (la mide el evaluador).

Limitación: estas reglas no se aplican a circuitos construidos sin pasar por el
parser (hallazgo H-07).

## 4. Writer (`write.rs`)

`write(circuit: &Circuit) -> String`. Determinista. Emite en este orden:

1. `[format]` con `format_version = "1.0.0"` y `encoding = "utf-8"`.
2. `[meta]` con **valores fijos**: `name = "unnamed_circuit"`,
   `version = "1.0.0"`, `level = 0` (hallazgo H-06).
3. Puertos de entrada y salida en orden declarado (siempre escribe
   `semantic_tag` y `group`, aunque estén vacíos; `bit_position` solo si existe).
4. Grupos semánticos en orden declarado.
5. Señales en orden de identificador.
6. Compuertas en orden de identificador.
7. Asignaciones `[[outputs]]` en orden de puertos de salida.

Nunca emite secciones opacas. Garantía: `parse(write(c))` produce un circuito
estructuralmente igual a `c` (tests en `crates/aonix/tests/roundtrip.rs`). No
garantiza igualdad de bytes con el archivo original.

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
- Excluye `[meta]` (incluido `predecessor`) y las secciones opacas. docs/21
  dice que `predecessor` debería entrar en el hash; docs/03, docs/19 y el
  código dicen que no (contradicción H-24, decisión D-10).

Tests: `crates/aonix/tests/hash.rs` (5) y tests unitarios del módulo.
