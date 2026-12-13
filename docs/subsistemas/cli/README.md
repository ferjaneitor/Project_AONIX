# CLI (`aonix-cli`)

**Crate:** `aonix-cli` (`crates/aonix-cli/src/main.rs`), binario `aonix-cli`.
**Estado:** implementada (Fases 1, 4, 7, 8, 10 y 11).
**Funcionamiento interno:** [interno.md](interno.md).

Interfaz de línea de comandos para humanos. Depende solo de la facade `aonix`.
Con `play`, es también el primer "agente humano" del currículo
([cómo se juega](../curriculo/interno.md)).

## Uso

```powershell
cargo run -q -p aonix-cli -- help
```

| Subcomando | Argumentos | Salida |
|------------|-----------|--------|
| `validate` | `<file.aoncir>` | `valid: N input(s), N output(s), N signal(s), N gate(s), N semantic group(s)` |
| `hash` | `<file.aoncir>` | `blake3:<hex>` |
| `canon` | `<file.aoncir>` | El `.aoncir` reescrito por el writer canónico (conserva `[meta]` y `[layout]`) |
| `simulate` | `<file.aoncir> <bits> [<bits> …]` | `out = <bits>` y `puerto=bit` por salida. Con `[temporal]`, un argumento por paso (solo las entradas sin cable) |
| `truth-table` | `<file.aoncir>` | Cabecera `# entradas \| salidas` y una fila por combinación (LSB-first) |
| `mem list` | `<root>` | Claves almacenadas |
| `mem show` | `<root> <name> [params]` | Hash e interfaz del activo |
| `mem history` | `<root> <name> [params]` | Hashes archivados |
| `mem promote` | `<root> <name> <params> <file> --spec <reference.aoncir>` | Verifica contra el circuito de referencia y, si pasa, promueve |
| `play` | `<agente> [--data <carpeta>]` | Partida de los niveles 0–5, una orden por línea (carpeta por defecto `aonix-data`) |
| `explain` | `<file.aoncir> [bits]` | Sin bits, un párrafo con lo que calcula; con bits, por qué cada salida vale lo que vale |
| `run` | `<tarea> [--agent search\|stdin] [--name <agente>] [--data <carpeta>]` | Un episodio del coordinador; con `stdin` imprime el estado y lee una acción por línea |
| `serve` | `[--data <carpeta>]` | El [protocolo](../../formatos/protocolo.md) para la IA de otro proyecto: JSON por líneas |
| `submit` | `<agente> <carpeta> [--data <carpeta>]` | Entrega una computadora (nivel 13 en adelante): la verifica, la compara con la referencia humana y la guarda |
| `help`, `--help`, `-h` | — | Ayuda |

Ejemplo:

```powershell
cargo run -q -p aonix-cli -- truth-table crates/aonix/tests/data/one_bit_full_adder.aoncir
```

Código de salida: `0` si todo va bien; `1` con `error: <mensaje>` en stderr si
algo falla.

`mem promote` exige `--spec`: un `.aoncir` de referencia con el que el
candidato debe coincidir en todas las entradas. Un candidato que no verifica
da error; uno verificado puede aún rechazarse (ver
[memoria](../memoria/interno.md) §3).
