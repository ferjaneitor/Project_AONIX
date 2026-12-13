# Diseño — Una computadora desde cero

Estado: **aprobado** (2026-12-12); entrega 1 **hecha** (2026-12-13), plan: [entrega 1](plan-computadora-entrega-1.md). Sustituye, cuando
se implemente, a los niveles 13 en adelante de [06](../subsistemas/curriculo/06-sistema-curricular.md).

En este documento, lo marcado **(usuario)** lo decidió el usuario; lo marcado
**(Claude)** es una propuesta que el usuario no corrigió y puede revisarse.

## 1. Para qué

La pregunta de investigación: **si una IA tuviera que crear un procesador desde
cero y aprenderlo todo desde cero, ¿qué decisiones de arquitectura tomaría?**

Para responderla, AONIX tiene que llevar a la IA desde las compuertas hasta una
computadora como las de hoy (pipeline, predicción, cachés, varios núcleos, hilos,
núcleos potentes y ligeros), decir con certeza en cada paso si lo que hizo está
bien, y medir cómo queda frente a lo que hacemos los humanos.

AONIX no contiene la IA (T-68): es el mundo, los problemas y el juez. La IA vive
en otro proyecto y habla el [protocolo](../formatos/protocolo.md).

## 2. Decisiones

| # | Decisión | Quién |
|---|----------|-------|
| D1 | La IA lo diseña **todo**: instrucciones, procesador, memoria, cargador, compilador, intérprete, sistema operativo y programas. AONIX no fija ningún juego de instrucciones | usuario |
| D2 | **Todo con compuertas**, también registros y RAM. No hay elemento de memoria (T-54 sigue en pie) | usuario |
| D3 | **Cada compuerta tarda 1 unidad de tiempo**; los cables no tardan | usuario |
| D4 | **Una sola computadora** desde el nivel 13: el hardware es el mismo para todos los problemas; cambiarlo crea una versión nueva que tiene que volver a resolver todo | usuario |
| D5 | **Premio o castigo frente a diseños humanos** en tamaño, tiempo y energía | usuario |
| D6 | **Cada problema decide** cuánto le importan el tiempo y la energía; el tamaño cuenta una vez, para la computadora | usuario |
| D7 | Se construye por **rebanadas verticales**: cada entrega es un nivel que funciona de punta a punta | usuario |
| D8 | Los problemas son «entra esto, debe salir esto», con entradas que AONIX genera al verificar | Claude |
| D9 | El programa entra por el puerto de entrada al encender; la IA construye su cargador y su reloj | Claude |
| D10 | Energía = número de veces que cambia de valor la salida de una compuerta | Claude |
| D11 | Las computadoras de referencia humanas son diseños de libro construidos por Claude con compuertas y revisados por el usuario | Claude |
| D12 | Aprobar un nivel es resolverlo todo bien; la comparación con los humanos premia o castiga, no bloquea | Claude |
| D13 | AONIX guarda la historia de las versiones de cada computadora | Claude |
| D14 | La IA entrega su computadora entera como archivo; teclear compuerta a compuerta queda para los niveles 0–12 | Claude |
| D15 | **Los niveles se abren en orden**: no se puede intentar un nivel hasta aprobar el anterior, ni por la partida ni por el protocolo | usuario |

## 3. Objetivos, no objetivos y antiobjetivos

**Objetivos**

- Una IA externa puede entregar una computadora hecha solo de AND, OR y NOT,
  con sus programas, y AONIX dice si resuelve cada problema.
- AONIX mide tamaño, tiempo y energía con la misma física para la IA y para
  las referencias humanas, y premia o castiga la diferencia.
- Cada nivel crea presión (más datos, más cálculo, memoria lenta, trabajo
  concurrente, energía) bajo la que las técnicas modernas **tienen motivo para
  aparecer**, sin dictarlas.
- La historia de versiones deja ver qué cambió la IA, cuándo y qué ganó.

**No objetivos**

- AONIX no define instrucciones, microarquitectura ni lenguaje de la IA.
- No se modelan retardos de cables, consumo estático, temperatura ni efectos
  analógicos.
