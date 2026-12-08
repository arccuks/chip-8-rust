use minifb::{Key, Scale, Window, WindowOptions};

use crate::display::{DISPLAY_HEIGHT, DISPLAY_WIDTH, Display};
use crate::instruction::{Instruction, decode};
use crate::memory::{Memory, PROGRAM_START_ADDRESS};
use crate::stack::Stack;

// Display and timers tick at 60 Hz.
const FRAMES_PER_SECOND: usize = 60;

// The CPU itself is NOT 60 Hz. ~700 instructions/second is a good default
// for most games, so we run a batch of instructions every frame.
const INSTRUCTIONS_PER_SECOND: usize = 700;
const INSTRUCTIONS_PER_FRAME: usize = INSTRUCTIONS_PER_SECOND / FRAMES_PER_SECOND;

pub struct Chip8 {
    memory: Memory,
    display: Display,
    pc: u16,
    one_16_bit_register: u16,
    stack: Stack,
    delay_timer: u8,
    sound_timer: u8,
    sixteen_8_bit_register: [u8; 16],
    display_dirty: bool,
}

impl Chip8 {
    pub fn new() -> Self {
        Chip8 {
            memory: Memory::new(),
            display: Display::new(),
            pc: PROGRAM_START_ADDRESS as u16,
            one_16_bit_register: 0,
            stack: Stack::new(),
            delay_timer: 0,
            sound_timer: 0,
            sixteen_8_bit_register: [0; 16],
            display_dirty: true,
        }
    }

    pub fn load_rom(&mut self, rom: &[u8]) -> Result<(), String> {
        self.memory.load_rom(rom)
    }

    // Main loop: one iteration per 60 Hz frame.
    pub fn run(&mut self) -> Result<(), String> {
        let mut window = Window::new(
            "CHIP-8",
            DISPLAY_WIDTH,
            DISPLAY_HEIGHT,
            WindowOptions {
                scale: Scale::X16,
                ..WindowOptions::default()
            },
        )
        .map_err(|e| e.to_string())?;

        // minifb sleeps inside update()/update_with_buffer() to hold this rate.
        window.set_target_fps(FRAMES_PER_SECOND);

        let mut buffer = vec![0u32; DISPLAY_WIDTH * DISPLAY_HEIGHT];

        while window.is_open() && !window.is_key_down(Key::Escape) {
            for _ in 0..INSTRUCTIONS_PER_FRAME {
                self.step()?;
            }

            self.tick_timers();

            if self.display_dirty {
                self.display.write_to_buffer(&mut buffer);
                window
                    .update_with_buffer(&buffer, DISPLAY_WIDTH, DISPLAY_HEIGHT)
                    .map_err(|e| e.to_string())?;
                self.display_dirty = false;
            } else {
                // Still pump window events (and frame pacing) without redrawing.
                window.update();
            }
        }

        Ok(())
    }

    fn tick_timers(&mut self) {
        self.delay_timer = self.delay_timer.saturating_sub(1);
        self.sound_timer = self.sound_timer.saturating_sub(1);
        // todo: beep while soundTimer > 0
    }

    // Fetch, decode, execute a single instruction.
    fn step(&mut self) -> Result<(), String> {
        let opcode = self.memory.read_opcode(self.pc);
        self.pc = self.pc.wrapping_add(2);

        match decode(opcode)? {
            Instruction::ClearScreen => {
                self.display.clear();
                self.display_dirty = true;
            }
            Instruction::Return => {
                self.pc = self.stack.pop()?;
            }
            Instruction::Jump(addr) => {
                self.pc = addr;
            }
            Instruction::Call(addr) => {
                self.stack.push(self.pc)?;
                self.pc = addr;
            }
            Instruction::SetRegister { x, value } => {
                self.sixteen_8_bit_register[x] = value;
            }
            Instruction::AddToRegister { x, value } => {
                // Wraps on overflow; unlike 8XY4, this does NOT set VF.
                self.sixteen_8_bit_register[x] = self.sixteen_8_bit_register[x].wrapping_add(value);
            }
            Instruction::SetIndex(addr) => {
                self.one_16_bit_register = addr;
            }
            Instruction::Draw { x, y, height } => {
                let sprite: Vec<u8> = (0..height as u16)
                    .map(|offset| self.memory.read_byte(self.one_16_bit_register.wrapping_add(offset)))
                    .collect();
                let collision = self.display.draw_sprite(self.sixteen_8_bit_register[x], self.sixteen_8_bit_register[y], &sprite);
                self.sixteen_8_bit_register[0xF] = collision as u8;
                self.display_dirty = true;
            }
        }
        Ok(())
    }
}

impl Default for Chip8 {
    fn default() -> Self {
        Self::new()
    }
}
