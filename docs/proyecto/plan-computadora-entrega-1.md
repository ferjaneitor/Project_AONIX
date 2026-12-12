# Entrega 1 — El nivel 13 de punta a punta: plan de implementación

> **Para agentes:** SUB-SKILL OBLIGATORIA: usar superpowers:subagent-driven-development
> o superpowers:executing-plans para ejecutar este plan tarea a tarea. Los pasos
> usan casillas (`- [ ]`) para el seguimiento.

**Objetivo:** que un programa externo pueda entregar una computadora hecha solo de
AND, OR y NOT, con sus programas, y AONIX la verifique en el nivel 13, mida
tamaño, tiempo y energía y la premie frente a una referencia humana.

**Arquitectura:** un motor de simulación con retardo de 1 por compuerta
(`Timed`, en `aonix-sim`) sustituye por dentro al de hoy; `Sequential` pasa a
usarlo en dos fases. `aonix-verify` gana el «mundo» que enciende una computadora,
le pasa bytes por un saludo de cuatro fases y comprueba la salida. El currículo
gana tareas de computadora; un crate nuevo, `aonix-reference`, genera en Rust la
computadora de referencia; el coordinador recibe versiones, las verifica, las
premia y guarda su historia; el protocolo expone todo.

**Tecnología:** Rust 2024, Rust 1.89, workspace existente. Sin dependencias
externas nuevas.

**Diseño:** [diseno-computadora.md](diseno-computadora.md) (aprobado el
2026-12-12). Quien ejecute lee los dos.

## Restricciones globales

- Solo Rust (T-69): nada de otros lenguajes, tampoco en cadenas. Los programas
  de la referencia se escriben como código Rust (un enum de instrucciones), no
  como archivos de ensamblador.
- R2: solo `AND`, `OR`, `NOT`; `GateKind` no cambia. El `Circuit` sigue siendo
  acíclico; los lazos solo con cables de `[temporal]`.
- Determinismo: `BTreeMap`/`BTreeSet`; azar solo `SplitMix64`. La única entrada
  impredecible es la semilla secreta de cada verificación, que se guarda.
- Física (diseño §6): en `t+1` cada compuerta vale la función de sus entradas en
  `t`; los cables copian en el mismo instante; en `t = 0` todo vale 0; tamaño =
  compuertas; energía = cambios de salida de compuertas.
- Interfaz de computadora (diseño §8.1): entradas `in_data_0`…`in_data_7`,
  `in_valid`, `out_ack`; salidas `in_ack`, `out_data_0`…`out_data_7`,
  `out_valid`, `done`.
- Premio (diseño §8.5): por problema `10 + recorte(±4, w_t·log2(T_h/T_ia) +
  w_e·log2(E_h/E_ia))`; una vez `recorte(±2, log2(A_h/A_ia))`.
- 32 entradas aleatorias más los casos límite por problema y verificación.
- Niveles en orden (D15).
- Código e identificadores en inglés; documentación en español; muchos archivos
  en CRLF: conservar el final de línea.
- Rama `computadora-entrega-1` desde `diseno-computadora`; un commit por tarea,
  `git push` al acabar cada una. Antes de cada commit, los cuatro comandos:
  `cargo fmt --all -- --check`, `cargo test --workspace --locked`,
  `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked`.
- Los tests nuevos van en `crates/aonix/tests/` (la CLI en `crates/aonix-cli/tests/`),
  salvo los unitarios de cada crate.

## Foco de la revisión

Lo que el diseño implica y ningún test cubriría por sí solo; cada línea tiene su
test en la tarea indicada:

1. Una computadora que deja `out_valid` a 1 para siempre: el mundo cuenta un solo
   byte y la ejecución acaba por tiempo, sin colgarse (tarea 3).
2. Una computadora que nunca toma el programa: error de arranque por tiempo, sin
   colgarse (tarea 3).
3. Una carpeta entregada sin un programa o con una computadora ilegible: error
   claro, sin entrada en la historia y sin tocar el progreso (tarea 7).
4. Dos entregas del mismo agente a la vez: números de versión distintos, las dos
   guardadas (tarea 7).
5. Una salida con bytes de más o de menos: el problema falla y el informe dice la
   entrada, lo esperado y lo obtenido (tarea 4).

