
pub const DISPLAY_WIDTH: usize = 64;
pub const DISPLAY_HEIGHT: usize = 32;

pub struct Display {
    pixels: [[bool; DISPLAY_WIDTH]; DISPLAY_HEIGHT],
    on_color: u32,
    off_color: u32,
}

impl Display {
    pub fn new() -> Self {
        Display {
            pixels: [[false; DISPLAY_WIDTH]; DISPLAY_HEIGHT],
            on_color: 0xFFFFFF,
            off_color: 0x000000,
        }
    }

    fn color_at(&self, x: usize, y: usize) -> u32 {
        if self.pixels[y][x] {
            self.on_color
        } else {
            self.off_color
        }
    }

    // 00E0
    pub fn clear(&mut self) {
        self.pixels = [[false; DISPLAY_WIDTH]; DISPLAY_HEIGHT];
    }

    // DXYN: XOR the sprite onto the screen. The start position wraps,
    // but the sprite itself is clipped at the edges.
    // Returns true if any lit pixel was turned off (collision -> VF).
    pub fn draw_sprite(&mut self, x: u8, y: u8, sprite: &[u8]) -> bool {
        let x0 = x as usize % DISPLAY_WIDTH;
        let y0 = y as usize % DISPLAY_HEIGHT;
        let mut collision = false;

        for (row, byte) in sprite.iter().enumerate() {
            let py = y0 + row;
            if py >= DISPLAY_HEIGHT {
                break;
            }
            for bit in 0..8 {
                let px = x0 + bit;
                if px >= DISPLAY_WIDTH {
                    break;
                }
                if byte & (0x80 >> bit) != 0 {
                    let pixel = &mut self.pixels[py][px];
                    collision |= *pixel;
                    *pixel ^= true;
                }
            }
        }
        collision
    }

    // Fill a minifb-style 0RGB buffer of DISPLAY_WIDTH * DISPLAY_HEIGHT.
    pub fn write_to_buffer(&self, buffer: &mut [u32]) {
        for y in 0..DISPLAY_HEIGHT {
            for x in 0..DISPLAY_WIDTH {
                buffer[y * DISPLAY_WIDTH + x] = self.color_at(x, y);
            }
        }
    }
}
