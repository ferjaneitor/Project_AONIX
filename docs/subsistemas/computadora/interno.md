# Computadora — interno

Código: `crates/aonix-verify/src/computer.rs`. Física: [temporal](../simulador/temporal.md).

## Interfaz

| Puerto | Sentido | Para qué |
|--------|---------|----------|
| `in_data_0` … `in_data_7` | entrada | Byte que entrega el mundo (bit 0 el menos significativo) |
| `in_valid` | entrada | El mundo tiene un byte listo |
| `in_ack` | salida | La computadora lo ha tomado |
| `out_data_0` … `out_data_7` | salida | Byte que entrega la computadora |
| `out_valid` | salida | La computadora tiene un byte listo |
| `out_ack` | entrada | El mundo lo ha tomado |
| `done` | salida | Terminado |

Toda otra entrada tiene que recibir un cable de `[temporal]`; las entradas del
mundo no pueden recibirlo.

## Una ejecución (`run`)

`run(computadora, programa, entrada, límites)`:

1. Comprueba compuertas y bytes de programa contra los límites, y la interfaz.
2. Enciende (`Timed`) y pone el primer byte en `in_data`.
3. En cada instante avanza la física y después el mundo mira las salidas y fija
   sus entradas, que valen desde el instante siguiente:
   - **Entrada:** dato colocado → `in_valid = 1` → al ver `in_ack = 1`,
     `in_valid = 0` → al ver `in_ack = 0`, siguiente byte. Primero el programa,
     sin pausa la entrada.
   - **Salida:** al ver `out_valid = 1` apunta `out_data` y pone `out_ack = 1`;
     al ver `out_valid = 0`, `out_ack = 0`. Un byte que se queda en `out_valid`
     cuenta una sola vez.
4. **Ventana:** empieza cuando `in_valid` sube para el primer byte del problema
   (o al terminar el programa si no hay entrada) y acaba al ver `done = 1`.
   `Run { output, time, energy }` mide esa ventana.

| Error | Cuándo |
|-------|--------|
| `Interface` | Falta un puerto, sobra una entrada sin cable o un cable mueve una entrada del mundo |
| `TooManyGates`, `ProgramTooLarge` | Antes de encender |
| `BootTimeout` | El primer byte del problema no se ofreció dentro de `boot_ticks` |
| `DoneDuringBoot` | `done` subió antes |
| `RunTimeout` | Sin `done` en `run_ticks`; lleva la salida hasta ese momento |
| `Temporal` | Un lazo de cables sin compuertas |
