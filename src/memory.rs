const MEMORY_SIZE: usize = 4096;

pub const PROGRAM_START_ADDRESS: usize = 0x200; // 512

// For some reason, it’s become popular to put it at 050–09F.
const FONT_START_ADDRESS: usize = 0x50; // 80

const FONT: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80  // F
];


pub struct Memory {
    ram: [u8; MEMORY_SIZE],
}

impl Memory {
    pub fn new() -> Self {
        let mut ram = [0u8; MEMORY_SIZE];
        ram[FONT_START_ADDRESS..FONT_START_ADDRESS + FONT.len()].copy_from_slice(&FONT);
        Memory { ram }
    }

    pub fn load_rom(&mut self, rom: &[u8]) -> Result<(), String> {
        let max = MEMORY_SIZE - PROGRAM_START_ADDRESS;
        if rom.len() > max {
            return Err(format!("ROM too large: {} bytes (max {})", rom.len(), max));
        }
        self.ram[PROGRAM_START_ADDRESS..PROGRAM_START_ADDRESS + rom.len()].copy_from_slice(rom);
        Ok(())
    }

    pub fn read_byte(&self, addr: u16) -> u8 {
        self.ram[addr as usize & 0xFFF]
    }

    pub fn write_byte(&mut self, addr: u16, value: u8) {
        self.ram[addr as usize & 0xFFF] = value;
    }

    // Instructions are 2 bytes, stored big-endian.
    pub fn read_opcode(&self, addr: u16) -> u16 {
        (self.read_byte(addr) as u16) << 8 | self.read_byte(addr.wrapping_add(1)) as u16
    }

    // Address of the sprite for hex digit `digit` (0x0..=0xF), used by FX29.
    pub fn font_address(digit: u8) -> u16 {
        (FONT_START_ADDRESS + (digit as usize & 0xF) * 5) as u16
    }
}
