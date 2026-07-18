use raylib::prelude::*;

type Color3 = [u8; 3];

const ALIVE: Color3 = [235, 238, 245];
const DEAD: Color3 = [12, 14, 24];

const GRID_W: i32 = 128;
const GRID_H: i32 = 128;
const SCALE: i32 = 6;

/// Framebuffer de baja resolucion: guarda el color de cada celda.
struct Framebuffer {
    width: i32,
    height: i32,
    pixels: Vec<Color3>,
}

impl Framebuffer {
    fn new(width: i32, height: i32) -> Self {
        Framebuffer {
            width,
            height,
            pixels: vec![DEAD; (width * height) as usize],
        }
    }

    /// Indice con wrap toroidal: las orillas se conectan con el lado opuesto.
    fn index(&self, x: i32, y: i32) -> usize {
        let x = x.rem_euclid(self.width);
        let y = y.rem_euclid(self.height);
        (y * self.width + x) as usize
    }

    fn point(&mut self, x: i32, y: i32, color: Color3) {
        let i = self.index(x, y);
        self.pixels[i] = color;
    }

    fn get_color(&self, x: i32, y: i32) -> Color3 {
        self.pixels[self.index(x, y)]
    }

    /// Vuelca el framebuffer a bytes RGBA para subirlos a la textura.
    fn to_rgba(&self, out: &mut [u8]) {
        for (i, [r, g, b]) in self.pixels.iter().enumerate() {
            out[i * 4] = *r;
            out[i * 4 + 1] = *g;
            out[i * 4 + 2] = *b;
            out[i * 4 + 3] = 255;
        }
    }
}

/// Un turno de Conway. Lee el frame anterior y escribe el siguiente con point().
fn render(fb: &mut Framebuffer) {
    let previous = Framebuffer {
        width: fb.width,
        height: fb.height,
        pixels: fb.pixels.clone(),
    };
    let read = |x: i32, y: i32| previous.get_color(x, y) == ALIVE;

    for y in 0..fb.height {
        for x in 0..fb.width {
            let mut neighbors = 0;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if (dx, dy) != (0, 0) && read(x + dx, y + dy) {
                        neighbors += 1;
                    }
                }
            }
            // Las 4 reglas: sobrevive con 2 o 3 vecinos, nace con exactamente 3.
            let alive = matches!((read(x, y), neighbors), (true, 2) | (true, 3) | (false, 3));
            fb.point(x, y, if alive { ALIVE } else { DEAD });
        }
    }
}

// --- Organismos -------------------------------------------------------------

fn place(fb: &mut Framebuffer, x: i32, y: i32, cells: &[(i32, i32)]) {
    for (dx, dy) in cells {
        fb.point(x + dx, y + dy, ALIVE);
    }
}

fn block(fb: &mut Framebuffer, x: i32, y: i32) {
    place(fb, x, y, &[(0, 0), (1, 0), (0, 1), (1, 1)]);
}

fn boat(fb: &mut Framebuffer, x: i32, y: i32) {
    place(fb, x, y, &[(0, 0), (1, 0), (0, 1), (2, 1), (1, 2)]);
}

fn blinker(fb: &mut Framebuffer, x: i32, y: i32) {
    place(fb, x, y, &[(0, 0), (1, 0), (2, 0)]);
}

fn toad(fb: &mut Framebuffer, x: i32, y: i32) {
    place(fb, x, y, &[(1, 0), (2, 0), (3, 0), (0, 1), (1, 1), (2, 1)]);
}

fn beacon(fb: &mut Framebuffer, x: i32, y: i32) {
    place(
        fb,
        x,
        y,
        &[(0, 0), (1, 0), (0, 1), (1, 1), (2, 2), (3, 2), (2, 3), (3, 3)],
    );
}

fn glider(fb: &mut Framebuffer, x: i32, y: i32) {
    place(fb, x, y, &[(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)]);
}

/// Lightweight spaceship: viaja horizontalmente.
fn lwss(fb: &mut Framebuffer, x: i32, y: i32) {
    place(
        fb,
        x,
        y,
        &[
            (1, 0), (4, 0),
            (0, 1),
            (0, 2), (4, 2),
            (0, 3), (1, 3), (2, 3), (3, 3),
        ],
    );
}

/// Middleweight spaceship.
fn mwss(fb: &mut Framebuffer, x: i32, y: i32) {
    place(
        fb,
        x,
        y,
        &[
            (1, 0), (2, 0), (3, 0), (4, 0), (5, 0),
            (0, 1), (5, 1),
            (5, 2),
            (0, 3), (4, 3),
            (2, 4),
        ],
    );
}

/// Pulsar: oscilador de periodo 3, 13x13.
fn pulsar(fb: &mut Framebuffer, x: i32, y: i32) {
    let mut cells = Vec::new();
    for row in [0, 5, 7, 12] {
        for c in [2, 3, 4, 8, 9, 10] {
            cells.push((c, row));
        }
    }
    for col in [0, 5, 7, 12] {
        for r in [2, 3, 4, 8, 9, 10] {
            cells.push((col, r));
        }
    }
    place(fb, x, y, &cells);
}

/// Pentadecathlon: oscilador de periodo 15.
fn pentadecathlon(fb: &mut Framebuffer, x: i32, y: i32) {
    place(
        fb,
        x,
        y,
        &[
            (2, 0), (7, 0),
            (0, 1), (1, 1), (3, 1), (4, 1), (5, 1), (6, 1), (8, 1), (9, 1),
            (2, 2), (7, 2),
        ],
    );
}

