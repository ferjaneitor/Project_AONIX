# Currículo — interno

**Diseño aprobado e implementado el 2026-12-11.** La norma está en [06](06-sistema-curricular.md),
[12](12-especificacion-de-tareas.md) y [20](20-catalogo-tareas-0-5.md); aquí se
fija cómo se implementa la Fase 7.

## Para qué

Que una persona recorra los niveles (0–13, 71 tareas; 0–5 desde la Fase 7) por la CLI: propone
acciones, recibe respuesta, y su progreso queda guardado. Es el criterio de
aceptación de la Fase 7 y la base del coordinador (Fase 9).

**Fuera de alcance:** explicaciones (Fase 8), registro `.aonclg` y hash de tarea
(Fase 11), límites de pasos y de tiempo, estabilidad por semillas (con tablas
completas no hay azar), diversidad y repaso de niveles anteriores (criterios
complementarios de [06](06-sistema-curricular.md)).

## Enfoques considerados

| Catálogo | A favor | En contra |
|----------|---------|-----------|
| **Archivos TOML incluidos en el programa** (elegido) | Se revisan como la norma; [12](12-especificacion-de-tareas.md) ya pide archivos tipados | Cambiar una tarea requiere recompilar |
| Escrito en Rust | Algo menos de código | El catálogo queda mezclado con la lógica |

## Piezas

Crate nuevo `aonix-curriculum` (capa 10):

| Módulo | Qué hace |
|--------|----------|
| `catalog` | Lee y valida los niveles y tareas; un campo desconocido los invalida |
| `progress` | Progreso por agente y condiciones de avance |
| `episode` | Un intento de construcción: órdenes → acciones → juicio |
| `quiz` | Las cuatro tareas del nivel 0 |
| `session` | La partida completa: una línea de texto entra, una respuesta sale |

```rust
let mut session = Session::open(data, "agente")?;
let reply = session.handle("play inverter")?;   // Reply { text, quit }
session.close()?;                                // fin de la entrada
```

El validador gana `Display for BuildState` para que `show` enseñe el circuito a
medias.

`aonix-cli play <agente> [--data <carpeta>]` solo lee líneas y las pasa a la
sesión; toda la lógica queda en la biblioteca y se prueba sin terminal.

## Catálogo

`crates/aonix-curriculum/catalog/level-N.toml`, incluidos con `include_str!`.

```toml
[level]
id = 2
name = "Lógica de dos entradas"
version = "1.0.0"
required = 15              # tareas dominadas para superar el nivel
max_invalid_percent = 15
gate_factor_percent = 100  # compuertas admitidas sobre el mínimo conocido

[[task]]
id = "func2_6"
name = "comportamiento XOR"
inputs = [{ name = "a", tag = "data_bit" }, { name = "b", tag = "data_bit" }]
outputs = [{ name = "y", tag = "data_bit" }]
truth = { y = "0110" }
best_gates = 4
```

**Tabla de verdad:** una cadena por salida, de 2ⁿ caracteres. Las filas van en
orden binario con la **primera entrada como bit más significativo** (la tabla
de toda la vida: 00, 01, 10, 11). En el nivel 2, la cadena de `func2_n` es `n`
en binario.

Las entradas de un bus llevan `group` y `bit` (posición, 0 = menos
significativo); la tarea declara `groups = [{ id, kind }]`.

Todas las tareas de los niveles 1–5 tienen 6 entradas o menos, así que la tabla
completa cubre las suites, propiedades, comprobaciones semánticas y modelos de
referencia que nombra [20](20-catalogo-tareas-0-5.md): no se implementan aparte.

## Cómo se juega

Menú:

```
tasks            niveles y tareas con su estado
play <tarea>     empezar una tarea de un nivel abierto
status           qué falta para superar cada nivel
help, quit
```

Construyendo (una línea, una acción del validador):

```
signal <id>
and <compuerta> <salida> <entrada1> <entrada2>
or  <compuerta> <salida> <entrada1> <entrada2>
not <compuerta> <salida> <entrada>
out <puerto> <fuente>
del-gate <compuerta>
del-signal <señal>
spec <bits>      la salida que pide la tarea para una entrada
show             el circuito parcial
test <bits>      simula; exige todas las salidas conectadas
why <bits>       por qué cada salida vale eso (capa 11)
stop             terminar y verificar
quit             abandonar
```

Al empezar se muestra la interfaz y la tabla que hay que cumplir. Nunca se
muestra la versión oficial de la memoria.

## Juicio de un intento (`stop`)

1. Si el circuito está incompleto, se avisa y el intento **sigue abierto**.
2. El verificador compara las 2ⁿ entradas. Si falla, muestra hasta 5 casos y el
   intento se cierra.
3. Con señales muertas no cuenta como resuelta: el intento sigue abierto hasta
   que se borren.
4. Desde el nivel 2 la solución se ofrece a la memoria
   (`<carpeta>/memory`, clave = id de la tarea). Si la memoria da un error, la
   tarea no se apunta como resuelta y el intento sigue abierto.
5. Se guarda el progreso.

**Resuelta** = el verificador pasa. **Dominada** = resuelta y con
`compuertas ≤ ⌊mínimo × factor⌋`. Una resuelta que no llega se puede repetir
para mejorarla: se conserva la mejor.

## Avance

El nivel `N+1` se abre cuando `N` cumple todo, y la partida lo avisa; una vez
abierto no se cierra.

