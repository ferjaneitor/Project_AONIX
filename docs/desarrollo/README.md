# Desarrollo

Cómo compilar, probar y modificar AONIX.

| Documento | Contenido |
|-----------|-----------|
| [Tests y fixtures](tests-y-fixtures.md) | Inventario de tests, fixtures `.aoncir` y cómo añadir uno |
| [Convenciones](convenciones.md) | Reglas de código, determinismo, errores, documentación y commits |

## Requisitos

- Rust **1.89** o superior (edición 2024, resolver 3), declarado con
  `rust-version` en `Cargo.toml`. No hay `rust-toolchain.toml`; el CI usa
  exactamente `1.89.0`.
- Dependencias externas: `blake3`, `toml`, `serde`, `thiserror`; y, solo para el
  visor `aonix-viewer`, `wgpu` (backend Vulkan) y `winit`.
- Para **abrir** el visor hace falta un controlador Vulkan; compilar y probar lo
  demás, no.
- Python 3.11 o superior, solo para los scripts de documentación de `tools/`.

## Comandos

Compilar todo:

```powershell
cargo build --workspace
```

Ejecutar los tests (377):

```powershell
cargo test --workspace
```

Lint sin warnings:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Documentación sin warnings:

```powershell
$env:RUSTDOCFLAGS = "-D warnings"; cargo doc --workspace --no-deps
```

Medir el rendimiento (línea base de H-13; imprime tiempos, no los comprueba):

```powershell
cargo test --release -p aonix --test performance_baseline -- --ignored --nocapture --test-threads=1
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
├── aonix-sim/             simulador (combinacional y temporal)
├── aonix-validate/        validador de acciones
├── aonix-verify/          verificador, suites y verificación temporal
├── aonix-eval/            evaluador
├── aonix-memory/          memoria
├── aonix-opt/             optimizador
├── aonix-curriculum/      currículo y la partida (catalog/ con los niveles)
├── aonix-trans-human/     explicaciones
├── aonix-trans-ai/        interfaz para agentes y .aonclg
├── aonix-coord/           coordinador
├── aonix-vis/             modelo visual, escena e interacción (sin GPU)
├── aonix-viewer/          visor Vulkan (binario; demo/)
├── aonix/                 facade + tests/ de integración + tests/data/ (fixtures)
└── aonix-cli/             binario aonix-cli
docs/                      esta documentación
tools/                     status_blocks.py y counts.py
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

GitHub Actions, en [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml):
en cada pull request y en cada push a `master` comprueba el formato y ejecuta los
tests, clippy con `-D warnings` y la documentación con `-D warnings`, en `windows-latest` con
Rust `1.89.0` y `--locked` (un `Cargo.lock` desactualizado falla).