---

### Tarea 1: Motor con retardo (`Timed`)

**Archivos:**
- Crear: `crates/aonix-sim/src/simulation/timed.rs`
- Modificar: `crates/aonix-sim/src/simulation/mod.rs`, `crates/aonix-sim/src/simulation/temporal.rs` (solo `TemporalError`)
- Test: `crates/aonix/tests/timed.rs`

**Interfaces:**
- Consume: `Netlist` (`aonix-core`), `Circuit`.
- Produce (exportado en `aonix_sim::simulation`):
  - `pub struct Timed`
  - `Timed::new(circuit: &Circuit, wires: &[(&str, &str)]) -> Result<Timed, TemporalError>`
  - `set_input(&mut self, input: usize, value: bool)` (posición entre los puertos de entrada; panic si la entrada la mueve un cable)
  - `input(&self, input: usize) -> bool`, `output(&self, output: usize) -> bool`, `outputs(&self) -> Vec<bool>`
  - `tick(&mut self) -> usize` (compuertas que cambiaron en ese instante)
  - `settle(&mut self, limit: u64) -> Result<u64, TemporalError>` (instantes hasta la calma)
  - `recompute(&mut self)` (pone cada compuerta en su valor de calma para las entradas actuales, sin contar tiempo ni energía)
  - `time(&self) -> u64`, `energy(&self) -> u64`, `node_count(&self) -> usize`
  - `wired_inputs(&self) -> &[usize]`, `external_ports(&self) -> &[usize]`
  - `TemporalError::LoopWithoutGate(String)` (nueva variante)

- [ ] **Paso 1: Escribir los tests que fallan**

```rust
#[test] fn a_gate_answers_one_unit_after_its_input()        // cadena de 3 NOT: la salida cambia exactamente 3 instantes después
#[test] fn at_power_on_everything_is_zero_and_a_not_rises_at_one() // time()==0 todo a 0; tras tick() la NOT vale 1; energy()==1
#[test] fn a_not_that_reads_itself_oscillates_with_period_two()   // salida 0,1,0,1…; settle(100) == Err(DoesNotSettle)
#[test] fn a_and_of_x_and_not_x_glitches_for_one_unit()           // x 0→1: la AND vale 1 en un solo instante y vuelve a 0
#[test] fn energy_counts_every_change_of_a_gate()                 // el pulso anterior suma 2 a energy()
#[test] fn a_loop_without_any_gate_is_refused()                    // salida asignada a una entrada que la realimenta: LoopWithoutGate
#[test] fn the_same_inputs_give_the_same_time_and_energy()
#[test] fn recompute_reaches_the_calm_values_without_time()       // == valores tras settle; time() y energy() no cambian
```

- [ ] **Paso 2:** `cargo test -p aonix --test timed` → no compila (`Timed` no existe).
- [ ] **Paso 3: Implementar `Timed` en `timed.rs`.** Por eventos: guardar el
  valor de cada nodo del `Netlist` y quién lee a cada uno; en cada instante solo
  se recalculan los lectores de lo que cambió en el anterior, con los valores del
  anterior. Tras calcular, cada cable copia el valor de su puerto de salida a su
  entrada en el mismo instante (y esa entrada cuenta como cambiada para el
  siguiente). En `new` todas las compuertas quedan pendientes (el encendido). Un
  lazo sin compuerta: seguir desde cada cable la fuente de su puerto de salida; si
  es una entrada movida por otro cable y se vuelve al principio, rechazar.
- [ ] **Paso 4:** `cargo test -p aonix --test timed` → PASA.
- [ ] **Paso 5:** documentar la física en `docs/subsistemas/simulador/temporal.md`
  (sección nueva «Física con retardo», con los seis puntos del diseño §6) y
  commit `feat: motor de simulacion con retardo de 1 por compuerta y energia`.

### Tarea 2: Niveles 11–12 con la física nueva

