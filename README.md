# Lab2 — Conway's Game of Life

Game of Life renderizado en tiempo real sobre un framebuffer de 128x128,
escalado 6x a una ventana de 768x768. Solo se usan `point()` y `get_color()`
para leer y escribir celdas.

![demo](public/demo.gif)

## Correr

```bash
cargo run --release
```

- `Espacio` — pausa / continua
- `R` — reinicia el patron inicial

## Implementacion

- **Framebuffer** de baja resolucion (`GRID_W` x `GRID_H`) con colores por celda.
  Viva = blanco, muerta = negro. `get_color()` es la unica forma de leer el estado.
- **Orillas toroidales**: `rem_euclid` en el indice, asi que lo que sale por un
  lado entra por el opuesto. Los gliders dan la vuelta a la pantalla.
- **`render()`** copia el frame anterior, cuenta los 8 vecinos y aplica las 4
  reglas en una sola linea:

  ```rust
  let alive = matches!((read(x, y), neighbors), (true, 2) | (true, 3) | (false, 3));
  ```

- El framebuffer se sube como textura RGBA una vez por frame, a 12 FPS.

## Organismos

Cada organismo es una funcion que pinta sus celdas en un offset dado:

| Tipo | Organismos |
|------|-----------|
| Still lifes | `block`, `boat` |
| Osciladores | `blinker`, `toad`, `beacon`, `pulsar` (p3), `pentadecathlon` (p15) |
| Spaceships | `glider`, `lwss`, `mwss` |
| Guns | `gosper_glider_gun` (x2) |
| Methuselahs | `r_pentomino`, `acorn`, `diehard` |

## Tests

```bash
cargo test
```

Verifica que el blinker oscila con periodo 2, que el block es estable y que un
glider sobrevive al cruzar la orilla.
