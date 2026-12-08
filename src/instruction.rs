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
    SetRegister { x: usize, value: u8 },      // 6XNN
    AddToRegister { x: usize, value: u8 },    // 7XNN
    SetIndex(u16),                            // ANNN
    Draw { x: usize, y: usize, height: u8 },  // DXYN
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
        0x6000 => Instruction::SetRegister { x, value: nn },
        0x7000 => Instruction::AddToRegister { x, value: nn },
        0xA000 => Instruction::SetIndex(nnn),
        0xD000 => Instruction::Draw { x, y, height: n },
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
        assert_eq!(decode(0xA123), Ok(Instruction::SetIndex(0x123)));
        assert_eq!(decode(0xD12F), Ok(Instruction::Draw { x: 1, y: 2, height: 0xF }));
    }

    #[test]
    fn unknown_opcode_is_error() {
        assert!(decode(0x0123).is_err());
    }
}
