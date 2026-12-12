# Convenciones

Reglas que sigue el código actual. Un cambio que las rompa debe justificarse en
[decisiones](../proyecto/decisiones.md).

## Reglas absolutas en el código

1. **Nunca** añadir variantes a `GateKind`. Todo `match` que **evalúa,
   escribe o hashea** un `GateKind` es exhaustivo, sin `_ =>` (así una variante
   nueva rompería la compilación). Única excepción hoy: `Gate::new`, cuyo
   `match` con guardas de aridad usa `_ => {}` para "aridad correcta".
2. Nunca introducir constantes lógicas como `SignalReference`.
3. Ningún módulo declara "correcto" un circuito salvo `aonix-verify`.
4. Ningún módulo de capa inferior depende de uno de capa superior.
5. **Solo Rust** (T-69): ningún otro lenguaje en el repositorio, tampoco dentro
   de cadenas. Los *shaders* se construyen como estructuras de `naga`.

## Determinismo

- Usar `BTreeMap` / `BTreeSet` para todo lo que se itere o se serialice.
  `HashMap` / `HashSet` solo para búsquedas cuyo orden nunca se observa.
- Desempatar siempre por identificador.
- Aleatoriedad solo con `SplitMix64` y semilla explícita.
- Nada depende de la hora, del hilo ni de la máquina.

## Tipos y validación

- Identificadores como *newtypes* con constructor validador (`::new` →
  `AonixResult`); nunca construir uno sin validar.
- Invariantes en el constructor o en `finish()`: si un valor existe, es válido.
- Estructuras inmutables tras construirse (`Circuit` no tiene setters).

## Errores

- Un enum de error por crate, con `thiserror` y mensajes en inglés.
- Variantes con datos estructurados (`{ gate: String, port: String }`), no
  mensajes formateados, para que los tests comprueben la variante exacta.
- `expect("motivo")` solo para invariantes ya garantizadas; nunca `unwrap()`
  sin explicación.

## Nombres

- Código: identificadores en inglés, descriptivos y completos
  (`output_assignments`, no `outs`).
- Identificadores dentro de `.aoncir`: `snake_case` sin abreviaturas
  ([docs/21](../formatos/aoncir/21-sintaxis.md)).
- Crates `aonix-<capa>`, librerías `aonix_<capa>`.

## Documentación

- Comentarios de código y rustdoc en **inglés**; documentos de `docs/` en
  **español**.
- Cada módulo empieza con `//!` explicando su responsabilidad y la norma que
  implementa (`docs/NN §regla`).
- `cargo doc` debe pasar con `-D warnings`.
- Al cambiar el comportamiento de un crate, actualizar su `interno.md` en el
  mismo commit, y añadir una entrada en [progreso](../proyecto/progreso.md).

## Tests

- Unitarios en el propio archivo (`#[cfg(test)] mod tests`).
- Integración y fixtures en `crates/aonix/tests/`.
- Cada regla de rechazo tiene un fixture inválido y un test que comprueba la
  variante exacta del error.
- `cargo test`, `cargo clippy --workspace --all-targets -- -D warnings` y
  `cargo doc` sin warnings antes de cada commit.
- Todo el código está formateado con `rustfmt` (`cargo fmt --all`) y el CI lo
  comprueba con `cargo fmt --all -- --check`.

## Commits

Formato observado en el historial: `feat(<área>): <descripción>` o
`feat: <descripción>` en inglés, en minúsculas; un commit por fase o
sub-fase.