/// Gosper glider gun: dispara un glider cada 30 turnos.
fn gosper_glider_gun(fb: &mut Framebuffer, x: i32, y: i32) {
    place(
        fb,
        x,
        y,
        &[
            (0, 4), (0, 5), (1, 4), (1, 5),
            (10, 4), (10, 5), (10, 6),
            (11, 3), (11, 7),
            (12, 2), (12, 8),
            (13, 2), (13, 8),
            (14, 5),
            (15, 3), (15, 7),
            (16, 4), (16, 5), (16, 6),
            (17, 5),
            (20, 2), (20, 3), (20, 4),
            (21, 2), (21, 3), (21, 4),
            (22, 1), (22, 5),
            (24, 0), (24, 1), (24, 5), (24, 6),
            (34, 2), (34, 3), (35, 2), (35, 3),
        ],
    );
}

/// R-pentomino: methuselah, caotico por ~1100 generaciones.
fn r_pentomino(fb: &mut Framebuffer, x: i32, y: i32) {
    place(fb, x, y, &[(1, 0), (2, 0), (0, 1), (1, 1), (1, 2)]);
}

/// Acorn: 7 celdas que explotan durante 5206 generaciones.
fn acorn(fb: &mut Framebuffer, x: i32, y: i32) {
    place(
        fb,
        x,
        y,
        &[(1, 0), (3, 1), (0, 2), (1, 2), (4, 2), (5, 2), (6, 2)],
    );
}

/// Diehard: desaparece por completo tras 130 generaciones.
fn diehard(fb: &mut Framebuffer, x: i32, y: i32) {
    place(
        fb,
        x,
        y,
        &[(6, 0), (0, 1), (1, 1), (1, 2), (5, 2), (6, 2), (7, 2)],
    );
}

/// Patron inicial: organismos repartidos por todo el framebuffer.
fn initial_pattern(fb: &mut Framebuffer) {
    for p in fb.pixels.iter_mut() {
        *p = DEAD;
    }

    gosper_glider_gun(fb, 4, 3);
    gosper_glider_gun(fb, 70, 90);

    pulsar(fb, 90, 6);
    pulsar(fb, 8, 60);
    pentadecathlon(fb, 55, 40);
    pentadecathlon(fb, 100, 55);

    lwss(fb, 5, 100);
    lwss(fb, 30, 112);
    mwss(fb, 95, 118);

    for i in 0..4 {
        glider(fb, 45 + i * 9, 70 + i * 5);
    }

    acorn(fb, 60, 20);
    r_pentomino(fb, 30, 45);
    diehard(fb, 105, 35);

    blinker(fb, 20, 25);
    toad(fb, 24, 90);
    beacon(fb, 78, 62);
    block(fb, 118, 78);
    boat(fb, 12, 80);
}

fn main() {
    let mut fb = Framebuffer::new(GRID_W, GRID_H);
    initial_pattern(&mut fb);

    let (mut rl, thread) = raylib::init()
        .size(GRID_W * SCALE, GRID_H * SCALE)
        .title("Lab2 - Conway's Game of Life")
        .build();
    rl.set_target_fps(12);

    let image = Image::gen_image_color(GRID_W, GRID_H, Color::BLACK);
    let mut texture = rl
        .load_texture_from_image(&thread, &image)
        .expect("no se pudo cargar la textura");

    let mut rgba = vec![0u8; (GRID_W * GRID_H * 4) as usize];
    let mut paused = false;

    while !rl.window_should_close() {
        if rl.is_key_pressed(KeyboardKey::KEY_SPACE) {
            paused = !paused;
        }
        if rl.is_key_pressed(KeyboardKey::KEY_R) {
            initial_pattern(&mut fb);
        }
        if !paused {
            render(&mut fb);
        }

        fb.to_rgba(&mut rgba);
        texture
            .update_texture(&rgba)
            .expect("no se pudo actualizar la textura");

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);
        d.draw_texture_ex(&texture, Vector2::zero(), 0.0, SCALE as f32, Color::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alive_cells(fb: &Framebuffer) -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        for y in 0..fb.height {
            for x in 0..fb.width {
                if fb.get_color(x, y) == ALIVE {
                    out.push((x, y));
                }
            }
        }
        out
    }

    #[test]
    fn blinker_oscila_con_periodo_2() {
        let mut fb = Framebuffer::new(16, 16);
        blinker(&mut fb, 5, 5);
        let start = alive_cells(&fb);

        render(&mut fb);
        assert_eq!(alive_cells(&fb), vec![(6, 4), (6, 5), (6, 6)]);

        render(&mut fb);
        assert_eq!(alive_cells(&fb), start);
    }

    #[test]
    fn block_es_estable() {
        let mut fb = Framebuffer::new(16, 16);
        block(&mut fb, 3, 3);
        let start = alive_cells(&fb);
        render(&mut fb);
        assert_eq!(alive_cells(&fb), start);
    }

    #[test]
    fn glider_da_la_vuelta_por_la_orilla() {
        // Wrap toroidal: el glider no muere en la orilla, reaparece del otro lado.
        let mut fb = Framebuffer::new(8, 8);
        glider(&mut fb, 6, 6);
        for _ in 0..32 {
            render(&mut fb);
        }
        assert_eq!(alive_cells(&fb).len(), 5);
    }
}
