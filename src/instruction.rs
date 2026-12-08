// Decoded CHIP-8 instructions. The hex pattern in each comment is the opcode
// form used by CHIP-8 references: X/Y are register indices, N/NN/NNN are
// 4/8/12-bit immediate values.
#[derive(Debug, PartialEq, Eq)]
pub enum Instruction {
    ClearScreen,                              // 00E0
    Return,                                   // 00EE
    Jump(u16),                                // 1NNN
    Call(u16),                                // 2NNN
    SkipIfEqual { x: usize, value: u8 },      // 3XNN
    SkipIfNotEqual { x: usize, value: u8 },   // 4XNN
    SkipIfRegistersEqual { x: usize, y: usize },    // 5XY0
    SetRegister { x: usize, value: u8 },      // 6XNN    
    AddToRegister { x: usize, value: u8 },    // 7XNN
    CopyRegister { x: usize, y: usize },      // 8XY0
    Or { x: usize, y: usize },                // 8XY1
    And { x: usize, y: usize },               // 8XY2
    Xor { x: usize, y: usize },               // 8XY3
    AddRegisters { x: usize, y: usize },      // 8XY4
    SubtractRegisters { x: usize, y: usize }, // 8XY5
    ShiftRight { x: usize, y: usize },        // 8XY6
    SubtractReverse { x: usize, y: usize },   // 8XY7
    ShiftLeft { x: usize, y: usize },         // 8XYE
    SkipIfRegistersNotEqual { x: usize, y: usize }, // 9XY0
    SetIndex(u16),                            // ANNN
    JumpWithOffset(u16),                      // BNNN
    Random { x: usize, mask: u8 },            // CXNN
    Draw { x: usize, y: usize, height: u8 },  // DXYN
    SkipIfKeyPressed { x: usize },            // EX9E
    SkipIfKeyNotPressed { x: usize },         // EXA1
    GetDelayTimer { x: usize },               // FX07
    WaitForKey { x: usize },                  // FX0A
    SetDelayTimer { x: usize },               // FX15
    SetSoundTimer { x: usize },               // FX18
    AddToIndex { x: usize },                  // FX1E
    SetIndexToFont { x: usize },              // FX29
    StoreBcd { x: usize },                    // FX33
    StoreRegisters { x: usize },              // FX55
    LoadRegisters { x: usize },               // FX65
}

pub fn decode(opcode: u16) -> Result<Instruction, String> {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let y = ((opcode & 0x00F0) >> 4) as usize;
    let n = (opcode & 0x000F) as u8;
    let nn = (opcode & 0x00FF) as u8;
    let nnn = opcode & 0x0FFF;

    let instruction = match opcode & 0xF000 {
        0x0000 => match opcode {
            0x00E0 => Instruction::ClearScreen,
            0x00EE => Instruction::Return,
            _ => return Err(unknown(opcode)),
        },
        0x1000 => Instruction::Jump(nnn),
        0x2000 => Instruction::Call(nnn),
        0x3000 => Instruction::SkipIfEqual { x, value: nn },
        0x4000 => Instruction::SkipIfNotEqual { x, value: nn },
        0x5000 if n == 0 => Instruction::SkipIfRegistersEqual { x, y },
        0x6000 => Instruction::SetRegister { x, value: nn },        
        0x7000 => Instruction::AddToRegister { x, value: nn },
        0x8000 => match n {
            0x0 => Instruction::CopyRegister { x, y },
            0x1 => Instruction::Or { x, y },
            0x2 => Instruction::And { x, y },
            0x3 => Instruction::Xor { x, y },
            0x4 => Instruction::AddRegisters { x, y },
            0x5 => Instruction::SubtractRegisters { x, y },
            0x6 => Instruction::ShiftRight { x, y },
            0x7 => Instruction::SubtractReverse { x, y },
            0xE => Instruction::ShiftLeft { x, y },
            _ => return Err(unknown(opcode)),
        },
        0x9000 if n == 0 => Instruction::SkipIfRegistersNotEqual { x, y },
        0xA000 => Instruction::SetIndex(nnn),
        0xB000 => Instruction::JumpWithOffset(nnn),
        0xC000 => Instruction::Random { x, mask: nn },
        0xD000 => Instruction::Draw { x, y, height: n },
        0xE000 => match nn {
            0x9E => Instruction::SkipIfKeyPressed { x },
            0xA1 => Instruction::SkipIfKeyNotPressed { x },
            _ => return Err(unknown(opcode)),
        },
        0xF000 => match nn {
            0x07 => Instruction::GetDelayTimer { x },
            0x0A => Instruction::WaitForKey { x },
            0x15 => Instruction::SetDelayTimer { x },
            0x18 => Instruction::SetSoundTimer { x },
            0x1E => Instruction::AddToIndex { x },
            0x29 => Instruction::SetIndexToFont { x },
            0x33 => Instruction::StoreBcd { x },
            0x55 => Instruction::StoreRegisters { x },
            0x65 => Instruction::LoadRegisters { x },
            _ => return Err(unknown(opcode)),
        },
        
        _ => return Err(unknown(opcode)),
    };
    Ok(instruction)
}

