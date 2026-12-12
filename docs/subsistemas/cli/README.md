# CLI (`aonix-cli`)

**Crate:** `aonix-cli` (`crates/aonix-cli/src/main.rs`), binario `aonix-cli`.
**Estado:** implementada (Fases 1 y 4).
**Funcionamiento interno:** [interno.md](interno.md).

Interfaz de línea de comandos para humanos. Depende solo de la facade `aonix`.
En la norma, la CLI es también el primer "agente humano" del currículo
([docs/11](../../proyecto/11-roadmap.md), Fase 7).

## Uso

```powershell
cargo run -q -p aonix-cli -- help
```

| Subcomando | Argumentos | Salida |
|------------|-----------|--------|
| `validate` | `<file.aoncir>` | `valid: N input(s), N output(s), N signal(s), N gate(s), N semantic group(s)` |
| `hash` | `<file.aoncir>` | `blake3:<hex>` |
| `canon` | `<file.aoncir>` | El `.aoncir` reescrito por el writer canónico (conserva `[meta]` y `[layout]`) |
| `simulate` | `<file.aoncir> <bits>` | `out = <bits>` y `puerto=bit` por salida; `<bits>` en orden de puertos de entrada, p. ej. `101` |
| `truth-table` | `<file.aoncir>` | Cabecera `# entradas \| salidas` y una fila por combinación (LSB-first) |
| `mem list` | `<root>` | Claves almacenadas |
| `mem show` | `<root> <name> [params]` | Hash e interfaz del activo |
| `mem history` | `<root> <name> [params]` | Hashes archivados |
| `mem promote` | `<root> <name> <params> <file>` | Resultado de la promoción |
| `help`, `--help`, `-h` | — | Ayuda |

Ejemplo:

```powershell
cargo run -q -p aonix-cli -- truth-table crates/aonix/tests/data/one_bit_full_adder.aoncir
```

Código de salida: `0` si todo va bien; `1` con `error: <mensaje>` en stderr si
algo falla.

Advertencia: `mem promote` no verifica el circuito contra ninguna
especificación (hallazgo H-01).
