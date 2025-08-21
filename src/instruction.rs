#[derive(Debug)]
pub enum Instruction {
    ClearDisplay,            // 00E0
    Return,                  // 00EE
    Jump(u16),               // 1NNN
    Call(u16),               // 2NNN
    SkipEq(u8, u8),          // 3XNN
    SkipNotEq(u8, u8),       // 4XNN
    SkipRegEq(u8, u8),       // 5XY0
    Set(u8, u8),             // 6XNN
    Add(u8, u8),             // 7XNN
    SetRegister(u8, u8),     // 8XY0
    Or(u8, u8),              // 8XY1
    And(u8, u8),             // 8XY2
    Xor(u8, u8),             // 8XY3
    AddRegisters(u8, u8),    // 8XY4
    Subtract(u8, u8),        // 8XY5
    ShiftRight(u8, u8),      // 8XY6
    ReverseSubtract(u8, u8), // 8XY7
    ShiftLeft(u8, u8),       // 8XYE
    SkipRegNotEq(u8, u8),    // 9XY0
    SetIndex(u16),           // ANNN
    JumpV0(u16),             // BNNN
    Random(u8, u8),          // CXNN
    Draw(u8, u8, u8),        // DXYN
    SkipKeyPressed(u8),      // EX9E
    SkipKeyNotPressed(u8),   // EXA1
    GetDelayTimer(u8),       // FX07
    WaitForKey(u8),          // FX0A
    SetDelayTimer(u8),       // FX15
    SetSoundTimer(u8),       // FX18
    AddToIndex(u8),          // FX1E
    SetFontLocation(u8),     // FX29
    StoreBCD(u8),            // FX33
    StoreRegisters(u8),      // FX55
    LoadRegisters(u8),       // FX65
    Unknown(u16),
}

pub fn decode_opcode(opcode: u16) -> Instruction {
    match opcode & 0xF000 {
        0x0000 => match opcode {
            0x00E0 => Instruction::ClearDisplay,
            0x00EE => Instruction::Return,
            _ => Instruction::Unknown(opcode),
        },
        0x1000 => Instruction::Jump(opcode & 0x0FFF),
        0x2000 => Instruction::Call(opcode & 0x0FFF),
        0x3000 => {
            let x = ((opcode & 0x0F00) >> 8) as u8;
            let nn = (opcode & 0x00FF) as u8;
            Instruction::SkipEq(x, nn)
        }
        0x4000 => {
            let x = ((opcode & 0x0F00) >> 8) as u8;
            let nn = (opcode & 0x00FF) as u8;
            Instruction::SkipNotEq(x, nn)
        }
        0x5000 => {
            let x = ((opcode & 0x0F00) >> 8) as u8;
            let y = ((opcode & 0x00F0) >> 4) as u8;
            Instruction::SkipRegEq(x, y)
        }
        0x6000 => {
            let x = ((opcode & 0x0F00) >> 8) as u8;
            let nn = (opcode & 0x00FF) as u8;
            Instruction::Set(x, nn)
        }
        0x7000 => {
            let x = ((opcode & 0x0F00) >> 8) as u8;
            let nn = (opcode & 0x00FF) as u8;
            Instruction::Add(x, nn)
        }
        0x8000 => {
            let x = ((opcode & 0x0F00) >> 8) as u8;
            let y = ((opcode & 0x00F0) >> 4) as u8;
            match opcode & 0x000F {
                0x0 => Instruction::SetRegister(x, y),
                0x1 => Instruction::Or(x, y),
                0x2 => Instruction::And(x, y),
                0x3 => Instruction::Xor(x, y),
                0x4 => Instruction::AddRegisters(x, y),
                0x5 => Instruction::Subtract(x, y),
                0x6 => Instruction::ShiftRight(x, y),
                0x7 => Instruction::ReverseSubtract(x, y),
                0xE => Instruction::ShiftLeft(x, y),
                _ => Instruction::Unknown(opcode),
            }
        }
        0x9000 => {
            let x = ((opcode & 0x0F00) >> 8) as u8;
            let y = ((opcode & 0x00F0) >> 4) as u8;
            Instruction::SkipRegNotEq(x, y)
        }
        0xA000 => Instruction::SetIndex(opcode & 0x0FFF),
        0xB000 => Instruction::JumpV0(opcode & 0x0FFF),
        0xC000 => {
            let x = ((opcode & 0x0F00) >> 8) as u8;
            let nn = (opcode & 0x00FF) as u8;
            Instruction::Random(x, nn)
        }
        0xD000 => {
            let x = ((opcode & 0x0F00) >> 8) as u8;
            let y = ((opcode & 0x00F0) >> 4) as u8;
            let n = (opcode & 0x000F) as u8;
            Instruction::Draw(x, y, n)
        }
        0xE000 => {
            let x = ((opcode & 0x0F00) >> 8) as u8;
            match opcode & 0x00FF {
                0x9E => Instruction::SkipKeyPressed(x),
                0xA1 => Instruction::SkipKeyNotPressed(x),
                _ => Instruction::Unknown(opcode),
            }
        }
        0xF000 => {
            let x = ((opcode & 0x0F00) >> 8) as u8;
            match opcode & 0x00FF {
                0x07 => Instruction::GetDelayTimer(x),
                0x0A => Instruction::WaitForKey(x),
                0x15 => Instruction::SetDelayTimer(x),
                0x18 => Instruction::SetSoundTimer(x),
                0x1E => Instruction::AddToIndex(x),
                0x29 => Instruction::SetFontLocation(x),
                0x33 => Instruction::StoreBCD(x),
                0x55 => Instruction::StoreRegisters(x),
                0x65 => Instruction::LoadRegisters(x),
                _ => Instruction::Unknown(opcode),
            }
        }
        _ => Instruction::Unknown(opcode),
    }
}