**Archivos:**
- Modificar: `crates/aonix-sim/src/simulation/temporal.rs` (`Sequential` sobre `Timed`), `crates/aonix-curriculum/src/machine.rs`, `crates/aonix-curriculum/catalog/level-12.toml`, `level-13.toml` (sus tres tareas pasan al 12), `crates/aonix/tests/data/solutions_11_13.txt`, `crates/aonix/tests/temporal.rs`, `crates/aonix/tests/data/temporal/minimal_cpu.aoncir` si falla
- Test: `crates/aonix/tests/temporal.rs`, `curriculum.rs`, `coordinator.rs`, `agent.rs`, `aonix-cli/tests/run.rs` (existentes)

**Interfaces:**
- Consume: `Timed` (tarea 1).
- Produce: misma API de `Sequential` que hoy (`new`, `external_inputs`, `external_ports`, `state`, `set_state`, `step`), con otro significado:
  - `new` enciende y espera la calma (límite `4·node_count + 64`); si no llega, `DoesNotSettle`.
  - `state()` = valores de las entradas movidas por cables **seguidos de** los de las entradas externas; `set_state` los repone y llama a `recompute`.
  - `step(external)` aplica en dos fases: primero todas las externas salvo las etiquetadas `clock` o `enable`, calma; después esas, calma. Devuelve todas las salidas.
  - Máquinas: `clocked` guarda el reloj anterior en el estado (bit 63) y hace `if !reloj_anterior { maestro = siguiente }; if reloj_nuevo { salida = maestro } else { maestro = siguiente }`. `d_latch` guarda el `enable` anterior y toma `d` si el anterior **o** el nuevo valen 1.

- [ ] **Paso 1: Tests nuevos en `temporal.rs`**

```rust
#[test] fn data_settles_before_the_clock_moves()  // flip-flop D: d y clock cambian a la vez; q toma la d nueva, como la máquina
#[test] fn the_state_remembers_the_last_clock()   // state().len() == cables + externas; set_state(state()) no cambia el siguiente step
```

- [ ] **Paso 2:** `cargo test -p aonix --test temporal` → fallan.
- [ ] **Paso 3:** reescribir `Sequential` sobre `Timed` y actualizar `clocked` y
  `d_latch`. Mover `program_counter`, `instruction_decoder` y `accumulator` al
  nivel 12 (`name = "Memoria y piezas de CPU"`, `required = 6`); dejar
  `level-13.toml` con su cabecera, `required = 0` y sin tareas hasta la tarea 4.
- [ ] **Paso 4:** `cargo test --workspace`. Las soluciones de `solutions_11_13.txt`
  que fallen por pulsos falsos se corrigen en la solución: un multiplexor de
  latch `a·s + b·¬s` necesita el término de consenso `a·b`. Si una solución
  crece, subir su `best_gates`. Si el test de la CPU de ejemplo (`temporal.rs`,
  `run.rs`) falla, corregir igual `minimal_cpu.aoncir`.
- [ ] **Paso 5:** todo en verde; actualizar `temporal.md` (dos fases, máquinas) y
  la tabla de niveles de `docs/subsistemas/curriculo/interno.md`; commit
  `feat: niveles 11 y 12 con la fisica nueva, en dos fases`.

### Tarea 3: El mundo de la computadora

**Archivos:**
- Crear: `crates/aonix-verify/src/computer.rs`
- Modificar: `crates/aonix-verify/src/lib.rs`
- Test: `crates/aonix/tests/computer_run.rs`

**Interfaces:**
- Consume: `Timed`, `CircuitDocument`.
- Produce (exportado en `aonix_verify`):
  - `pub struct Limits { pub boot_ticks: u64, pub run_ticks: u64, pub program_bytes: usize, pub gates: usize }`
  - `pub struct Run { pub output: Vec<u8>, pub time: u64, pub energy: u64 }`
  - `pub enum RunError { Interface(String), Temporal(TemporalError), ProgramTooLarge { given: usize, most: usize }, TooManyGates { given: usize, most: usize }, BootTimeout(u64), DoneDuringBoot, RunTimeout { limit: u64, output: Vec<u8> } }` (`thiserror`, `Clone`, `PartialEq`)
  - `pub fn run(computer: &CircuitDocument, program: &[u8], input: &[u8], limits: &Limits) -> Result<Run, RunError>`

