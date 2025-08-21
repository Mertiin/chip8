use minifb::{Key, Window, WindowOptions};
use rand;
use std::fs;
use std::thread;
use std::time::Duration;

const MEMORY_SIZE: usize = 4096;
const PROGRAM_START: u16 = 0x200;

const ROM_PATH: &str = "roms/snake.ch8";

const KEYS: [Key; 16] = [
    Key::Key1, // 0
    Key::Key2, // 1
    Key::W,    // 2 - Down (was S, now W)
    Key::Key3, // 3
    Key::A,    // 4 - Left
    Key::Key5, // 5
    Key::D,    // 6 - Right
    Key::Key7, // 7
    Key::S,    // 8 - Up (was W, now S)
    Key::Key9, // 9
    Key::Key0, // A
    Key::Q,    // B
    Key::E,    // C
    Key::R,    // D
    Key::T,    // E
    Key::V,    // F
];

// Font set - each character is 5 bytes
const FONT_SET: [u8; 80] = [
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
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

const FONT_START_ADDRESS: u16 = 0x50; // Fonts typically loaded at 0x50
const INSTRUCTIONS_PER_FRAME: usize = 10; // 10 instructions per frame

#[derive(Debug)]
enum Instruction {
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
    ShiftRight(u8),          // 8XY6
    ReverseSubtract(u8, u8), // 8XY7
    ShiftLeft(u8),           // 8XYE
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

fn decode_opcode(opcode: u16) -> Instruction {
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
                0x6 => Instruction::ShiftRight(x),
                0x7 => Instruction::ReverseSubtract(x, y),
                0xE => Instruction::ShiftLeft(x),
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

struct CPU {
    memory: [u8; MEMORY_SIZE], // 4KB memory
    v_registers: [u8; 16],     // V0-VF registers
    stack: [u16; 16],          // Stack
    pc: u16,                   // Program counter
    sp: usize,                 // Stack pointer
    i: u16,                    // Index register
    delay_timer: u8,           // Delay timer
    sound_timer: u8,           // Sound timer
    display: [u8; 64 * 32],    // 64x32 display
}

impl CPU {
    fn clear_display(&mut self) {
        for pixel in self.display.iter_mut() {
            *pixel = 0;
        }
    }

    fn execute(&mut self, instr: Instruction, window: &mut Window) {
        match instr {
            Instruction::ClearDisplay => self.clear_display(),
            Instruction::Return => self.return_from_subroutine(),
            Instruction::Jump(addr) => self.pc = addr,
            Instruction::Call(addr) => self.call_subroutine(addr),
            Instruction::SkipEq(x, nn) => {
                if self.v_registers[x as usize] == nn {
                    self.pc += 2;
                }
            }
            Instruction::SkipNotEq(x, nn) => {
                if self.v_registers[x as usize] != nn {
                    self.pc += 2;
                }
            }
            Instruction::SkipRegEq(x, y) => {
                if self.v_registers[x as usize] == self.v_registers[y as usize] {
                    self.pc += 2;
                }
            }
            Instruction::Set(x, nn) => {
                self.v_registers[x as usize] = nn;
            }
            Instruction::Add(x, nn) => {
                self.v_registers[x as usize] = self.v_registers[x as usize].wrapping_add(nn);
            }
            Instruction::SetRegister(x, y) => {
                self.v_registers[x as usize] = self.v_registers[y as usize];
            }
            Instruction::Or(x, y) => {
                self.v_registers[x as usize] |= self.v_registers[y as usize];
            }
            Instruction::And(x, y) => {
                self.v_registers[x as usize] &= self.v_registers[y as usize];
            }
            Instruction::Xor(x, y) => {
                self.v_registers[x as usize] ^= self.v_registers[y as usize];
            }
            Instruction::AddRegisters(x, y) => {
                let result =
                    self.v_registers[x as usize] as u16 + self.v_registers[y as usize] as u16;
                self.v_registers[0xF] = if result > 255 { 1 } else { 0 };
                self.v_registers[x as usize] = (result & 0xFF) as u8;
            }
            Instruction::Subtract(x, y) => {
                self.v_registers[x as usize] =
                    self.v_registers[x as usize].wrapping_sub(self.v_registers[y as usize]);
            }
            Instruction::ShiftRight(x) => {
                self.v_registers[0xF] = self.v_registers[x as usize] & 1;
                self.v_registers[x as usize] >>= 1;
            }
            Instruction::ReverseSubtract(x, y) => {
                self.v_registers[x as usize] =
                    self.v_registers[y as usize].wrapping_sub(self.v_registers[x as usize]);
            }
            Instruction::ShiftLeft(x) => {
                self.v_registers[0xF] = (self.v_registers[x as usize] >> 7) & 1;
                self.v_registers[x as usize] <<= 1;
            }
            Instruction::SkipRegNotEq(x, y) => {
                if self.v_registers[x as usize] != self.v_registers[y as usize] {
                    self.pc += 2;
                }
            }
            Instruction::SetIndex(addr) => {
                self.i = addr;
            }
            Instruction::JumpV0(addr) => {
                self.pc = self.v_registers[0] as u16 + addr;
            }
            Instruction::Random(x, nn) => {
                let random_number: u8 = rand::random();
                self.v_registers[x as usize] = random_number & nn;
            }
            Instruction::Draw(x, y, n) => self.draw_sprite(x, y, n),
            Instruction::SkipKeyPressed(x) => {
                if self.v_registers[x as usize] < 16
                    && window.is_key_down(KEYS[self.v_registers[x as usize] as usize])
                {
                    self.pc += 2;
                }
            }
            Instruction::SkipKeyNotPressed(x) => {
                if self.v_registers[x as usize] < 16
                    && !window.is_key_down(KEYS[self.v_registers[x as usize] as usize])
                {
                    self.pc += 2;
                }
            }
            Instruction::GetDelayTimer(x) => {
                self.v_registers[x as usize] = self.delay_timer;
            }
            Instruction::WaitForKey(x) => {
                for (i, &key) in KEYS.iter().enumerate() {
                    if window.is_key_down(key) {
                        self.v_registers[x as usize] = i as u8;
                        return;
                    }
                }
                self.pc -= 2;
            }
            Instruction::SetDelayTimer(x) => {
                self.delay_timer = self.v_registers[x as usize];
            }
            Instruction::SetSoundTimer(x) => {
                self.sound_timer = self.v_registers[x as usize];
            }
            Instruction::AddToIndex(x) => {
                self.i = self.i.wrapping_add(self.v_registers[x as usize] as u16);
            }
            Instruction::SetFontLocation(x) => {
                let digit = self.v_registers[x as usize] & 0xF;
                self.i = FONT_START_ADDRESS + (digit as u16 * 5);
            }
            Instruction::StoreBCD(x) => {
                let value = self.v_registers[x as usize];
                let hundreds = value / 100;
                let tens = (value % 100) / 10;
                let ones = value % 10;

                if (self.i as usize) < MEMORY_SIZE {
                    self.memory[self.i as usize] = hundreds;
                }
                if (self.i as usize + 1) < MEMORY_SIZE {
                    self.memory[self.i as usize + 1] = tens;
                }
                if (self.i as usize + 2) < MEMORY_SIZE {
                    self.memory[self.i as usize + 2] = ones;
                }
            }
            Instruction::StoreRegisters(x) => {
                for i in 0..=x {
                    if (self.i as usize + i as usize) < MEMORY_SIZE {
                        self.memory[self.i as usize + i as usize] = self.v_registers[i as usize];
                    }
                }
            }
            Instruction::LoadRegisters(x) => {
                for i in 0..=x {
                    if (self.i as usize + i as usize) < MEMORY_SIZE {
                        self.v_registers[i as usize] = self.memory[self.i as usize + i as usize];
                    }
                }
            }
            Instruction::Unknown(op) => println!("Unknown opcode: {:04X}", op),
        }
    }

    fn call_subroutine(&mut self, address: u16) {
        assert!(self.sp < self.stack.len(), "Stack overflow!");
        self.stack[self.sp] = self.pc;
        self.sp += 1;
        self.pc = address;
    }

    fn return_from_subroutine(&mut self) {
        assert!(self.sp > 0, "Stack underflow!");
        self.sp -= 1;
        self.pc = self.stack[self.sp];
    }

    fn draw_sprite(&mut self, x: u8, y: u8, n: u8) {
        let vx = self.v_registers[x as usize] as usize;
        let vy = self.v_registers[y as usize] as usize;

        self.v_registers[0xF] = 0; // Initialize collision flag

        for i in 0..n {
            let row = self.memory[self.i as usize + i as usize];
            for j in 0..8 {
                let pixel = (row >> (7 - j)) & 1;
                let x_pos = (vx + j) % 64;
                let y_pos = (vy + i as usize) % 32;
                let display_index = y_pos * 64 + x_pos;

                let original_pixel = self.display[display_index];
                self.display[display_index] ^= pixel;

                if original_pixel == 1 && self.display[display_index] == 0 {
                    self.v_registers[0xF] = 1; // Collision detected
                }
            }
        }
    }
}

fn main() {
    let mut cpu = CPU {
        memory: [0u8; MEMORY_SIZE],
        v_registers: [0u8; 16],
        stack: [0u16; 16],
        pc: PROGRAM_START,
        sp: 0, // Stack pointer starts at 0
        i: 0,
        delay_timer: 0,
        sound_timer: 0,
        display: [0u8; 64 * 32],
    };

    let mut window = Window::new(
        "CHIP-8 Emulator",
        64 * 8, // Scale up 8x for visibility
        32 * 8,
        WindowOptions::default(),
    )
    .unwrap();

    let rom = match load_rom(ROM_PATH) {
        Ok(rom) => rom,
        Err(e) => {
            println!("Error loading ROM: {:?}", e);
            return;
        }
    };

    for (i, &byte) in rom.iter().enumerate() {
        cpu.memory[0x200 + i] = byte;
    }

    // After creating CPU, load font set into memory
    for (i, &byte) in FONT_SET.iter().enumerate() {
        cpu.memory[FONT_START_ADDRESS as usize + i] = byte;
    }

    let mut last_timer_update = std::time::Instant::now();
    // Allocate display buffer once, outside the loop
    let mut display_buffer = vec![0u32; 64 * 32];
    while window.is_open() && !window.is_key_down(Key::Escape) {
        for _ in 0..INSTRUCTIONS_PER_FRAME {
            let opcode = ((cpu.memory[cpu.pc as usize] as u16) << 8)
                | cpu.memory[cpu.pc as usize + 1] as u16;
            cpu.pc += 2;

            let instr = decode_opcode(opcode);
            cpu.execute(instr, &mut window);
        }

        if last_timer_update.elapsed() >= Duration::from_micros(16_666) {
            // ~1/60 sec
            if cpu.delay_timer > 0 {
                cpu.delay_timer -= 1;
            }
            if cpu.sound_timer > 0 {
                cpu.sound_timer -= 1;
            }
            last_timer_update = std::time::Instant::now();
        }

        // Update the display buffer to the window
        for (i, &pixel) in cpu.display.iter().enumerate() {
            display_buffer[i] = if pixel != 0 { 0xFFFFFF } else { 0x000000 };
        }

        window.update_with_buffer(&display_buffer, 64, 32).unwrap();

        // Control the frame rate
        thread::sleep(Duration::from_millis(16));
    }
}

fn load_rom(rom_path: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let rom = fs::read(rom_path)?;

    if rom.len() + PROGRAM_START as usize > MEMORY_SIZE {
        return Err("File too large to load into memory".to_string().into());
    }

    Ok(rom)
}
