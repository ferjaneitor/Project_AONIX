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

## Problemas (`verify_problem`)

Un `Problem` (en `aonix-verify`) dice cómo se genera una entrada con una
semilla, qué debe salir para cada entrada y qué casos límite se prueban
siempre. Los concretos están en `aonix-curriculum/src/problems.rs` y el
catálogo los nombra con `computer = "<nombre>"`.

`inputs(problema, semilla)` da los casos límite y después 32 entradas
aleatorias. `verify_problem` ejecuta la computadora con su programa en todas y
se detiene en la primera que sale mal: el informe lleva esa entrada, lo esperado
y lo obtenido (los bytes, o el error). Si todas salen bien, da el tiempo medio y
máximo y la energía media.

### Nivel 13

Entrada: `n` (1…32) y `n` bytes.

| Problema | Salida | Pesos tiempo/energía |
|----------|--------|----------------------|
| `eco` | los `n` bytes | 0,5 / 0,5 |
| `suma` | un byte: la suma módulo 256 | 0,7 / 0,3 |
| `maximo` | un byte: el mayor | 0,3 / 0,7 |

Casos límite: un 0, un 255, 32 ceros, 32 veces 255, 0…31 y 31…0.

### Límites, medidos (T-85)

| Límite | Valor | Por qué |
|--------|-------|---------|
| `run_ticks` | 1 000 000 | 25 veces la entrada más lenta de la referencia (`suma` de 32 bytes: 40 062) |
| `boot_ticks` | 500 000 | La referencia carga 254 unidades por byte: 1 024 bytes caben con el doble de margen |
| Bytes de programa | 1 024 | Los de la referencia ocupan 13, 17 y 26 |
| Compuertas | 20 000 | Cabe la referencia con 256 bytes de memoria (18 320) |

Medidas en `--release` (`performance_baseline.rs`, 16 hilos):

| Computadora | Compuertas | Texto | Leerla | Unidades por segundo |
|-------------|-----------:|------:|-------:|---------------------:|
| Referencia, 32 bytes | 3 400 | 613 KB | — | 1 300 000 |
| Referencia, 256 bytes | 18 320 | 3,4 MB | 0,5 s | 315 000 |
| Referencia, 1 KiB | 70 464 | 13 MB | 2,2 s | 54 000 |

Verificar el nivel 13 con la referencia (114 entradas) tarda 1,1 s. El peor caso
es una computadora de 20 000 compuertas que nunca levanta `done`: cada entrada
gasta el arranque y el millón de unidades, unos 5 s, y las 114 en 16 hilos rondan
los 40 s.

En la partida, `play eco` explica que se entrega con `aonix-cli submit`; un
problema de computadora no se teclea.

## Entregar una versión (`Coordinator::submit`)

Código: `crates/aonix-coord/src/computer.rs`. Una **versión** es una carpeta con
`computer.aoncir` y `programs/<problema>.bin`.

1. El nombre del agente tiene que ser `snake_case` y su nivel 13 estar abierto
   (los niveles se abren en orden, D15).
2. Se lee la carpeta entera **antes** de nada: si falta la computadora o algún
   programa, error y no se guarda nada.
3. Semilla secreta (`RandomState` del sistema; `submit_with_seed` la fija para
   los tests).
4. Cada problema de los niveles 13 … abierto se verifica con la versión y con
   la **referencia humana** del nivel más alto, con las mismas entradas.
5. Premio (diseño §8.5): por problema
   `10 + recorte(±4, w_t·log2(T_h/T_ia) + w_e·log2(E_h/E_ia))`; una vez
   `recorte(±2, log2(A_h/A_ia))`. Si algo falla, 0.
6. Se guarda en `<datos>/computers/<agente>/<n>/` (número reservado con
   `create_dir`, así dos entregas a la vez no chocan) con `result.toml`:
   semilla, compuertas, medidas por problema y premio.
7. Los problemas de los niveles **completos** quedan resueltos en el progreso:
   una misma computadora tiene que resolver todo el nivel.

`try_problem(carpeta, problema, entrada)` ejecuta sin contar nada y devuelve la
ejecución y lo esperado.