El mundo (decidido aquí): tras cada `tick` lee las salidas y fija entradas que
valen desde el siguiente. Entrada: los bytes son el programa y después la
entrada; por byte, primero el dato, al instante siguiente `in_valid = 1`;
cuando ve `in_ack = 1`, `in_valid = 0`; cuando ve `in_ack = 0`, el siguiente
byte. Salida: con `out_valid = 1` y `out_ack = 0` apunta `out_data` y pone
`out_ack = 1`; con `out_valid = 0` pone `out_ack = 0`. La ventana empieza el
instante en que `in_valid` sube para el primer byte del problema y acaba cuando
ve `done = 1`. Toda entrada que no sea de la interfaz tiene que recibir un cable.

- [ ] **Paso 1: Tests que fallan.** Las computadoras de prueba se escriben a mano
  en el test, sin estado:

```rust
#[test] fn a_wired_echo_returns_every_byte_and_times_out_without_done()
  // out_data = in_data, out_valid = in_valid, in_ack = out_ack, done nunca:
  // Err(RunTimeout { output }) con output == programa ++ entrada
#[test] fn a_computer_missing_a_port_is_refused()            // Err(Interface(..)) que nombra el puerto
#[test] fn an_extra_input_without_a_wire_is_refused()
#[test] fn done_before_the_problem_is_an_error()              // done = OR(x, NOT x): Err(DoneDuringBoot)
#[test] fn a_computer_that_never_takes_the_program_times_out_in_boot() // in_ack fijo a 0: Err(BootTimeout(_))
#[test] fn a_byte_held_forever_is_counted_once()             // out_valid fijo a 1: RunTimeout con output.len() == 1
#[test] fn too_big_a_program_or_circuit_is_refused_before_running()
```

- [ ] **Paso 2:** `cargo test -p aonix --test computer_run` → no compila.
- [ ] **Paso 3:** implementar `run` en `computer.rs` con las reglas de arriba.
- [ ] **Paso 4:** → PASA.
- [ ] **Paso 5:** crear `docs/subsistemas/computadora/README.md` e `interno.md`
  (interfaz, saludo, ventana, errores) y enlazarlos desde
  `docs/subsistemas/README.md`; commit `feat: el mundo que enciende una computadora y le pasa bytes`.

### Tarea 4: Problemas y nivel 13

**Archivos:**
- Modificar: `crates/aonix-verify/src/computer.rs`, `crates/aonix-curriculum/src/catalog.rs`, `crates/aonix-curriculum/src/lib.rs`, `crates/aonix-curriculum/catalog/level-13.toml`, `crates/aonix-curriculum/src/session.rs`, `crates/aonix-coord/src/protocol.rs` (`tasks` las omite)
- Crear: `crates/aonix-curriculum/src/problems.rs`
- Test: `crates/aonix/tests/computer_problems.rs`, `curriculum.rs`

**Interfaces:**
- Consume: `run`, `Limits`, `RunError` (tarea 3), `SplitMix64`.
- Produce:
  - En `aonix_verify`: `pub struct Problem { pub id: &'static str, pub generate: fn(&mut SplitMix64) -> Vec<u8>, pub expected: fn(&[u8]) -> Vec<u8>, pub edge_cases: fn() -> Vec<Vec<u8>> }`; `pub const RANDOM_TESTS: usize = 32`; `pub fn inputs(problem: &Problem, seed: u64) -> Vec<Vec<u8>>` (casos límite y después 32 aleatorias); `pub struct Failure { pub input: Vec<u8>, pub expected: Vec<u8>, pub got: String }`; `pub struct ProblemReport { pub passed: bool, pub failure: Option<Failure>, pub mean_time: f64, pub max_time: u64, pub mean_energy: f64 }`; `pub fn verify_problem(computer: &CircuitDocument, program: &[u8], problem: &Problem, seed: u64, limits: &Limits) -> ProblemReport` (se detiene en el primer fallo).
  - En `aonix_curriculum`: `TaskKind::Computer(Box<ComputerTask>)`; `pub struct ComputerTask { pub problem: Problem, pub goal: String, pub time_weight: f64, pub energy_weight: f64, pub limits: Limits }`; campos TOML `computer`, `goal`, `time_weight`, `energy_weight`, `run_ticks`, `boot_ticks` (los límites de programa y compuertas, constantes del crate: 1 024 bytes y 2 000 000 compuertas, revisables en la tarea 9).