- No entra ningún modelo ni dependencia de aprendizaje (T-68), ni otro lenguaje
  que Rust (T-69).

**Antiobjetivos** (fracasos aunque todo funcione)

- Que se pueda aprobar memorizando respuestas o leyendo algo interno de AONIX.
- Que las metas empujen a la IA hacia una solución humana concreta.
- Que tamaño, tiempo y energía no estén en tensión: entonces no aparece nada
  moderno y el experimento no dice nada.
- Que la IA vea las computadoras de referencia: serían una respuesta que copiar.

## 4. Restricciones que no cambian

R1 y R2; `GateKind` de tres variantes; el `Circuit` es acíclico y los lazos se
cierran solo con cables de `[temporal]`; determinismo (la misma entrega y la
misma semilla dan el mismo resultado); solo `aonix-verify` dice qué es correcto;
solo Rust; Rust 1.89; Windows; el CI de siempre.

## 5. Enfoques considerados para construirlo

| Enfoque | Qué ofrecía | Por qué no / por qué sí |
|---------|-------------|-------------------------|
| Por capas | Cada pieza completa antes de la siguiente; menos cambios de formato | La física, que es nueva, no se prueba con una computadora real hasta el paso 4 |
| **Rebanada vertical** (elegido, D7) | Una computadora real atraviesa todas las piezas en la primera entrega | Mide pronto si la física y el simulador aguantan; el proyecto de la IA puede empezar tras la entrega 1. Coste: el formato y el protocolo pueden crecer por el camino |

Antes se descartaron: AONIX fija el juego de instrucciones (contradice D1); el
mundo pone la RAM (contradice D2); compuertas instantáneas (el tiempo saldría de
una fórmula nuestra, no del diseño); una máquina por problema (saldrían circuitos
especializados, no un procesador); metas fijas de tiempo (empujan a soluciones
humanas y exigen calibrar).

## 6. La física del mundo

1. **Tiempo discreto.** En cada instante `t+1`, cada compuerta vale la función
   de sus entradas en `t` (retardo de transporte de 1, D3). Un pulso de 1 unidad
   existe y se propaga: los pulsos falsos son reales y el diseño tiene que
   tolerarlos.
2. **Cables de realimentación** (`[temporal]`, salida → entrada) copian su
   valor en el mismo instante: el retardo lo ponen las compuertas. Un lazo sin
   ninguna compuerta se rechaza (no tiene significado).
3. **Encendido.** En `t = 0` todo vale 0: salidas, cables y entradas. Lo que
   haga falta para arrancar en un estado conocido lo diseña la IA.
4. **Tamaño** = número de compuertas (las tres cuestan 1).
5. **Energía** = número de cambios de valor de salidas de compuertas en la
   ventana medida (D10). Un bloque parado no gasta; cortarle el reloj es la forma
   de pararlo.
6. **Calma.** Un circuito está en calma si en un instante no cambia ninguna
   compuerta.

Consecuencias que salen solas, sin reglas nuestras: una memoria grande es lenta
(su decodificador y su árbol de lectura son cadenas largas); un reloj más rápido
que la lógica da resultados erróneos; acortar cadenas (pipeline) deja subir el
reloj; un núcleo pequeño gasta menos por operación.

## 7. Niveles 0–12 con la física nueva

- **0–10** (combinacionales): sin cambios. Para un circuito sin lazos, el valor
  en calma es el de hoy, así que la tabla de verdad sigue siendo el juez.
- **11–12** (latches, flip-flops, registros, memoria): el reloj lo sigue dando la
  tarea. Cada paso de la secuencia se aplica en **dos fases** (Claude): primero
  cambian las entradas de datos y se espera a la calma; después cambia el reloj y
  se espera a la calma. Así no se castiga a un flip-flop correcto por un cambio
  simultáneo de dato y reloj, que en un chip real tampoco se permite. El juez de
  pares de estados sigue valiendo: en calma, el estado son los cables. No llegar
  a la calma dentro del límite es un error.
