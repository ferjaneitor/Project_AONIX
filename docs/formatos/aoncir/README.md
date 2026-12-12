# Formato `.aoncir`

**Estado:** implementado. Versión de formato `1.0.0`, texto TOML.
**Código:** `crates/aonix-core/src/format/aoncir/`.

| Documento | Tipo | Contenido |
|-----------|------|-----------|
| [03 — Especificación](03-especificacion.md) | Norma | Estructura lógica, reglas del grafo, hash canónico, lo que un `.aoncir` no contiene |
| [21 — Sintaxis](21-sintaxis.md) | Norma | Sintaxis física TOML: secciones, campos, reglas numeradas (C1, C2…), ejemplos completos |
| [24 — Etiquetas semánticas](24-etiquetas-semanticas.md) | Norma | Catálogo de `semantic_tag`, tipos de grupo, compatibilidad etiqueta↔grupo, LSB-first |
| [interno.md](interno.md) | Implementación | Parser, validador de documento, writer y hash tal como funcionan hoy |

## Esqueleto mínimo válido

```toml
[format]
format_version = "1.0.0"

[meta]
name    = "inverter"
version = "1.0.0"
level   = 1

[[ports.inputs]]
name = "data_input"
semantic_tag = "data_bit"

[[ports.outputs]]
name = "data_output"
semantic_tag = "data_bit"

[[signals]]
id = "inverted"

[[gates]]
id     = "g_invert"
kind   = "NOT"
inputs = ["data_input"]
output = "inverted"

[[outputs]]
port   = "data_output"
source = "inverted"
```

## Herramientas

```powershell
cargo run -q -p aonix-cli -- validate crates/aonix/tests/data/inverter.aoncir
```

```powershell
cargo run -q -p aonix-cli -- canon crates/aonix/tests/data/inverter.aoncir
```

`canon` reescribe el archivo conservando `[meta]` y `[layout]`, con el hash
calculado. Un `.aoncir` que declare un `hash_canonical` que no es el suyo se
rechaza; déjalo vacío (`""`) o no lo pongas si no lo conoces.

```powershell
cargo run -q -p aonix-cli -- hash crates/aonix/tests/data/inverter.aoncir
```