Formato de los tres problemas: entrada `n` (1…32) y `n` bytes. Salida: `eco`, los
`n` bytes; `suma`, un byte con la suma módulo 256; `maximo`, un byte con el
mayor. Casos límite: `n = 1`, `n = 32`, todo 0, todo 255, creciente,
decreciente. Pesos (tiempo/energía): eco 0,5/0,5; suma 0,7/0,3; maximo 0,3/0,7.
`run_ticks = 2 000 000`, `boot_ticks = 1 000 000` de partida.

- [ ] **Paso 1: Tests que fallan**

```rust
#[test] fn each_problem_says_what_must_come_out()       // expected(&[3,1,2,3]): eco [1,2,3]; suma [6]; maximo [3]; suma de 255 y 2 da [1]
#[test] fn inputs_are_the_same_for_a_seed_and_differ_between_seeds() // 32 + casos límite; n en 1..=32
#[test] fn level_13_holds_three_computer_problems_with_weights_that_add_to_one()
#[test] fn a_wrong_number_of_bytes_fails_and_says_why()  // eco que devuelve un byte de más: failure con input, expected y got
#[test] fn computer_problems_are_not_offered_as_episodes() // catalog_task("eco") == None; `tasks` del protocolo no la lista
#[test] fn playing_a_computer_problem_explains_how_to_deliver_it() // `play eco` responde con «aonix-cli submit»
```

- [ ] **Paso 2:** → fallan.
- [ ] **Paso 3:** implementar `Problem`, `inputs`, `verify_problem`, los tres
  problemas en `problems.rs` (`pub(crate) fn lookup(name: &str) -> Option<Problem>`),
  el tipo de tarea en el catálogo y su respuesta en la partida.
- [ ] **Paso 4:** → PASA, y `cargo test --workspace` en verde (el test de la
  partida completa deja de exigir el nivel 13 hasta la tarea 7).
- [ ] **Paso 5:** documentar los problemas en `docs/subsistemas/computadora/interno.md`;
  commit `feat: problemas de computadora y nivel 13`.

### Tarea 5: Piezas de la referencia

**Archivos:**
- Crear: `crates/aonix-reference/` (`Cargo.toml`, `src/lib.rs`, `src/net.rs`, `src/blocks.rs`), añadirlo a `members` del workspace
- Test: unitarios en `src/blocks.rs`

**Interfaces:**
- Consume: `CircuitBuilder`, `CircuitDocument`, `Temporal`, `Timed`.
- Produce:
  - `net.rs`: `pub struct Net` (crea señales y compuertas con nombres automáticos); `pub type Sig`; `Net::input(&mut self, name: &str) -> Sig`, `and(&mut self, a: Sig, b: Sig) -> Sig`, `or`, `not`, `output(&mut self, name: &str, s: Sig)`, `loop_back(&mut self, name: &str) -> (Sig, Feedback)` y `Feedback::close(self, net: &mut Net, s: Sig)` (crea la entrada `<name>_previous`, la salida `<name>` y su cable), `Net::finish(self, name: &str) -> CircuitDocument`.
  - `blocks.rs`: `mux2`, `d_flip_flop` (maestro-esclavo sin pulsos falsos), `register(width)`, `adder(width)`, `decoder(bits)`, `ram(words, width)`, `oscillator(half_period: usize) -> Sig`. Firmas a gusto de quien implementa, siempre sobre `Net` y `Sig`.

- [ ] **Paso 1:** tests unitarios: cada bloque, simulado con `Timed` y su reloj,
  hace lo que dice en secuencias con semilla, **incluido** un dato que cambia en
  el instante siguiente al flanco (no debe colarse); el oscilador tiene el
  periodo pedido.
- [ ] **Paso 2:** → fallan.
- [ ] **Paso 3:** implementar.
- [ ] **Paso 4:** → PASA.
- [ ] **Paso 5:** commit `feat: piezas con compuertas para las referencias`.

### Tarea 6: Referencia humana 1 (`acc8`)