- Las tres piezas del nivel 13 actual (contador de programa, decodificador,
  acumulador) pasan al **nivel 12**, que queda como «Memoria y piezas de CPU»
  (Claude). El nivel 13 pasa a ser la primera computadora.
- Las soluciones de `solutions_11_13.txt` se vuelven a verificar con la física
  nueva; si alguna falla por carreras, se corrige la solución, no la física.

## 8. La computadora (niveles 13 en adelante)

### 8.1 Interfaz fija

Toda computadora tiene estos puertos (Claude), además de los que use solo para
sus cables de realimentación:

| Puerto | Sentido | Para qué |
|--------|---------|----------|
| `in_data_0` … `in_data_7` | entrada | Byte que entrega el mundo |
| `in_valid` | entrada | El mundo tiene un byte listo |
| `in_ack` | salida | La computadora lo ha tomado |
| `out_data_0` … `out_data_7` | salida | Byte que entrega la computadora |
| `out_valid` | salida | La computadora tiene un byte listo |
| `out_ack` | entrada | El mundo lo ha tomado |
| `done` | salida | Terminado |

Cada sentido usa un saludo de cuatro fases: dato → `valid` a 1 → `ack` a 1 →
`valid` a 0 → `ack` a 0. El mundo reacciona en el instante siguiente. Toda otra
entrada tiene que recibir un cable.

### 8.2 Una ejecución

1. Encendido (`t = 0`, todo a 0).
2. **Arranque:** el mundo envía los bytes del programa de ese problema, en el
   formato que la IA haya inventado. El cargador es parte del hardware.
3. **Problema:** sin pausa, el mundo envía los bytes de la entrada.
4. La computadora devuelve bytes por la salida y levanta `done`.
5. Se compara la secuencia de bytes devuelta con la esperada.

**Ventana medida:** desde que el primer byte del problema está disponible hasta
que sube `done`. Tiempo y energía se miden en ella; el arranque no cuenta, pero
tiene su propio límite. Cada problema fija un límite de tiempo, un tamaño máximo
de programa y un tamaño máximo de computadora (por coste de simulación, no por
pedagogía).

### 8.3 Problemas

Un problema está definido en Rust dentro de AONIX (como hoy las funciones de
referencia): formato de entrada y salida en palabras, un generador de entradas a
partir de una semilla, la función que da la salida esperada, sus casos límite,
sus pesos (tiempo y energía, D6) y sus límites.

**Verificación** (D8): en cada verificación AONIX elige una semilla nueva, que
guarda en su historia pero la IA no conoce, genera las entradas (32 aleatorias
más los casos límite; Claude) y exige que **todas** salgan bien. Si una falla, la
IA recibe esa entrada, lo esperado y lo obtenido: no le sirve para memorizar,
porque la próxima verificación usa otras.

Tiempo y energía de un problema: la **media** sobre sus entradas (Claude); el
máximo se informa aparte.

### 8.4 Versiones e historia

- Una **versión** = una computadora + un programa por problema.
- Se verifica contra **todos** los problemas de todos los niveles de computadora
  hasta el más alto que pretenda (D4). Así el hardware es el mismo para todos y
  cambiarlo obliga a volver a pasarlo todo.
- Solo se puede pretender hasta el nivel abierto del agente (D15). El 13 se abre
  al aprobar del 0 al 12; cada nivel de computadora, al aprobar el anterior. Hoy
  el coordinador apunta intentos de cualquier tarea sin bloquear: eso cambia, y
  `start` rechaza también las tareas de niveles no abiertos.
- AONIX guarda cada versión entera, sin borrar nunca (D13):
  `aonix-data/computers/<agente>/<n>/` con la computadora, los programas, la
  semilla y las medidas. Esa historia es el resultado del experimento.

### 8.5 Premio

Para una versión correcta en todos sus problemas, frente a la referencia humana
del nivel más alto que alcanza (que también resuelve todo lo anterior):

```
por problema p:  10 + recorte(±4, w_t·log2(T_humano/T_ia) + w_e·log2(E_humano/E_ia))
una vez:         recorte(±2, log2(A_humano/A_ia))
```

