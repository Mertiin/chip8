use crate::instruction::Instruction;
use minifb::{Key, Window};

pub const MEMORY_SIZE: usize = 4096;
pub const PROGRAM_START: u16 = 0x200;
pub const FONT_START_ADDRESS: u16 = 0x50;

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

pub struct CPU {
    pub memory: [u8; MEMORY_SIZE], // 4KB memory
    pub v_registers: [u8; 16],     // V0-VF registers
    pub stack: [u16; 16],          // Stack
    pub pc: u16,                   // Program counter
    pub sp: usize,                 // Stack pointer
    pub i: u16,                    // Index register
    pub delay_timer: u8,           // Delay timer
    pub sound_timer: u8,           // Sound timer
    pub display: [u8; 64 * 32],    // 64x32 display

    // For 8XYE and 8XY6 configurations
    pub shift_uses_vy: bool,
}

impl CPU {
    pub fn new() -> Self {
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
            shift_uses_vy: false,
        };

        // Load font set into memory
        for (i, &byte) in FONT_SET.iter().enumerate() {
            cpu.memory[FONT_START_ADDRESS as usize + i] = byte;
        }

        cpu
    }

    pub fn clear_display(&mut self) {
        for pixel in self.display.iter_mut() {
            *pixel = 0;
        }
    }

    pub fn execute(&mut self, instr: Instruction, window: &mut Window) {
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
            Instruction::ShiftRight(x, y) => {
                let value = if self.shift_uses_vy {
                    self.v_registers[y as usize]
                } else {
                    self.v_registers[x as usize]
                };
                self.v_registers[0xF] = value & 1; // LSB to VF
                self.v_registers[x as usize] = value >> 1;
            }
            Instruction::ReverseSubtract(x, y) => {
                self.v_registers[x as usize] =
                    self.v_registers[y as usize].wrapping_sub(self.v_registers[x as usize]);
            }
            Instruction::ShiftLeft(x, y) => {
                let value = if self.shift_uses_vy {
                    self.v_registers[y as usize]
                } else {
                    self.v_registers[x as usize]
                };
                self.v_registers[0xF] = (value >> 7) & 1; // MSB to VF
                self.v_registers[x as usize] = value << 1;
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
                let addr = self.i as usize;

                // Assert memory is valid in debug builds
                debug_assert!(
                    addr + 2 < self.memory.len(),
                    "FX33 BCD store out-of-bounds: I = {:#X}",
                    addr
                );

                if addr + 2 >= self.memory.len() {
                    // In release builds, silently skip or clamp
                    return;
                }

                self.memory[addr] = value / 100;
                self.memory[addr + 1] = (value % 100) / 10;
                self.memory[addr + 2] = value % 10;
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

        for i in 0..n as usize {
            let row = self.memory[self.i as usize + i];
            for j in 0..8 {
                let pixel = (row >> (7 - j)) & 1;
                let x_pos = (vx + j) % 64;
                let y_pos = (vy + i) % 32;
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
