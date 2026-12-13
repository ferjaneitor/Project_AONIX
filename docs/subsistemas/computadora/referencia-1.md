# Referencia humana 1: `acc8`

La computadora con la que se compara a la IA en el nivel 13. Es una máquina de
acumulador de 8 bits, como la de un libro de arquitectura, construida solo con
AND, OR y NOT por `crates/aonix-reference/src/acc8.rs`. La IA **nunca la ve**:
recibe solo cuánto mejor o peor queda frente a ella.

Archivos: `crates/aonix-curriculum/reference/level-13/` (`computer.aoncir` y
`programs/*.bin`). Se regeneran con
`cargo test -p aonix-reference --test acc8 -- --ignored`, y un test comprueba
que lo guardado coincide con lo generado.

## Juego de instrucciones

Memoria única de 32 bytes para programa y datos. Registros: acumulador `A` (8
bits), `F` (acarreo o préstamo), contador de programa (5 bits). Instrucción de
un byte: `código[7:5] dirección[4:0]`.

| Código | Instrucción | Efecto |
|--------|-------------|--------|
| 0 | `LDA d` | `A ← M[d]` |
| 1 | `STA d` | `M[d] ← A` |
| 2 | `ADD d` | `A ← A + M[d]`, `F` = acarreo |
| 3 | `SUB d` | `A ← A − M[d]`, `F` = préstamo |
| 4 | `JMP d` | salta a `d` |
| 5 | `JZ d` | salta si `A = 0` |
| 6 | `JC d` | salta si `F = 1` |
| 7 | `IO` | `d` = 0 `IN` (`A ←` byte de entrada), 1 `OUT` (saca `A`), 2 `HALT` (sube `done`) |

**Arranque:** el primer byte es la longitud `L` (≤ 32) y los `L` siguientes se
guardan desde la dirección 0. Después ejecuta desde 0.

Los programas (`programs.rs`) están escritos como valores de Rust, no como
ensamblador: eco (12 bytes), suma (16) y máximo (25).

## Cómo está hecha

| Parte | Cómo |
|-------|------|
| Reloj | Anillo de una NOT y 31 compuertas que copian: cambia cada 32 unidades |
| Flip-flops | Maestro-esclavo de latches con término de consenso |
| Memoria | 32 × 8 latches; se escribe solo con el reloj bajo, cuando dirección y dato están quietos |
| Control | 13 estados codificados en 4 flip-flops; un ciclo de reloj por estado |
| Entrada y salida | Las señales que ve el mundo salen directamente de flip-flops: nunca parpadean |

El periodo de 64 unidades cubre el camino más lento entre flip-flops: unas 50
compuertas a través de la memoria, el sumador y la carga de un registro.

## Medidas (2026-12-12)

| | |
|---|---|
| Compuertas | 3 416 |
| `suma` de 32 bytes | 40 062 unidades, 545 247 cambios de compuerta |