| Nivel | Dominadas | Inválidas | Factor | Extra |
|-------|-----------|-----------|--------|-------|
| 0 | 4 de 4 | — | — | — |
| 1 | 4 de 4 | ≤ 20 % | 100 % | — |
| 2 | 15 de 16 | ≤ 15 % | 100 % | — |
| 3 | 6 de 6 | ≤ 15 % | 120 % | — |
| 4 | 5 de 5 | ≤ 15 % | — | 3 soluciones comparten una señal entre salidas |
| 5 | 6 de 6 | ≤ 12 % | 130 % | (la promoción va incluida: toda solución se ofrece a la memoria) |

- "90 %" se redondea hacia arriba (6 de 6 y 5 de 5). El nivel 2 usa el "15 o
  16" del catálogo.
- **Inválidas** = acciones rechazadas por el validador sobre las propuestas, por
  nivel y acumuladas, incluidos los intentos abandonados. Pedir `xor`, `nand`…
  se cuenta aparte y no entra en la tasa. Una línea mal escrita no es una
  acción.

## Nivel 0

No se construye: se responde. Los circuitos didácticos están en
`catalog/didactic/`; el jugador ve sus secciones de circuito, sin la cabecera.
Ninguno resuelve una tarea de los niveles 3–5.

| Tarea | Qué pide |
|-------|----------|
| `world_identify_gate_types` | `answer and or not` |
| `world_read_truth_table` | la tabla de un circuito de 1 entrada y otra de uno de 2: `answer <bits>` |
| `world_simulate_single_input` | 4 entradas distintas de un circuito de 2: `predict <entradas> <salidas>` |
| `world_identify_signal_types` | cada nombre de 3 circuitos: `answer input|output|signal` |

`test <bits>` está disponible cuando hay un circuito delante. Una respuesta
equivocada cierra el intento; se puede repetir. Una errata (bits de más o de
menos, una palabra que no es `input`, `output` ni `signal`) no es una respuesta:
se vuelve a preguntar.

## Progreso

`<carpeta>/progress/<agente>.toml`, escrito con temporal y `rename`. El nombre
del agente es `snake_case` (es un nombre de archivo). Un archivo ilegible es un
error: no se sobrescribe. Sin bloqueo: un jugador por agente.

## Contradicciones de la norma resueltas

| Norma | Problema | Resolución |
|-------|----------|------------|
| [20](20-catalogo-tareas-0-5.md), nivel 1: solo `create_gate_NOT` | `constant_zero` y `constant_one` necesitan AND y OR | El nivel 1 permite AND, OR y NOT |
| [20](20-catalogo-tareas-0-5.md), nivel 2: "≥ 95 % (15 o 16)" | 15 de 16 es 93,75 % | Se supera con 15 |

## Mínimos de compuertas

`best_gates` es el mínimo comprobado por búsqueda exhaustiva en las funciones de
una salida de hasta 3 entradas (`parity_3`: 8, por el teorema de Red'kin,
`4(n−1)`). En multiplexores, sumador, comparadores y decodificadores es **la
mejor solución conocida**: si alguien la mejora, se baja el número. El nivel 4
no usa factor.

## Cómo se prueba

`crates/aonix/tests/curriculum.rs` resuelve las 41 tareas con las mismas órdenes
que teclea una persona, con `best_gates` compuertas cada una, y supera los seis
niveles: si una tabla del catálogo está mal o una tarea no es resoluble, falla.
`crates/aonix-cli/tests/play.rs` juega por `stdin`.

## Niveles 11–13 (Fase 13)

Tareas secuenciales: ver [temporalidad](../simulador/temporal.md).

## Niveles 6–10 (Fase 12)

| Nivel | Tareas | Para superarlo | Inválidas |
|-------|--------|----------------|-----------|
| 6 Buses | multiplexor, selector y demultiplexor de buses de 4 bits | 3 de 3 | ≤ 12 % |
| 7 Aritmética pequeña | sumador completo, sumador, restador y comparador de 2 bits | 4 de 4 | ≤ 12 % |
| 8 Aritmética ampliada | sumadores de 4, 8, 16 y 32 bits; restadores y comparadores de 4 y 8 | 8 de 8 | ≤ 12 % |
| 9 Flags | cero; flags de suma y de resta de 4 bits | 3 de 3 | ≤ 10 % |
| 10 ALU mínima | decodificador de operación y ALU de 4 bits | 2 de 2 y una señal compartida | ≤ 10 % |

**Referencias por nombre.** Una tabla de 33 o 65 entradas no se puede escribir.
Esas tareas declaran `reference = "add"`, `width = 16`: una función de Rust de
un conjunto cerrado (`reference.rs`). Puertos de un bus: `a0`, `a1`…, el 0 es el
bit menos significativo.

**Cómo se comprueban.** Hasta 20 entradas, todas (como siempre). Por encima,
casos límite y 20 000 vectores con semilla fija: la partida lo dice
(«checked on sampled inputs») y la solución **no entra en la memoria canónica**,
que exige haber comprobado todo.

**Qué ve el jugador.** Con más de 6 entradas no se imprime la tabla: se da la
definición en texto y `spec <bits>` responde la salida esperada.

**ALU.** `op` (3 bits): 0 AND, 1 OR, 2 NOT a, 3 suma, 4 resta; 5–7 dan cero.
`carry_flag` es el acarreo de la suma o el préstamo de la resta; los flags de
acarreo y desbordamiento valen 0 en las operaciones lógicas.

Los niveles 7 en adelante piden explicación del circuito: el traductor humano
la genera para cualquier circuito, así que se cumple siempre.

