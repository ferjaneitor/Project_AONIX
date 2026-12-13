# Temporalidad — diseño (Fase 13)

Norma: [03 §2](../../formatos/aoncir/03-especificacion.md) (ciclos solo con la
rotura documentada), [06](../curriculo/06-sistema-curricular.md) niveles 11–13,
[24](../../formatos/aoncir/24-etiquetas-semanticas.md) §categoría 5. Diseñado el
2026-12-12.

## La idea

El circuito **sigue siendo un grafo sin ciclos** de AND, OR y NOT. Lo que cierra
un lazo es un **cable declarado** de un puerto de salida a un puerto de entrada:

```toml
[temporal]
feedback = [{ from = "q", to = "q_previous" }]
```

No hay ningún elemento de memoria: ni registro ni flip-flop primitivo. El latch
y el flip-flop **salen de las compuertas** y del cable, que es lo que pide R2.
`clock` es una entrada más, que la secuencia sube y baja.

## Física con retardo (`Timed`)

Desde la [entrega 1](../../proyecto/plan-computadora-entrega-1.md) de la
computadora el tiempo es real ([diseño §6](../../proyecto/diseno-computadora.md)):

1. **Tiempo discreto.** En el instante `t+1` cada compuerta vale la función de
   sus entradas en `t`. Un pulso de 1 unidad existe y se propaga: `x AND NOT x`
   vale 1 durante un instante cuando `x` sube.
2. **Cables** (`[temporal]`) copian su puerto de salida a su entrada en el mismo
   instante; el retardo lo ponen las compuertas. Un lazo de cables que no pasa
   por ninguna compuerta se rechaza (`LoopWithoutGate`).
3. **Encendido.** En `t = 0` todo vale 0 y todas las compuertas miran sus
   entradas en el primer instante.
4. **Tamaño** = compuertas.
5. **Energía** = cambios de valor de salidas de compuertas.
6. **Calma**: no queda ninguna compuerta por mirar.

| Función | Qué hace |
|---------|----------|
| `Timed::new(circuito, cables)` | Enciende |
| `set_input(i, v)` | Pone una entrada externa (las movidas por cables no se tocan) |
| `tick()` | Avanza 1 unidad; devuelve cuántas compuertas cambiaron |
| `settle(límite)` | Avanza hasta la calma; error si no llega |
| `recompute()` | Pone cada compuerta en su valor de calma sin que pase el tiempo |
| `time()`, `energy()` | Unidades y cambios desde el encendido |

Solo se vuelve a mirar lo que leen las señales que cambiaron, así que una
memoria grande parada no cuesta nada.

## Un paso de simulación

1. Se aplican las entradas externas (las que no reciben cable).
2. Se evalúa el circuito y cada cable copia su salida a su entrada, **en el
   orden declarado**, hasta que nada cambia.
3. Si no se estabiliza en `2·cables + 4` vueltas, es un error («does not
   settle»): un oscilador no tiene valor.

El estado empieza con todos los cables a 0. No se modelan retardos, así que no
hay *glitches*.

## Verificación temporal: todas las secuencias

La referencia es una máquina de estados en Rust. El verificador recorre en
anchura los pares (estado del circuito, estado de la referencia) alcanzables
desde el inicio, con **todas** las entradas en cada uno. Si recorre todos, ha
demostrado que se comportan igual para **cualquier secuencia**, no para unas
pruebas. Si falla, el primer contraejemplo es el más corto y se enseña.

- Una combinación que la definición prohíbe (S = R = 1 en el latch SR) no se
  prueba.
- Solo se comparan las salidas observables; un cable de estado interno puede
  codificarse como quiera quien diseña.
- Límite: 100 000 pares. Si se alcanza, el resultado lo dice (no exhaustivo) y
  no cuenta como resuelto.

## Niveles

| Nivel | Tareas | Superarlo |
|-------|--------|-----------|
| 11 Estado y reloj | latch SR, latch D, flip-flop D, flip-flop D con reset | 4 de 4 |
| 12 Memoria | registro de 4 bits, banco de 2 registros, memoria de 4×1 | 3 de 3 |
| 13 CPU mínima | contador de programa, decodificador de instrucciones, acumulador | 3 de 3 |

Inválidas ≤ 10 % en los tres.

Órdenes nuevas en la partida: `run <bits> <bits> …` ejecuta el circuito desde el
inicio con esas entradas externas, y `spec <bits> <bits> …` responde lo que debe
salir.

## CPU mínima de ejemplo

`crates/aonix/tests/data/temporal/minimal_cpu.aoncir`: contador de programa de 2 bits, un
programa fijo de cuatro instrucciones, decodificador y acumulador de 4 bits. Un
test ejecuta el programa ciclo a ciclo.

## Fuera de alcance

Varios relojes y promoción a memoria canónica de circuitos secuenciales (la
memoria compara funciones combinacionales). Los agentes y el coordinador sí
juegan las tareas temporales: ver
[traducción para IA](../traduccion-ia/interno.md).