fn unknown(opcode: u16) -> String {
    format!("unknown or unimplemented opcode {opcode:04X}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_implemented_instructions() {
        assert_eq!(decode(0x00E0), Ok(Instruction::ClearScreen));
        assert_eq!(decode(0x00EE), Ok(Instruction::Return));
        assert_eq!(decode(0x1ABC), Ok(Instruction::Jump(0xABC)));
        assert_eq!(decode(0x2ABC), Ok(Instruction::Call(0xABC)));
        assert_eq!(decode(0x3A12), Ok(Instruction::SkipIfEqual { x: 0xA, value: 0x12 }));
        assert_eq!(decode(0x4A12), Ok(Instruction::SkipIfNotEqual { x: 0xA, value: 0x12 }));    
        assert_eq!(decode(0x63FF), Ok(Instruction::SetRegister { x: 3, value: 0xFF }));
        assert_eq!(decode(0x7A01), Ok(Instruction::AddToRegister { x: 0xA, value: 0x01 }));
        assert_eq!(decode(0x8AB0), Ok(Instruction::CopyRegister { x: 0xA, y: 0xB }));
        assert_eq!(decode(0x8AB1), Ok(Instruction::Or { x: 0xA, y: 0xB }));
        assert_eq!(decode(0x8AB2), Ok(Instruction::And { x: 0xA, y: 0xB }));
        assert_eq!(decode(0x8AB3), Ok(Instruction::Xor { x: 0xA, y: 0xB }));
        assert_eq!(decode(0x8AB4), Ok(Instruction::AddRegisters { x: 0xA, y: 0xB }));
        assert_eq!(decode(0x8AB5), Ok(Instruction::SubtractRegisters { x: 0xA, y: 0xB }));
        assert_eq!(decode(0x8AB6), Ok(Instruction::ShiftRight { x: 0xA, y: 0xB }));
        assert_eq!(decode(0x8AB7), Ok(Instruction::SubtractReverse { x: 0xA, y: 0xB }));
        assert_eq!(decode(0x8ABE), Ok(Instruction::ShiftLeft { x: 0xA, y: 0xB }));
        assert_eq!(decode(0xA123), Ok(Instruction::SetIndex(0x123)));
        assert_eq!(decode(0x5AB0), Ok(Instruction::SkipIfRegistersEqual { x: 0xA, y: 0xB }));
        assert_eq!(decode(0x9AB0), Ok(Instruction::SkipIfRegistersNotEqual { x: 0xA, y: 0xB }));
        assert_eq!(decode(0xB123), Ok(Instruction::JumpWithOffset(0x123)));
        assert_eq!(decode(0xCA0F), Ok(Instruction::Random { x: 0xA, mask: 0x0F }));
        assert_eq!(decode(0xEA9E), Ok(Instruction::SkipIfKeyPressed { x: 0xA }));
        assert_eq!(decode(0xEAA1), Ok(Instruction::SkipIfKeyNotPressed { x: 0xA }));
        assert_eq!(decode(0xFA07), Ok(Instruction::GetDelayTimer { x: 0xA }));
        assert_eq!(decode(0xFA0A), Ok(Instruction::WaitForKey { x: 0xA }));
        assert_eq!(decode(0xFA15), Ok(Instruction::SetDelayTimer { x: 0xA }));
        assert_eq!(decode(0xFA18), Ok(Instruction::SetSoundTimer { x: 0xA }));
        assert_eq!(decode(0xFA1E), Ok(Instruction::AddToIndex { x: 0xA }));
        assert_eq!(decode(0xFA29), Ok(Instruction::SetIndexToFont { x: 0xA }));
        assert_eq!(decode(0xFA33), Ok(Instruction::StoreBcd { x: 0xA }));
        assert_eq!(decode(0xFA55), Ok(Instruction::StoreRegisters { x: 0xA }));
        assert_eq!(decode(0xFA65), Ok(Instruction::LoadRegisters { x: 0xA }));
        assert_eq!(decode(0xD12F), Ok(Instruction::Draw { x: 1, y: 2, height: 0xF }));
    }

    #[test]
    fn unknown_opcode_is_error() {
        assert!(decode(0x0123).is_err());
        assert!(decode(0x8A0B).is_err(), "8XYB is not a defined instruction");
        assert!(decode(0x5AB1).is_err(), "5XY_ must end in 0");
        assert!(decode(0x9AB1).is_err(), "9XY_ must end in 0");
        assert!(decode(0xEA00).is_err());
        assert!(decode(0xFA00).is_err());
    }

    #[test]
    fn undefined_8xy_variants_are_errors() {
        for last in [0x8, 0x9, 0xA, 0xB, 0xC, 0xD, 0xF] {
            assert!(decode(0x8AB0 | last).is_err(), "8XY{last:X} should be an error");
        }
    }
}
