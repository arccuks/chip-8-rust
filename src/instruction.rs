// Decoded CHIP-8 instructions. The hex pattern in each comment is the opcode
// form used by CHIP-8 references: X/Y are register indices, N/NN/NNN are
// 4/8/12-bit immediate values.
#[derive(Debug, PartialEq, Eq)]
pub enum Instruction {
    ClearScreen,                              // 00E0
    Return,                                   // 00EE
    Call(u16),                                // 2NNN
    Draw { x: usize, y: usize, height: u8 },  // DXYN
}

pub fn decode(opcode: u16) -> Result<Instruction, String> {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let y = ((opcode & 0x00F0) >> 4) as usize;
    let n = (opcode & 0x000F) as u8;
    let nnn = opcode & 0x0FFF;

    let instruction = match opcode & 0xF000 {
        0x0000 => match opcode {
            0x00E0 => Instruction::ClearScreen,
            0x00EE => Instruction::Return,
            _ => return Err(unknown(opcode)),
        },
        0x2000 => Instruction::Call(nnn),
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
        assert_eq!(decode(0x2ABC), Ok(Instruction::Call(0xABC)));
        assert_eq!(decode(0xD12F), Ok(Instruction::Draw { x: 1, y: 2, height: 0xF }));
    }

    #[test]
    fn unknown_opcode_is_error() {
        assert!(decode(0x0123).is_err());
    }
}