`w_t + w_e = 1`, según el problema. Ser el doble de rápido que los humanos suma
lo mismo que ser la mitad de rápido resta. Los recortes garantizan la regla de
siempre: un resultado correcto vale al menos 1 y uno incorrecto como mucho 0,5.
Los números exactos son de Claude y pueden ajustarse sin cambiar el diseño.

### 8.6 Referencias humanas

Una por nivel (D11): diseños de libro (máquina de acumulador, de registros,
segmentada, con predicción, con cachés, multinúcleo, heterogénea), generados por
código Rust en este repositorio, con sus programas. Cada una resuelve todos los
problemas hasta su nivel. Su tamaño queda en el catálogo, como hoy `best_gates`;
su tiempo y su energía se miden **con las mismas entradas** que la versión de la
IA en cada verificación (Claude), para que la comparación sea justa. Un test
comprueba que el archivo generado coincide con el guardado y que resuelve su
nivel. **La IA nunca las ve**: solo recibe los cocientes.

### 8.7 Protocolo

Se añaden órdenes al [protocolo](../formatos/protocolo.md); como solo se añade,
`PROTOCOL` sigue en 1.

| Orden | Qué hace |
|-------|----------|
| `problems` | Lista los problemas de computadora: nivel, formato en palabras, pesos, límites, cuántas entradas se prueban |
| `try` | Ejecuta un problema con una entrada elegida por la IA sobre una computadora y un programa, sin contar: salida, tiempo, energía |
| `submit` | Entrega una versión (ruta a una carpeta con `computer.aoncir` y `programs/<problema>.bin`) y devuelve, por problema, si pasó, sus medidas, los cocientes frente a la referencia, el premio y qué nivel alcanza |

Por ruta y no dentro de la línea JSON (Claude): una computadora puede ocupar
megas. AONIX copia la carpeta a su historia antes de verificar.

## 9. Niveles de computadora

Cada uno es una entrega (D7) con sus problemas y su referencia. Los tamaños se
fijan con lo que mida la entrega 1.

| Nivel | Presión | Problemas de ejemplo | Qué tiene motivo para aparecer |
|-------|---------|----------------------|-------------------------------|
| 13 | Existir | Eco, suma de una lista, máximo de una lista | Reloj, arranque, cargador, saludo de E/S |
| 14 | Memoria | Invertir una lista, ordenar, buscar | RAM con compuertas, direcciones |
| 15 | Tiempo | Multiplicar, sumas de control, ordenar más datos | Reloj más rápido, pipeline |
| 16 | Saltos | Búsquedas y análisis de texto con muchas decisiones | Predicción de saltos |
| 17 | Memoria lenta | Datos que solo caben en una memoria grande | Cachés, precarga, predicción de datos |
| 18 | Generalidad | El problema llega como programa en un lenguaje pequeño que define la tarea, revelado al verificar | Intérprete o compilador que corre en su propia máquina |
| 19 | Concurrencia | Varios trabajos independientes con plazo | Varios núcleos, hilos, sincronización |
| 20 | Energía | Un cálculo pesado (pesa el tiempo) junto a trabajo de fondo (pesa la energía) | Núcleos potentes y ligeros, cortar el reloj, sistema operativo |

Más adelante, con la misma idea: interrupciones y dispositivos, ejecución fuera
de orden, coherencia entre muchos núcleos.

Nota honesta sobre el 13: con tres problemas, una máquina con tres «modos»
pasaría. Lo que obliga a un procesador de verdad es el área, que crece con cada
modo, y sobre todo el nivel 18.

## 10. Entrega 1: el nivel 13 de punta a punta

**Entra:**

1. Simulador con la física nueva: retardo de 1, calma, energía.
2. Niveles 11–12 pasados a esa física (dos fases), con las piezas del antiguo 13.
3. Interfaz, ejecución, problemas, verificación con semilla y límites.
4. Nivel 13 con eco, suma y máximo (hasta 32 bytes, con casos límite). Pesos de
   tiempo/energía distintos a propósito, para ejercitar D6 (Claude): eco 0,5/0,5,
   suma 0,7/0,3, máximo 0,3/0,7.
