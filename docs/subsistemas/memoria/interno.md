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
        └── experimental/<hex>.aoncir     candidatos rechazados
```

`<hex>` es la parte hexadecimal del hash canónico (sin `blake3:`). Los
archivos se escriben con `aonix_core::format::aoncir::write`, así que su
`[meta]` sigue siendo el genérico (`unnamed_circuit`, H-06; se resuelve en la
Etapa 4). Sí llevan el hash real, que se comprueba al leerlos: un archivo
alterado a mano da `MemoryError::Parse(HashMismatch)`.

## 3. Promoción

`promote(key, &circuit)` = `promote_with_ranking(key, &circuit, DEFAULT_RANKING)`.

```
texto = write(candidato); hash = hash_canonical(candidato)
si no hay active.aoncir:
    escribir active (atómico)                         → InstalledFirst { hash }
si no:
    activo = parse(active.aoncir)
    si hash(activo) == hash                           → AlreadyActive { hash }
    si is_strictly_better(métricas(candidato), métricas(activo), ranking):
        history/<hex activo>.aoncir  ← texto del activo   (solo si no existe)
        active.aoncir                ← candidato          (atómico)
                                                      → Replaced { new_hash, archived_hash }
    si no:
        experimental/<hex candidato>.aoncir ← candidato   (solo si no existe)
                                                      → RejectedNotBetter { candidate_hash, active_hash }
```

No comprueba que el candidato esté verificado ni que tenga la misma interfaz
que el activo (H-01).

Escritura atómica (`write_atomic`): crea directorios, escribe
`<archivo>.tmp`, y `rename` sobre el destino. Sin `fsync` y con nombre de
temporal fijo; sin bloqueo entre procesos (H-18). `write_if_absent` no
sobrescribe nunca (histórico append-only).

## 4. Lectura

| Método | Devuelve |
|--------|----------|
| `active(key)` | `Option<Circuit>` |
| `active_hash(key)` | `Option<String>` (recalculado al leer) |
| `history_hexes(key)`, `experimental_hexes(key)` | Hexes ordenados de los `.aoncir` del directorio |
| `historical(key, hex)` | `Option<Circuit>` (no valida `hex`) |
| `list()` | Todas las `CircuitKey` (directorios `<name>/<parameters>`), ordenadas |

## 5. Errores

```rust
pub enum MemoryError {
    Io(io::Error),
    Parse(AonixError),        // un archivo guardado ya no se puede leer
    InvalidKey { detail: String },
}
```

## 6. Tests

- Unitarios: 6 (con directorios temporales).
- Integración: `crates/aonix/tests/phase4_memory.rs` (1, ciclo completo):
  instalar el full adder redundante → reemplazarlo por el canónico (se archiva)
  → volver a promover el canónico (dedupe) → promover el redundante (rechazado a
  experimental) → recuperar el histórico sin pérdida.
