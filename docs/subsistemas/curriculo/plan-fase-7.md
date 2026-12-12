# Fase 7 (currículo) — plan de implementación

**Objetivo:** los niveles 0–5 jugables por la CLI, con progreso guardado.
**Norma y diseño:** [interno.md](interno.md) (manda sobre este plan).
**Arquitectura:** crate `aonix-curriculum` sobre el validador, el verificador,
el evaluador y la memoria; la CLI solo pasa líneas. Rust 2024, sin dependencias
nuevas (`serde`, `toml`, `thiserror` ya están en el workspace).

## Restricciones

- Solo AND, OR y NOT; ninguna orden crea otra compuerta.
- `rust-version = "1.89"`; clippy y doc sin avisos; `rustfmt` solo en archivos nuevos.
- Sin commits sin permiso.
- El nombre del agente se valida como `snake_case` antes de usarlo como ruta.

## Qué puede fallarle a quien juega (cada línea tiene su test)

1. Repetir una tarea con una solución peor no debe perder la mejor.
2. Líneas con espacios de más, `\r` o mayúsculas en la orden.
3. `test` con un número de bits equivocado.
4. Abandonar o cortar la entrada no debe borrar los errores cometidos.
5. Un archivo de progreso ilegible no se sobrescribe.

## Tarea 1 — Catálogo

**Archivos:** `crates/aonix-curriculum/{Cargo.toml,src/lib.rs,src/catalog.rs}`,
`catalog/level-{0..5}.toml`, `catalog/didactic/*.aoncir`; `Cargo.toml`,
`crates/aonix/{Cargo.toml,src/lib.rs}`; test `crates/aonix/tests/curriculum.rs`.

```rust
pub struct Catalog { pub levels: Vec<Level> }
impl Catalog { pub fn builtin() -> Result<Catalog, CatalogError>;
               pub fn find(&self, id: &str) -> Option<(&Level, &Task)>; }
pub fn parse_level(text: &str) -> Result<Level, CatalogError>;
pub struct Level { pub id: u8, pub name: String, pub version: String, pub required: usize,
    pub max_invalid_percent: Option<u64>, pub gate_factor_percent: Option<usize>,
    pub sharing_required: usize, pub tasks: Vec<Task> }
pub struct Task { pub id: String, pub name: String, pub kind: TaskKind }
pub enum TaskKind { Build(Box<BuildTask>), Quiz(QuizKind) }
pub struct BuildTask { pub inputs: Vec<Port>, pub outputs: Vec<Port>,
    pub groups: Vec<SemanticGroup>, pub table: TruthTable, pub best_gates: usize }
```

- [x] Tests: 41 tareas repartidas `[4,4,16,6,5,6]`; la tabla de `func2_n` es `n`
      en binario; un campo desconocido, una tabla corta o una salida sin tabla se
      rechazan. Ejecutar y ver que fallan.
- [x] Mínimos de compuertas por búsqueda exhaustiva (script fuera del repo).
- [x] Implementar y ver los tests en verde.

## Tarea 2 — Sesión: intentos, progreso y avance

**Archivos:** `src/{progress.rs,episode.rs,quiz.rs,session.rs}`; mismo archivo de test.

```rust
pub struct Session;                       // una partida de un agente
impl Session {
    pub fn open(data: &Path, agent: &str) -> Result<Session, SessionError>;
    pub fn handle(&mut self, line: &str) -> Result<Reply, SessionError>;
    pub fn close(&mut self) -> Result<(), SessionError>;   // fin de la entrada
    pub fn progress(&self) -> &Progress;
}
pub struct Reply { pub text: String, pub quit: bool }
pub struct Progress { pub agent: String, pub open_level: u8,
    pub levels: Vec<LevelStats>, pub tasks: BTreeMap<String, TaskRecord> }
impl Progress { pub fn report(&self, level: &Level) -> LevelReport; }
pub struct TaskRecord { pub attempts: u32, pub solved: bool,
    pub best_gates: Option<usize>, pub shares_signal: bool }
pub struct LevelStats { pub proposed: u64, pub invalid: u64, pub forbidden: u64 }
impl LevelReport { pub fn passed(&self) -> bool; }   // campos: mastered, required, invalid_percent, sharing…
```

- [x] Tests: las 41 tareas resueltas con `best_gates` superan los seis niveles;
      nivel cerrado; circuito erróneo muestra casos y no cuenta; solución grande
      resuelta pero no dominada hasta mejorarla; inválidas, prohibidas y erratas;
      señales muertas; memoria desde el nivel 2; nombre de agente con `../`; y
      las cinco líneas de la lista de arriba. Ver que fallan.
- [x] Implementar y ver en verde.

## Tarea 3 — CLI

**Archivos:** `crates/aonix-cli/src/main.rs`, `crates/aonix-cli/tests/play.rs`,
`.gitignore` (`aonix-data/`).

- [x] Test: el binario con órdenes por `stdin` resuelve una tarea y guarda el
      progreso. Ver que falla.
- [x] `aonix-cli play <agente> [--data <carpeta>]`; ver en verde.

## Tarea 4 — Documentación y verificación

- [x] `docs/20` (las dos contradicciones), bloques de estado, `progreso.md`,
      `decisiones.md`, `tests-y-fixtures.md`, README.
- [x] `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets -- -D warnings`,
      `cargo doc --workspace --no-deps` con `-D warnings`, enlaces de los `.md`.
- [x] Probar a mano una partida en la CLI.
