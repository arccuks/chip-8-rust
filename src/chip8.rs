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

// CHIP-8 hex keypad -> PC keyboard, indexed by CHIP-8 key value.
//   1 2 3 C        1 2 3 4
//   4 5 6 D   ->   Q W E R
//   7 8 9 E        A S D F
//   A 0 B F        Z X C V
const KEYMAP: [Key; 16] = [
    Key::X,    // 0
    Key::Key1, // 1
    Key::Key2, // 2
    Key::Key3, // 3
    Key::Q,    // 4
    Key::W,    // 5
    Key::E,    // 6
    Key::A,    // 7
    Key::S,    // 8
    Key::D,    // 9
    Key::Z,    // A
    Key::C,    // B
    Key::Key4, // C
    Key::R,    // D
    Key::F,    // E
    Key::V,    // F
];

pub struct Chip8 {
    memory: Memory,
    display: Display,
    program_counter: u16, // pc
    index_register: u16, // 16-bit index register
    stack: Stack,
    delay_timer: u8,
    sound_timer: u8,
    variable_register: [u8; 16], // 16 8-bit general-purpose variable registers V0 through VF
    display_dirty: bool,
    keys: [bool; 16],          // keypad state this frame
    previous_keys: [bool; 16], // keypad state last frame, to detect releases for FX0A
}

