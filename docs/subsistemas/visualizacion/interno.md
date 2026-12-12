# Visualización — interno

Fase 11. Norma: [09](09-visualizacion-vulkan.md), sección «Modelo visual 2D
formal». Diseñado el 2026-12-12.

## Dos consumidores del mismo modelo

| | Para qué |
|---|----------|
| Visor **Vulkan** (`aonix-viewer`) | La visualización que pide la norma: ventana interactiva |
| Página HTML + SVG (`aonix-cli view`) | Compartir un circuito sin instalar nada |

`wgpu` con solo el backend **Vulkan** y `winit` para la ventana (P-01, decidido
el 2026-12-12). `aonix-viewer` es un crate aparte para que nada más dependa de
ellos.

## Visor Vulkan

| Pieza | Dónde | Qué hace |
|-------|-------|----------|
| Escena | `aonix-vis::scene` | El modelo y su estado → triángulos con color, en el orden de capas de la norma (aristas, nodos, decoraciones, simulación, comparación, selección, panel) |
| Letra | `aonix-vis::font` | Mapa de bits de 5×7: la GPU no sabe escribir y no hace falta otra dependencia |
| Interacción | `aonix-vis::interaction` | Cámara, qué hay bajo el cursor, cambiar una entrada, cono, animación |
| GPU | `aonix-viewer` | Un *pipeline* de triángulos, la ventana y la captura a PNG |

Todo lo que decide qué se ve está en `aonix-vis` y **se prueba sin GPU**; el
crate del visor solo sube vértices y traduce eventos.

```powershell
cargo run --release -q -p aonix-viewer -- crates/aonix-viewer/demo/four_bit_full_adder.aoncir
```

| Acción | Cómo |
|--------|------|
| Acercar / desplazar | rueda / arrastrar |
| Encuadrar | `F` |
| Cambiar una entrada | clic en ella, o su número (`1`…`9`) |
| Animar la propagación | espacio |
| Cono de una salida | clic en la salida |
| Detalle de un nodo | clic en él (barra inferior) |
| Caminos desde una entrada | clic derecho en ella: lo que alcanza; con el cono de una salida, solo lo que hay entre las dos |
| Reproducir un intento | abrir su `.aonclg`; flechas izquierda y derecha |
| Salir | `Esc` |

Opciones: `--compare <otro.aoncir>` (antes y después, con lo que desaparece y lo
nuevo marcados), `--input 0101…`, `--screenshot <archivo.png>` (dibuja sin
ventana), `--step <n>` (registro: líneas ya reproducidas), `--bench <cuadros>` (mide sin ventana) y `--frames <n>` (abre la
ventana, dibuja `n` cuadros y sale).

**Estilo:** formas clásicas de AND, OR y NOT; paleta distinguible con
daltonismo (Okabe-Ito); el color de una señal dice si vale 1, 0 o no está
evaluada. La geometría se recalcula solo cuando cambia algo; mover la cámara es
una matriz. Con el zoom muy lejano no se dibujan los nombres.

### Criterios de aceptación, comprobados el 2026-12-12

| Criterio ([hoja de ruta](../../proyecto/11-roadmap.md)) | Resultado |
|----------|-----------|
| Abrir un `four_bit_full_adder.aoncir` y navegarlo | Probado con ratón y teclado: rueda, arrastre, `F`, clic y teclas |
| Animar una entrada | Las columnas se iluminan en orden |
| 60 FPS con 10³ nodos | 1 202 nodos a 1920×1080: 0,39 ms por cuadro (0,35 acercado con nombres) sin ventana; cambiar de estado, 12–18 ms |

Medido con `--bench` en una RTX 4050 portátil; en otra GPU serán otras cifras.
En la ventana, con sincronización vertical, salieron 54 por segundo en una
pantalla de 60 Hz; sin ella, 1 105: el ritmo lo pone la pantalla.

### Cables

Un cable entre columnas vecinas gira en el hueco entre ellas. Uno más largo baja
por la franja libre bajo su fila: cruzar una compuerta se leería como una
conexión que no existe (hay un test).

### Caminos y reproducción

Lo iluminado es la **intersección** de las restricciones activas: el cono de la
salida elegida, lo que alcanza la entrada marcada y, en un registro, lo que ya
existe.

Un registro se reproduce sobre el circuito **con el que terminó**: cada
compuerta y cada salida aparecen con la línea que las creó. Lo borrado por el
camino no se dibuja, y un intento que nunca completó un circuito no se puede
abrir. La barra muestra la línea y si se rechazó.

### Lo que la norma pide y no está

Guardar disposiciones a mano, enrutado con «puentes» en los cruces y los modos
de memoria y currículo.

## Piezas (`aonix-vis`)

| Función | Qué da |
|---------|--------|
| `layout(circuit)` | `VisualModel`: un nodo por compuerta y por puerto, una arista ortogonal por conexión, columnas por profundidad |
| `VisualModel::cone(salida)` | Nodos de los que depende una salida |
| `values(circuit, entrada)` | El valor de cada nodo, calculado por el simulador |
| `svg(modelo)` | El dibujo: formas clásicas de AND, OR y NOT; camino crítico y señales muertas marcados |
| `page(título, circuito)` | La página interactiva |
| `comparison_page(título, viejo, nuevo)` | Los dos circuitos, con las compuertas que desaparecen y las nuevas |

## Disposición

Determinista: la columna es la profundidad lógica; dentro de una columna, el
orden es el promedio de las posiciones de lo que alimenta cada nodo, y los
empates se rompen por nombre. Las salidas van en la última columna.

## El visor no calcula

La página **no simula**: lleva ya calculados por `aonix-sim` los valores de cada
nodo para cada entrada (hasta 10 entradas; con más, para las entradas todo-cero,
todo-uno, un solo uno y un solo cero). En el navegador solo se mira: elegir la
entrada, animar por niveles, resaltar un cono, acercar y desplazar.

## La página HTML

```powershell
cargo run -q -p aonix-cli -- view crates/aonix/tests/data/one_bit_full_adder.aoncir sumador.html
```