5. Referencia humana 1: máquina de acumulador de 8 bits con unos 32 bytes de
   memoria hecha con compuertas, su oscilador, su arranque y su cargador.
6. Premio frente a la referencia, historia de versiones y las órdenes
   `problems`, `try` y `submit`.
7. Niveles en orden (D15) en el coordinador y en `submit`.
8. Medición: instantes por segundo simulando la referencia, tiempo de lectura
   de una computadora grande; con eso se fijan los tamaños del 14 en adelante.

**Hecho cuando:**

- El cliente de ejemplo entrega la referencia por el protocolo y recibe «pasa»,
  sus medidas y un premio de 10 por problema (empate con los humanos).
- Una computadora que da mal una salida, una que no levanta `done` a tiempo y
  una que devuelve respuestas fijas no pasan.
- Una versión nueva vuelve a verificar todos los problemas.
- Las mismas entradas dan los mismos números dos veces.
- Todo documentado y los cuatro comandos de comprobación en verde.

**No entra:** niveles 14 en adelante, visualizar la computadora en el visor,
varios canales de E/S.

**Hecha** (2026-12-13, rama `computadora-entrega-1`). El cliente de ejemplo
entrega la referencia y recibe 10 por problema (30). Medidas en `--release`:

| Computadora | Compuertas | Leerla | Unidades por segundo |
|-------------|-----------:|-------:|---------------------:|
| Referencia, 32 bytes de memoria | 3 400 | — | 1 300 000 |
| Referencia, 256 bytes | 18 320 | 0,5 s | 315 000 |
| Referencia, 1 KiB | 70 464 | 2,2 s | 54 000 |

Verificar el nivel 13 con la referencia tarda 1,1 s; los límites (T-85) dejan el
peor caso en unos 40 s. Leer una computadora tarda menos que verificarla: el
riesgo de archivos enormes no ha aparecido.

**Memoria para el nivel 14:** 256 bytes. Con ellos la referencia ocupa 18 320
compuertas, cabe en el límite de 20 000 y se simula a 315 000 unidades por
segundo. Con 1 KiB la simulación es seis veces más lenta: haría falta simular
las entradas en paralelo de bits (§11) antes de pedirla.

## 11. Riesgos y qué hacer si aparecen

| Riesgo | Señal | Respuesta |
|--------|-------|-----------|
| La simulación es lenta | La referencia 1 tarda más de unos segundos por problema | Simular las 32 entradas a la vez en paralelo de bits; reducir tamaños |
| Los pulsos falsos hacen imposible una RAM fiable | La referencia 1 no se puede construir sin trucos frágiles | Volver al usuario: filtrar pulsos de 1 unidad (retardo inercial) es una ley distinta |
| Archivos enormes | Leer una computadora tarda más que verificarla | Formato compacto adicional, decidido entonces |
| Una máquina «de modos» gana siempre | Las IA no hacen procesadores | Adelantar el nivel 18 |

## 12. Lo que se deja a quien lo construya

Estructura de módulos y crates (el simulador nuevo va en `aonix-sim`; las
referencias, donde no las vea el código que atiende a la IA); forma exacta de
los JSON; límites numéricos; cómo detectar la calma eficientemente; el diseño
interno de la referencia 1; el formato de los registros de historia; cómo
entrega una persona su computadora desde `aonix-cli` (la misma orden `submit`);
pasar a la física nueva la orden `run` de la partida en los niveles 11–12.

## 13. Cambios a la norma (hechos el 2026-12-13)

[06](../subsistemas/curriculo/06-sistema-curricular.md) (niveles 12 en
adelante), [12](../subsistemas/curriculo/12-especificacion-de-tareas.md) (un tipo
de tarea nuevo: problema de computadora),
[08](../subsistemas/validador/08-acciones-y-recompensas.md) (premio frente a
referencias), [16](../subsistemas/traduccion-ia/16-limites-de-visibilidad.md)
(la IA ve cocientes, nunca las referencias), [temporal](../subsistemas/simulador/temporal.md)
(física nueva) y [decisiones](decisiones.md) (D1–D15 como T-70 en adelante).