impl Chip8 {
    pub fn new() -> Self {
        Chip8 {
            memory: Memory::new(),
            display: Display::new(),
            program_counter: PROGRAM_START_ADDRESS as u16,
            index_register: 0,
            stack: Stack::new(),
            delay_timer: 0,
            sound_timer: 0,
            variable_register: [0; 16],
            display_dirty: true,
            keys: [false; 16],
            previous_keys: [false; 16],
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
            let mut keys = [false; 16];
            for (key, pc_key) in keys.iter_mut().zip(KEYMAP) {
                *key = window.is_key_down(pc_key);
            }
            self.set_keys(keys);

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

    fn set_keys(&mut self, keys: [bool; 16]) {
        self.previous_keys = self.keys;
        self.keys = keys;
    }

    fn tick_timers(&mut self) {
        self.delay_timer = self.delay_timer.saturating_sub(1);
        self.sound_timer = self.sound_timer.saturating_sub(1);
        // todo: beep while soundTimer > 0
    }

    // Fetch, decode, execute a single instruction.
    fn step(&mut self) -> Result<(), String> {
        let opcode = self.memory.read_opcode(self.program_counter);
        self.program_counter = self.program_counter.wrapping_add(2);

        match decode(opcode)? {
            Instruction::ClearScreen => {
                self.display.clear();
                self.display_dirty = true;
            }
            Instruction::Return => {
                self.program_counter = self.stack.pop()?;
            }
            Instruction::Jump(addr) => {
                self.program_counter = addr;
            }
            Instruction::Call(addr) => {
                self.stack.push(self.program_counter)?;
                self.program_counter = addr;
            }
            Instruction::SkipIfEqual { x, value } => {
                if self.variable_register[x] == value {
                    self.program_counter = self.program_counter.wrapping_add(2);
                }
            }
            Instruction::SkipIfNotEqual { x, value } => {
                if self.variable_register[x] != value {
                    self.program_counter = self.program_counter.wrapping_add(2);
                }
            }
            Instruction::SkipIfRegistersEqual { x, y } => {
                if self.variable_register[x] == self.variable_register[y] {
                    self.program_counter = self.program_counter.wrapping_add(2);
                }
            }
            Instruction::SkipIfRegistersNotEqual { x, y } => {
                if self.variable_register[x] != self.variable_register[y] {
                    self.program_counter = self.program_counter.wrapping_add(2);
                }
            }
            Instruction::SetRegister { x, value } => {
                self.variable_register[x] = value;
            }
            Instruction::AddToRegister { x, value } => {
                // Wraps on overflow; unlike 8XY4, this does NOT set VF.
                self.variable_register[x] = self.variable_register[x].wrapping_add(value);
            }
            Instruction::CopyRegister { x, y } => {
                self.variable_register[x] = self.variable_register[y];
            }
            Instruction::Or { x, y } => {
                self.variable_register[x] |= self.variable_register[y];
            }
            Instruction::And { x, y } => {
                self.variable_register[x] &= self.variable_register[y];
            }
            Instruction::Xor { x, y } => {
                self.variable_register[x] ^= self.variable_register[y];
            }
            // For the flag-setting ops below, VF is written AFTER the result, so
            // when X is F the flag wins over the arithmetic result.
            Instruction::AddRegisters { x, y } => {
                let (result, carry) = self.variable_register[x].overflowing_add(self.variable_register[y]);
                self.variable_register[x] = result;
                self.variable_register[0xF] = carry as u8;
            }
            Instruction::SubtractRegisters { x, y } => {
                let (result, borrow) = self.variable_register[x].overflowing_sub(self.variable_register[y]);
                self.variable_register[x] = result;
                self.variable_register[0xF] = !borrow as u8;
            }
            Instruction::SubtractReverse { x, y } => {
                let (result, borrow) = self.variable_register[y].overflowing_sub(self.variable_register[x]);
                self.variable_register[x] = result;
                self.variable_register[0xF] = !borrow as u8;
            }
            // Shifts operate on VX in place (CHIP-48/SUPER-CHIP behaviour). The
            // original COSMAC VIP did VX = VY >> 1 instead; y is kept in the
            // instruction so that quirk can be added later.
            Instruction::ShiftRight { x, .. } => {
                let shifted_out = self.variable_register[x] & 0x01;
                self.variable_register[x] >>= 1;
                self.variable_register[0xF] = shifted_out;
            }
            Instruction::ShiftLeft { x, .. } => {
                let shifted_out = self.variable_register[x] >> 7;
                self.variable_register[x] <<= 1;
                self.variable_register[0xF] = shifted_out;
            }
            Instruction::SetIndex(addr) => {
                self.index_register = addr;
            }
            // Original COSMAC VIP behaviour: NNN + V0. (SUPER-CHIP reads it
            // as BXNN and adds VX instead.)
            Instruction::JumpWithOffset(addr) => {
                self.program_counter = addr.wrapping_add(self.variable_register[0] as u16);
            }
            Instruction::Random { x, mask } => {
                // AND with the mask, not a random number in 0..=mask: with mask
                // 0b1010 the only possible results are 0, 2, 8 and 10.
                self.variable_register[x] = rand::random::<u8>() & mask;
            }
            Instruction::Draw { x, y, height } => {
                let sprite: Vec<u8> = (0..height as u16)
                    .map(|offset| self.memory.read_byte(self.index_register.wrapping_add(offset)))
                    .collect();
                let collision = self.display.draw_sprite(self.variable_register[x], self.variable_register[y], &sprite);
                self.variable_register[0xF] = collision as u8;
                self.display_dirty = true;
            }
            Instruction::SkipIfKeyPressed { x } => {
                if self.keys[(self.variable_register[x] & 0xF) as usize] {
                    self.program_counter = self.program_counter.wrapping_add(2);
                }
            }
            Instruction::SkipIfKeyNotPressed { x } => {
                if !self.keys[(self.variable_register[x] & 0xF) as usize] {
                    self.program_counter = self.program_counter.wrapping_add(2);
                }
            }
            Instruction::GetDelayTimer { x } => {
                self.variable_register[x] = self.delay_timer;
            }
            Instruction::WaitForKey { x } => {
                // Completes on key RELEASE, like the original hardware. Until
                // then, rewind PC so this instruction runs again next step.
                let released = (0..16).find(|&k| self.previous_keys[k] && !self.keys[k]);
                match released {
                    Some(key) => {
                        self.variable_register[x] = key as u8;
                        // Consume the release so a second FX0A in the same
                        // frame doesn't see it too.
                        self.previous_keys[key] = false;
                    }
                    None => self.program_counter = self.program_counter.wrapping_sub(2),
                }
            }
            Instruction::SetDelayTimer { x } => {
                self.delay_timer = self.variable_register[x];
            }
            Instruction::SetSoundTimer { x } => {
                self.sound_timer = self.variable_register[x];
            }
            Instruction::AddToIndex { x } => {
                // VF is not affected (the Amiga interpreter set it on overflow;
                // almost nothing relies on that).
                self.index_register = self.index_register.wrapping_add(self.variable_register[x] as u16);
            }
            Instruction::SetIndexToFont { x } => {
                self.index_register = Memory::font_address(self.variable_register[x]);
            }
            Instruction::StoreBcd { x } => {
                let value = self.variable_register[x];
                let i = self.index_register;
                self.memory.write_byte(i, value / 100);
                self.memory.write_byte(i.wrapping_add(1), value / 10 % 10);
                self.memory.write_byte(i.wrapping_add(2), value % 10);
            }
            // FX55/FX65 leave I unchanged (CHIP-48/SUPER-CHIP behaviour, same
            // family as the shifts). The COSMAC VIP left I = I + X + 1.
            Instruction::StoreRegisters { x } => {
                for r in 0..=x {
                    self.memory.write_byte(self.index_register.wrapping_add(r as u16), self.variable_register[r]);
                }
            }
            Instruction::LoadRegisters { x } => {
                for r in 0..=x {
                    self.variable_register[r] = self.memory.read_byte(self.index_register.wrapping_add(r as u16));
                }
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

#[cfg(test)]
mod tests {
    use super::*;

    // Loads `program` (one opcode per entry) at 0x200 and executes `steps` instructions.
    fn run(program: &[u16], steps: usize) -> Chip8 {
        run_on(Chip8::new(), program, steps)
    }

    #[test]
    fn skip_if_equal_skips_when_equal() {
        let chip8 = run(
            &[
                0x6005, // V0 = 5
                0x3005, // skip next if V0 == 5 -> skips
                0x6101, // V1 = 1 (skipped)
                0x6202, // V2 = 2
            ],
            3,
        );
        assert_eq!(chip8.variable_register[1], 0, "instruction after 3XNN should be skipped");
        assert_eq!(chip8.variable_register[2], 2);
        assert_eq!(chip8.program_counter, 0x208);
    }

    #[test]
    fn skip_if_equal_does_not_skip_when_not_equal() {
        let chip8 = run(
            &[
                0x6005, // V0 = 5
                0x3006, // skip next if V0 == 6 -> does not skip
                0x6101, // V1 = 1
                0x6202, // V2 = 2
            ],
            3,
        );
        assert_eq!(chip8.variable_register[1], 1, "instruction after 3XNN should run");
        assert_eq!(chip8.variable_register[2], 0, "only three instructions were executed");
        assert_eq!(chip8.program_counter, 0x206);
    }

    // Sets V0 = a, V1 = b, then runs `op` (an 8XY_ opcode with X=0, Y=1).
    // Returns (V0, VF).
    fn alu(a: u8, b: u8, op: u16) -> (u8, u8) {
        let chip8 = run(&[0x6000 | a as u16, 0x6100 | b as u16, op], 3);
        (chip8.variable_register[0], chip8.variable_register[0xF])
    }

    #[test]
    fn bitwise_ops() {
        assert_eq!(alu(0b1100, 0b1010, 0x8011).0, 0b1110);
        assert_eq!(alu(0b1100, 0b1010, 0x8012).0, 0b1000);
        assert_eq!(alu(0b1100, 0b1010, 0x8013).0, 0b0110);
    }

    #[test]
    fn add_sets_carry() {
        assert_eq!(alu(200, 50, 0x8014), (250, 0));
        assert_eq!(alu(200, 100, 0x8014), (44, 1));
    }

    #[test]
    fn subtract_sets_not_borrow() {
        assert_eq!(alu(50, 20, 0x8015), (30, 1));
        assert_eq!(alu(20, 20, 0x8015), (0, 1), "equal operands: no borrow");
        assert_eq!(alu(20, 50, 0x8015), (226, 0));
    }

    #[test]
    fn subtract_reverse_sets_not_borrow() {
        assert_eq!(alu(20, 50, 0x8017), (30, 1));
        assert_eq!(alu(50, 20, 0x8017), (226, 0));
    }

    #[test]
    fn shifts_set_shifted_out_bit() {
        assert_eq!(alu(0b0000_0011, 0, 0x8016), (0b0000_0001, 1));
        assert_eq!(alu(0b0000_0010, 0, 0x8016), (0b0000_0001, 0));
        assert_eq!(alu(0b1000_0001, 0, 0x801E), (0b0000_0010, 1));
        assert_eq!(alu(0b0100_0000, 0, 0x801E), (0b1000_0000, 0));
    }

    #[test]
    fn random_only_sets_bits_in_mask() {
        let mut seen = 0u8;
        for _ in 0..200 {
            let value = run(&[0xC0A5], 1).variable_register[0];
            assert_eq!(value & !0xA5, 0, "bits outside the mask must be 0");
            seen |= value;
        }
        // 200 draws: odds of any mask bit never appearing are ~8 * 2^-200.
        assert_eq!(seen, 0xA5, "every bit in the mask should show up eventually");
    }

    #[test]
    fn random_with_zero_mask_is_zero() {
        let chip8 = run(&[0x60FF, 0xC000], 2);
        assert_eq!(chip8.variable_register[0], 0);
    }

    // Runs `steps` instructions of `program`, starting from a prepared machine.
    fn run_on(mut chip8: Chip8, program: &[u16], steps: usize) -> Chip8 {
        let rom: Vec<u8> = program.iter().flat_map(|op| op.to_be_bytes()).collect();
        chip8.load_rom(&rom).unwrap();
        for _ in 0..steps {
            chip8.step().unwrap();
        }
        chip8
    }

    fn pressed(key: usize) -> [bool; 16] {
        let mut keys = [false; 16];
        keys[key] = true;
        keys
    }

    #[test]
    fn skip_if_registers_equal() {
        // V0 = 5, V1 = 5, skip if V0 == V1 -> skips
        assert_eq!(run(&[0x6005, 0x6105, 0x5010], 3).program_counter, 0x208);
        // V0 = 5, V1 = 6 -> does not skip
        assert_eq!(run(&[0x6005, 0x6106, 0x5010], 3).program_counter, 0x206);
    }

    #[test]
    fn skip_if_registers_not_equal() {
        assert_eq!(run(&[0x6005, 0x6106, 0x9010], 3).program_counter, 0x208);
        assert_eq!(run(&[0x6005, 0x6105, 0x9010], 3).program_counter, 0x206);
    }

    #[test]
    fn jump_with_offset_adds_v0() {
        assert_eq!(run(&[0x6010, 0xB300], 2).program_counter, 0x310);
    }

    #[test]
    fn timers_round_trip() {
        // V0 = 42, delay = V0, sound = V0, V1 = delay
        let chip8 = run(&[0x602A, 0xF015, 0xF018, 0xF107], 4);
        assert_eq!(chip8.delay_timer, 42);
        assert_eq!(chip8.sound_timer, 42);
        assert_eq!(chip8.variable_register[1], 42);
    }

    #[test]
    fn add_to_index() {
        // I = 0x100, V0 = 0x20, I += V0
        let chip8 = run(&[0xA100, 0x6020, 0xF01E], 3);
        assert_eq!(chip8.index_register, 0x120);
        assert_eq!(chip8.variable_register[0xF], 0, "FX1E does not touch VF");
    }

    #[test]
    fn set_index_to_font() {
        // V0 = 0xA, I = font address of 'A'
        let chip8 = run(&[0x600A, 0xF029], 2);
        assert_eq!(chip8.index_register, Memory::font_address(0xA));
    }

    #[test]
    fn store_bcd() {
        // V0 = 254, I = 0x300, BCD(V0)
        let chip8 = run(&[0x60FE, 0xA300, 0xF033], 3);
        let digits: Vec<u8> = (0..3).map(|o| chip8.memory.read_byte(0x300 + o)).collect();
        assert_eq!(digits, [2, 5, 4]);
    }

    #[test]
    fn store_and_load_registers() {
        // V0..V2 = 1,2,3, I = 0x300, store V0..=V2, clear V0..V2, load V0..=V1
        let chip8 = run(
            &[0x6001, 0x6102, 0x6203, 0xA300, 0xF255, 0x6000, 0x6100, 0x6200, 0xF165],
            9,
        );
        assert_eq!(chip8.memory.read_byte(0x300), 1);
        assert_eq!(chip8.memory.read_byte(0x302), 3);
        assert_eq!(chip8.variable_register[..3], [1, 2, 0], "FX65 loads only V0..=VX");
        assert_eq!(chip8.index_register, 0x300, "I is left unchanged");
    }

    #[test]
    fn skip_if_key_pressed() {
        let mut chip8 = Chip8::new();
        chip8.set_keys(pressed(5));
        // V0 = 5, skip if key V0 pressed
        assert_eq!(run_on(chip8, &[0x6005, 0xE09E], 2).program_counter, 0x206);
        // key not pressed -> no skip
        assert_eq!(run(&[0x6005, 0xE09E], 2).program_counter, 0x204);
    }

    #[test]
    fn skip_if_key_not_pressed() {
        let mut chip8 = Chip8::new();
        chip8.set_keys(pressed(5));
        assert_eq!(run_on(chip8, &[0x6005, 0xE0A1], 2).program_counter, 0x204);
        assert_eq!(run(&[0x6005, 0xE0A1], 2).program_counter, 0x206);
    }

    #[test]
    fn wait_for_key_blocks_until_release() {
        let mut chip8 = run(&[0xF30A], 1);
        assert_eq!(chip8.program_counter, 0x200, "no key: stays on FX0A");

        chip8.set_keys(pressed(7));
        chip8.step().unwrap();
        assert_eq!(chip8.program_counter, 0x200, "held, not yet released: still waiting");

        chip8.set_keys([false; 16]);
        chip8.step().unwrap();
        assert_eq!(chip8.program_counter, 0x202);
        assert_eq!(chip8.variable_register[3], 7);
    }

    #[test]
    fn flag_wins_when_x_is_vf() {
        // VF = 200, V1 = 100, VF += V1 -> result 44 is overwritten by carry 1.
        let chip8 = run(&[0x6FC8, 0x6164, 0x8F14], 3);
        assert_eq!(chip8.variable_register[0xF], 1);
    }
}