**Archivos:**
- Crear: `crates/aonix-reference/src/acc8.rs`, `crates/aonix-reference/src/programs.rs`, `crates/aonix-curriculum/reference/level-13/computer.aoncir`, `…/programs/{eco,suma,maximo}.bin`, `.gitattributes` (`*.bin binary`), `docs/subsistemas/computadora/referencia-1.md`
- Modificar: `crates/aonix-curriculum/src/catalog.rs` (`Level::reference`)
- Test: en `aonix-reference` (`tests/acc8.rs`)

**Interfaces:**
- Consume: `Net`, bloques (tarea 5); `verify_problem`, `inputs` (tarea 4).
- Produce: `aonix_reference::acc8::computer(memory_bytes: usize) -> CircuitDocument`; `aonix_reference::programs::{eco, suma, maximo}() -> Vec<u8>`; en el catálogo `pub struct Reference { pub computer: CircuitDocument, pub programs: BTreeMap<String, Vec<u8>> }` y `Level::reference: Option<Reference>`, cargado con `include_str!`/`include_bytes!`.

Diseño de la referencia (decidido aquí; el detalle de compuertas es libre):
memoria única de 32 bytes hecha con compuertas; acumulador `A` de 8 bits, bit de
acarreo `F`, contador de programa de 5 bits; instrucción de un byte
`opcode[7:5] dirección[4:0]`: `0 LDA`, `1 STA`, `2 ADD` (A ← A + M, F = acarreo),
`3 SUB` (A ← A − M, F = préstamo), `4 JMP`, `5 JZ` (A = 0), `6 JC` (F = 1),
`7 IO` (dirección 0 = IN a `A`, 1 = OUT de `A`, 2 = HALT, que sube `done`).
Arranque: el primer byte es la longitud `L` (≤ 32) y los `L` siguientes se
guardan en las direcciones `0…L−1`; después se ejecuta desde 0. Reloj de un
oscilador con periodo mayor que su camino más largo.

- [ ] **Paso 1: Tests que fallan**

```rust
#[test] fn the_reference_solves_level_13_on_several_seeds()     // verify_problem pasa en eco, suma y maximo con 3 semillas
#[test] fn the_saved_reference_is_the_generated_one()           // archivos de crates/aonix-curriculum/reference/level-13 == generados
#[test] #[ignore] fn regenerate()                                 // escribe esos archivos
```

- [ ] **Paso 2:** → fallan.
- [ ] **Paso 3:** implementar `acc8`, los tres programas como `Vec` de un enum
  `Instruction` codificado en Rust, ejecutar `regenerate` y cargar la referencia
  en el catálogo.
- [ ] **Paso 4:** → PASA. Si no se puede construir una memoria fiable con esta
  física sin trucos frágiles, **parar y avisar al usuario** (diseño §11).
- [ ] **Paso 5:** `referencia-1.md` con el juego de instrucciones, el arranque y
  sus medidas; commit `feat: referencia humana 1, maquina de acumulador de 8 bits`.

### Tarea 7: Entregar versiones

**Archivos:**
- Crear: `crates/aonix-coord/src/computer.rs`
- Modificar: `crates/aonix-coord/src/lib.rs`, `crates/aonix-coord/src/coordinator.rs` (niveles en orden en `run`), `crates/aonix-curriculum/src/progress.rs` (`Progress::read`)
- Test: `crates/aonix/tests/computer_submit.rs`; ajustar `coordinator.rs`, `protocol.rs`, `curriculum.rs`, `fuzz_parser.rs`, `agent.rs` para abrir niveles antes de usarlos

**Interfaces:**
- Consume: `verify_problem`, `inputs` (tarea 4), `Level::reference` (tarea 6), `Progress::update`.
- Produce:
  - `pub fn Progress::read(data: &Path, agent: &str, catalog: &Catalog) -> Result<Progress, ProgressError>`
  - `pub struct ProblemScore { pub time_weight: f64, pub energy_weight: f64, pub time_ratio: f64, pub energy_ratio: f64 }`
  - `pub fn reward(problems: &[ProblemScore], area_ratio: f64, passed: bool) -> f64` (cocientes humano/IA; 0 si no pasó)
  - `pub struct ProblemResult { pub id: String, pub level: u8, pub report: ProblemReport, pub time_ratio: f64, pub energy_ratio: f64 }`
  - `pub struct SubmitResult { pub version: u32, pub record: PathBuf, pub gates: usize, pub area_ratio: f64, pub problems: Vec<ProblemResult>, pub levels_passed: Vec<u8>, pub reward: f64 }`
  - `Coordinator::submit(&self, agent: &str, folder: &Path) -> Result<SubmitResult, CoordinatorError>` y `submit_with_seed(&self, agent: &str, folder: &Path, seed: u64)`
  - `Coordinator::try_problem(&self, folder: &Path, problem: &str, input: &[u8]) -> Result<(Run, Vec<u8>), CoordinatorError>` (la ejecución y lo esperado)

