# Memoria — funcionamiento interno

Código: `crates/aonix-memory/src/store.rs` (todo el crate en un archivo).

## 1. Clave

```rust
pub struct CircuitKey { name: String, parameters: String }
```

- `CircuitKey::new(name, parameters)`: ambos no vacíos y solo `[a-z0-9_]` →
  si no, `MemoryError::InvalidKey`. Esto impide rutas con `/`, `..` o
  mayúsculas.
- `CircuitKey::simple(name)` = `new(name, "base")`.
- `parameters` es un único token (p. ej. `"base"`, `"bits_4"`), no la tabla
  `[meta].parameters` del `.aoncir`.

## 2. Disposición en disco

```
<root>/
└── <name>/
    └── <parameters>/
        ├── active.aoncir                 oficial activo
        ├── history/<hex>.aoncir          versiones reemplazadas (append-only)
        └── experimental/<hex>.aoncir     candidatos apartados
```

`<hex>` es la parte hexadecimal del hash canónico. Los archivos se escriben con
`write_document`: conservan el `[meta]` y el `[layout]` del candidato, con
`hash_canonical` real y con estos dos campos puestos por la memoria:

| Archivo | `status` | `predecessor` |
|---------|----------|---------------|
| `active.aoncir` | `official_active` | hash de la versión que reemplazó, si la había |
| `history/` | `historical` | el que tenía |
| `experimental/` | `experimental` | el del candidato |

Al leer se comprueba el hash: un archivo alterado a mano da
`MemoryError::Parse(HashMismatch)`.

## 3. Promoción

Solo acepta un [`Verified`](../verificador/interno.md):

`promote(key, &verified)` = `promote_with_ranking(key, &verified, DEFAULT_RANKING)`.

En este orden:

| Paso | Si falla | Resultado | ¿Se guarda? |
|------|----------|-----------|-------------|
| 1. Sin señales muertas (docs/13 regla 26) | | `RejectedDeadSignals` | en `experimental/` |
| 2. No hay activo → se instala | | `InstalledFirst` | en `active` |
| 3. Forma distinta de la del activo (`hash_form`) | | `AlreadyActive` | no |
| 4. Mismos puertos (orden, nombres, etiquetas, grupos, `bit_position`) | | `RejectedInterfaceMismatch` | no |
| 5. Misma función que el activo (todas las entradas; regla 27) | | `RejectedRegression { failing_input }` | no |
| 6. Estrictamente mejor según el ranking | | `RejectedNotBetter` | en `experimental/` |
| 7. Se archiva el activo y se escribe el nuevo | | `Replaced` | `history/` y `active` |

**La primera versión instalada bajo una clave define su interfaz y su función.**
Hoy nada comprueba que sea la que la clave promete; eso lo hará el catálogo de
tareas (Fase 7).

Toda la promoción (leer, comparar, escribir) ocurre con la clave **bloqueada**:
`File::lock` sobre `<clave>/.lock`, válido entre hilos y procesos y liberado
por el sistema si el proceso muere.

Escritura atómica (`write_atomic`): escribe `<archivo>.tmp`, `sync_all` y
`rename` sobre el destino. El nombre del temporal puede ser fijo porque el
bloqueo serializa a los escritores. `write_if_absent` no sobrescribe nunca.

## 4. Lectura

| Método | Devuelve |
|--------|----------|
| `active(key)` | `Option<Circuit>` |
| `active_hash(key)` | `Option<String>` (recalculado al leer) |
| `history_hexes(key)`, `experimental_hexes(key)` | Hexes ordenados de los `.aoncir` del directorio |
| `historical(key, hex)` | `Option<Circuit>`; `hex` debe ser 64 hexadecimales en minúsculas |
| `list()` | Todas las `CircuitKey`, ordenadas |

## 5. Errores

```rust
pub enum MemoryError {
    Io(io::Error),
    Parse(AonixError),          // un archivo guardado ya no se puede leer
    InvalidKey { detail: String },
    InvalidHash { hex: String },
    Verification(VerifyError),  // al comparar con la versión oficial
}
```

## 6. Tests

- Unitarios: 8 (con directorios temporales), entre ellos 8 escritores a la vez
  durante 100 rondas.
- Doctest `compile_fail`: un `Circuit` sin verificar no se puede promover.
- Integración: `crates/aonix/tests/phase4_memory.rs` (7): ciclo completo;
  interfaz distinta; función distinta; señales muertas; meta y linaje
  conservados; archivo alterado; mismo circuito con otros nombres.
