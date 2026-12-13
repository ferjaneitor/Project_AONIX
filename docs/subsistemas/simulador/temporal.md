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

## Un paso de simulación (`Sequential`)

`Sequential` usa la física de arriba. Al crearse, enciende el circuito y espera
la calma. Cada paso aplica sus entradas en **dos fases**, cada una hasta la
calma:

1. Todas las entradas externas salvo las etiquetadas `clock` o `enable`.
2. Las etiquetadas `clock` o `enable`.

Así el dato está en su sitio antes de que se mueva lo que lo guarda, como exige
un chip real; un cambio simultáneo de dato y reloj sería una carrera. Si no se
llega a la calma en `4·nodos + 64` unidades, es un error («does not settle»).

El **estado** son los valores de las entradas movidas por cables **y** los de
las externas: con retardo, lo que pase en el siguiente paso depende también del
reloj anterior.

El recorrido de todas las secuencias usa un estado más pequeño
(`core_state`): los cables y las entradas `clock`/`enable`. Los datos del paso
anterior no cuentan porque se reemplazan mientras el reloj está quieto, y un
latch cerrado no lee su dato; contarlos multiplicaría los pares por 2^entradas.

Las máquinas de referencia siguen la misma regla: recuerdan el reloj (o el
`enable`) del paso anterior. Un flip-flop toma el dato nuevo si el reloj sube en
ese paso; un latch D toma el dato nuevo si su `enable` estaba o está activo.

**Pulsos falsos.** Un multiplexor de latch `a·s + b·¬s` produce un pulso falso
cuando `s` cambia, y en el lazo del latch ese pulso puede quedarse oscilando.
Las soluciones de referencia llevan el término de consenso `a·b`, que mantiene
la salida mientras `s` cambia.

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
| 12 Memoria y piezas de CPU | registro de 4 bits, banco de 2 registros, memoria de 4×1, contador de programa, decodificador de instrucciones, acumulador | 6 de 6 |
| 13 Una computadora | ver [computadora](../computadora/README.md) | — |

Inválidas ≤ 10 % en el 11 y el 12.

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
