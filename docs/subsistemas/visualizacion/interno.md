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
| Salir | `Esc` |

Opciones: `--compare <otro.aoncir>` (antes y después, con lo que desaparece y lo
nuevo marcados), `--input 0101…`, `--screenshot <archivo.png>` (dibuja sin
ventana), `--bench <cuadros>` (mide sin ventana) y `--frames <n>` (abre la
ventana, dibuja `n` cuadros y sale).

**Estilo:** formas clásicas de AND, OR y NOT; paleta distinguible con
daltonismo (Okabe-Ito); el color de una señal dice si vale 1, 0 o no está
evaluada. La geometría se recalcula solo cuando cambia algo; mover la cámara es
una matriz. Con el zoom muy lejano no se dibujan los nombres.

### Lo que la norma pide y no está

Trazar un camino entre una entrada y una salida, reproducir la trayectoria de un
`.aonclg`, guardar disposiciones a mano, enrutado con «puentes» en los cruces y
los modos de memoria y currículo.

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
