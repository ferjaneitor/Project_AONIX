# CLI — funcionamiento interno

Código: `crates/aonix-cli/src/main.rs` (un solo archivo, sin dependencias de
parseo de argumentos).

## Estructura

- `main()` → `run(&args)`; `Ok` → `ExitCode::SUCCESS`; `Err(String)` → imprime
  `error: …` en stderr y `ExitCode::FAILURE`.
- `run` despacha por `args[1]` con un `match` sobre cadenas.
- `load(path)`: lee el archivo y llama a `aonix::format::aoncir::parse`.
  Errores: `cannot read …` / `invalid .aoncir: …`.
- Cada subcomando es una función `cmd_*` o `mem_*` que devuelve
  `Result<(), String>`; los errores de las capas inferiores se convierten con
  `to_string()`.

## Detalles por subcomando

| Función | Usa |
|---------|-----|
| `cmd_validate` | `parse` + contadores de `Circuit` |
| `cmd_hash` | `hash_canonical` |
| `cmd_canon` | `parse_document` + `write_document` |
| `cmd_simulate` | `parse_bits` (`'0'`/`'1'`, cualquier otro carácter es error) + `simulate` |
| `cmd_truth_table` | `simulate_exhaustive` |
| `mem_list` / `mem_show` / `mem_history` | `MemoryStore::open(root)` + lectura; `params` por defecto `"base"` |
| `mem_promote` | `parse_document` + `certify` (spec = circuito de referencia) + `MemoryStore::promote` |
| `cmd_explain` | `explain::describe` o `explain::why` |
| `cmd_run` | `coord::Coordinator` con `SearchAgent` o `StreamAgent` |
| `cmd_view` | `view::page` o `view::comparison_page` |
| `cmd_play` | `curriculum::Session`: lee líneas de `stdin`, imprime cada respuesta y cierra al acabar la entrada; el indicador `>` solo sale en una terminal |

## Tests

`crates/aonix-cli/tests/play.rs` (3) y `run.rs` (4) lanzan el binario. Los
demás subcomandos no tienen test propio; las funciones que llaman están cubiertas
por los tests de cada crate.
