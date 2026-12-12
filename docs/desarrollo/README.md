# Desarrollo

Cómo compilar, probar y modificar AONIX.

| Documento | Contenido |
|-----------|-----------|
| [Tests y fixtures](tests-y-fixtures.md) | Inventario de tests, fixtures `.aoncir` y cómo añadir uno |
| [Convenciones](convenciones.md) | Reglas de código, determinismo, errores, documentación y commits |

## Requisitos

- Rust estable con soporte de **edición 2024** (resolver 3). No hay
  `rust-toolchain.toml`: la versión no está fijada. Verificado con
  `rustc 1.89.0`.
- Sin otras herramientas. Dependencias externas: `blake3`, `toml`, `serde`,
  `thiserror`.

## Comandos

Compilar todo:

```powershell
cargo build --workspace
```

Ejecutar los 233 tests:

```powershell
cargo test --workspace
```

Lint (hoy da 15 avisos `collapsible_if` con `rustc 1.89`; ver H-28 en la [revisión](../revision/2026-12/02-hallazgos.md)):

```powershell
cargo clippy --workspace --all-targets
```

Documentación sin warnings:

```powershell
$env:RUSTDOCFLAGS = "-D warnings"; cargo doc --workspace --no-deps
```

Probar un solo crate:

```powershell
cargo test -p aonix-core
```

Probar un archivo de integración:

```powershell
cargo test -p aonix --test phase6_optimizer
```

CLI:

```powershell
cargo run -q -p aonix-cli -- truth-table crates/aonix/tests/data/one_bit_full_adder.aoncir
```

## Estructura del workspace

```
Cargo.toml                 workspace virtual: miembros, versión 0.1.0, edición 2024,
                           dependencias compartidas ([workspace.dependencies])
crates/
├── aonix-core/            modelo + formato .aoncir
├── aonix-sim/             simulador
├── aonix-validate/        validador de acciones
├── aonix-verify/          verificador
├── aonix-eval/            evaluador
├── aonix-memory/          memoria
├── aonix-test/            suites de prueba
├── aonix-opt/             optimizador
├── aonix/                 facade + tests/ de integración + tests/data/ (fixtures)
└── aonix-cli/             binario aonix-cli
docs/                      esta documentación
target/                    salida de compilación (ignorada por git)
```

Cada crate declara `version.workspace = true`, `edition.workspace = true` y
toma sus dependencias con `<dep>.workspace = true`.

## Añadir un crate nuevo

1. `crates/aonix-<nombre>/Cargo.toml` con `[lib] name = "aonix_<nombre>"`.
2. Añadirlo a `members` y a `[workspace.dependencies]` en el `Cargo.toml` raíz.
3. Respetar el sentido de capas ([arquitectura](../arquitectura/README.md)):
   nunca depender de un crate de capa superior.
4. Re-exportarlo en la facade (`crates/aonix/src/lib.rs`) como
   `pub mod <nombre> { pub use aonix_<nombre>::*; }`.
5. Crear `docs/subsistemas/<parte>/README.md` e `interno.md`.

## Problemas conocidos del entorno

- Tras añadir un módulo a la facade o un `derive`, `cargo doc` puede fallar con
  "unresolved import" por caché obsoleta: `cargo clean` completo lo resuelve
  (no basta `cargo clean --doc`).
- Un módulo y una función con el mismo nombre (p. ej. `optimize`) obligan a
  desambiguar los enlaces de documentación: ``[`optimize()`]``.

## CI

No hay integración continua (hallazgo H-21; decisión D-8 propone GitHub
Actions). Hasta entonces, ejecutar los cuatro comandos de verificación antes de
cada commit.