Reglas (decididas aquí): la carpeta tiene `computer.aoncir` y
`programs/<problema>.bin`; se comprueba entera **antes** de reservar número. Se
verifican todos los problemas de los niveles de computadora `13…=open_level`;
si `open_level < 13`, error. La semilla sale de
`std::collections::hash_map::RandomState` (aleatoria sin dependencias) y se
guarda. La referencia del nivel más alto verificado se ejecuta con las mismas
entradas. Los niveles aprobados son los consecutivos desde el 13 con todo bien;
sus problemas quedan `solved` en el progreso. La historia va en
`<datos>/computers/<agente>/<n>/` (`computer.aoncir`, `programs/`,
`result.toml` con semilla, compuertas, medidas y premio); `n` se reserva con
`create_dir`. `Coordinator::run` rechaza las tareas del catálogo de un nivel
mayor que el abierto del agente.

- [ ] **Paso 1: Tests que fallan**

```rust
#[test] fn the_reward_is_ten_per_problem_when_equal_to_the_humans() // reward(&[iguales; 3], 1.0, true) == 30.0
#[test] fn twice_as_fast_adds_what_half_as_fast_takes_away()       // w_t=1: ratio 2 → 11; ratio 0.5 → 9
#[test] fn the_reward_is_clipped_and_a_failure_gets_nothing()      // ratio 1e9 → 14 por problema; área 1e9 → +2; passed=false → 0
#[test] fn the_reference_delivered_as_a_version_passes_level_13()  // levels_passed == [13], premio 30, historia escrita, los tres problemas `solved` y el nivel 13 aprobado en el progreso
#[test] fn hardcoded_answers_do_not_pass()                          // programa que devuelve siempre el mismo byte: falla con failure
#[test] fn a_level_that_is_not_open_cannot_be_delivered()          // agente nuevo: error, nada escrito
#[test] fn a_broken_folder_writes_nothing()                         // sin programs/suma.bin, o computer.aoncir ilegible: error, sin historia, progreso igual
#[test] fn two_deliveries_at_once_get_two_numbers()
#[test] fn the_same_seed_gives_the_same_numbers()
#[test] fn an_episode_of_a_closed_level_is_refused()               // Coordinator::run de inverter con agente nuevo: error
```

- [ ] **Paso 2:** → fallan.
- [ ] **Paso 3:** implementar. Los tests existentes que juegan tareas sin abrir
  niveles los abren con `Progress::update(…, |p| p.open_level = 13)`; el test de
  la partida completa aprueba el 13 entregando la referencia.
- [ ] **Paso 4:** `cargo test --workspace` → PASA.
- [ ] **Paso 5:** commit `feat: entregar una computadora, verificarla y premiarla frente a la referencia`.

### Tarea 8: Protocolo y línea de órdenes

**Archivos:**
- Modificar: `crates/aonix-coord/src/protocol.rs`, `crates/aonix-cli/src/main.rs`, `crates/aonix-cli/examples/client.rs`, `docs/formatos/protocolo.md`, `docs/subsistemas/cli/README.md`
- Test: `crates/aonix/tests/protocol.rs`, `crates/aonix-cli/tests/run.rs`

**Interfaces:**
- Consume: `submit`, `try_problem` (tarea 7), `Session` (partida).
- Produce, en JSON:
  - `{"cmd":"problems"}` → `{"ok":true,"problems":[{"id","level","goal","time_weight","energy_weight","run_ticks","boot_ticks","program_bytes","gates","tests"}]}`
  - `{"cmd":"try","folder","problem","input":[bytes]}` → `{"ok":true,"output":[…],"expected":[…],"time","energy"}`
  - `{"cmd":"submit","agent","folder"}` → `{"ok":true,"version","gates","area_ratio","levels_passed","reward","record","problems":[{"id","level","passed","mean_time","max_time","mean_energy","time_ratio","energy_ratio","failure":{"input","expected","got"}|null}]}`
  - `{"cmd":"game","agent","line"}` → `{"ok":true,"text"}`: la partida de ese agente, para aprobar los niveles de preguntas y los que se teclean (mantiene una `Session` abierta; la cierra al cambiar de agente o al acabar la entrada).
  - `start` rechaza un nivel no abierto. `PROTOCOL` sigue en 1 (solo se añade).
  - CLI: `aonix-cli submit <agente> <carpeta> [--data <carpeta>]`.

- [ ] **Paso 1: Tests que fallan**

```rust
#[test] fn problems_lists_level_13()                       // tres problemas con sus pesos
#[test] fn the_game_answers_through_the_protocol()        // game "tasks" para un agente nuevo: texto con las tareas del nivel 0
#[test] fn a_program_delivers_a_computer_through_the_protocol()
  // nivel 13 abierto con Progress::update; try con la referencia: output == expected;
  // submit: levels_passed [13], reward 30
#[test] fn start_of_a_closed_level_is_refused()
#[test] fn the_binary_takes_a_computer()                    // aonix-cli submit con la referencia: éxito y «reward»
```

- [ ] **Paso 2:** → fallan.
- [ ] **Paso 3:** implementar; ampliar el cliente de ejemplo con `problems`.
- [ ] **Paso 4:** → PASA.
- [ ] **Paso 5:** `protocolo.md` con las órdenes nuevas y un ejemplo de
  intercambio; commit `feat: protocolo para entregar computadoras`.

### Tarea 9: Medir, fijar límites y documentar

**Archivos:**
- Modificar: `crates/aonix/tests/performance_baseline.rs`, `crates/aonix-curriculum/catalog/level-13.toml` y las constantes de la tarea 4 si hace falta, `docs/proyecto/decisiones.md` (D1–D15 como T-70…T-84, y su registro de cambios a la norma), `docs/subsistemas/curriculo/06-sistema-curricular.md`, `12-especificacion-de-tareas.md`, `docs/subsistemas/validador/08-acciones-y-recompensas.md`, `docs/subsistemas/traduccion-ia/16-limites-de-visibilidad.md`, `docs/proyecto/diseno-computadora.md` (estado: aprobado; §10 hecha), `docs/proyecto/progreso.md`, `docs/desarrollo/tests-y-fixtures.md` y los conteos, `handsoff.md`, `README.md`

- [ ] **Paso 1:** añadir a `performance_baseline.rs` (ignorados):
  `reference_computer_speed` (referencia con `suma` de 32 bytes: instantes,
  tiempo real, instantes por segundo) y `reading_a_large_computer` (lectura de
  `acc8::computer(1024)`).
- [ ] **Paso 2:** `cargo test --release -p aonix --test performance_baseline -- --ignored --nocapture --test-threads=1`
  y apuntar las cifras.
- [ ] **Paso 3:** con ellas, ajustar `run_ticks`, `boot_ticks`, el máximo de
  compuertas y de bytes de programa para que verificar un nivel tarde segundos, y
  escribir en el diseño el tamaño de memoria razonable para el nivel 14.
- [ ] **Paso 4:** actualizar la norma y la documentación de la lista de archivos.
- [ ] **Paso 5:** los cuatro comandos en verde; commit `docs: entrega 1 medida y documentada`; push.

---

## Hecho cuando (diseño §10)

- El cliente de ejemplo entrega la referencia por el protocolo y recibe «pasa»,
  sus medidas y 10 por problema (tareas 7 y 8).
- Una computadora que da mal una salida, una que no levanta `done` a tiempo y una
  que devuelve respuestas fijas no pasan (tareas 3, 4 y 7).
- Una versión nueva vuelve a verificar todos los problemas (tarea 7).
- Las mismas entradas dan los mismos números dos veces (tareas 1 y 7).
- Todo documentado y los cuatro comandos en verde (tarea 9).
