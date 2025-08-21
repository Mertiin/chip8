use minifb::{Key, Window, WindowOptions};
use rand;
use std::fs;
use std::thread;
use std::time::Duration;

const MEMORY_SIZE: usize = 4096;
const PROGRAM_START: u16 = 0x200;

const ROM_PATH: &str = "roms/snake.ch8";

const KEYS: [Key; 16] = [
    Key::Key1, // 0x0 -> 1
    Key::Key2, // 0x1 -> 2
    Key::Key3, // 0x2 -> 3
    Key::Key4, // 0x3 -> C
    Key::Q,    // 0x4 -> 4
    Key::W,    // 0x5 -> 5
    Key::E,    // 0x6 -> 6
    Key::R,    // 0x7 -> D
    Key::A,    // 0x8 -> 7
    Key::S,    // 0x9 -> 8
    Key::D,    // 0xA -> 9
    Key::F,    // 0xB -> E
    Key::Z,    // 0xC -> A
    Key::X,    // 0xD -> 0
    Key::C,    // 0xE -> B
    Key::V,    // 0xF -> F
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

    fn jump(&mut self, addr: u16) {
        self.pc = addr;
    }

    fn set_register(&mut self, x: usize, value: u8) {
        self.v_registers[x] = value;
    }

    fn add_to_register(&mut self, x: usize, value: u8) {
        self.v_registers[x] = self.v_registers[x].wrapping_add(value);
    }
}

fn main() {
    let mut cpu = CPU {
        memory: [0u8; MEMORY_SIZE],
        v_registers: [0u8; 16],
        stack: [0u16; 16],
        pc: PROGRAM_START,
        sp: 0xEA0, // ✅ Start stack in high memory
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

            // Execute instruction with the opcode
            execute_instruction(opcode, &mut cpu, &mut window);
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

fn execute_instruction(opcode: u16, cpu: &mut CPU, window: &mut Window) {
    let nnn = opcode & 0x0FFF;
    let n = (opcode & 0x000F) as u8;
    let x = ((opcode >> 8) & 0xF) as usize;
    let y = ((opcode >> 4) & 0xF) as usize;

    match opcode {
        0x00E0 => cpu.clear_display(),
        0x00EE => return_from_subroutine(cpu), // Add this line
        0x1000..=0x1FFF => cpu.jump(nnn),
        0x2000..=0x2FFF => call_subroutine(nnn, cpu), // 2NNN - Call subroutine at address NNN
        0x3000..=0x3FFF => skip_next_instruction(x, n, cpu), // 3XNN - Skip next instruction if VX = NN
        0x4000..=0x4FFF => skip_next_instruction_if_not_equal(x, n, cpu), // 4XNN - Skip next instruction if VX != NN
        0x5000..=0x5FFF => skip_if_registers_equal(x, y, cpu), // 5XY0 - Skip next instruction if VX = VY
        0x6000..=0x6FFF => cpu.set_register(x, n),             // 6XNN - Set VX to NN
        0x7000..=0x7FFF => cpu.add_to_register(x, n),          // 7XNN - Add NN to VX
        0x9000..=0x9FFF => skip_if_registers_not_equal(x, y, cpu),
        0x8000..=0x8FFF => match opcode & 0x000F {
            0x0 => copy_register(x, y, cpu),
            0x1 => or_registers(x, y, cpu),
            0x2 => and_registers(x, y, cpu),
            0x3 => xor_registers(x, y, cpu),
            0x4 => add_registers(x, y, cpu), // 8XY4 - VX = VX + VY (with carry)
            0x5 => subtract_register(x, y, cpu), // VX = VX - VY
            0x6 => shift_right(x, cpu),
            0x7 => reverse_subtract_registers(x, y, cpu), // VX = VY
            0xE => shift_left(x, cpu),
            _ => println!("Unknown 8 opcode: {:04X}", opcode),
        },
        0xA000..=0xAFFF => set_index_register(nnn, cpu),
        0xD000..=0xDFFF => draw_sprite(x, y, n as usize, cpu),
        0xE000..=0xEFFF => match opcode & 0x00FF {
            0x9E => skip_next_instruction_if_key_pressed(x, cpu, window),
            0xA1 => skip_next_instruction_if_key_not_pressed(x, cpu, window),
            _ => println!("Unknown E opcode: {:04X}", opcode),
        },
        0xB000..=0xBFFF => jump_to_v0_plus_address(nnn, cpu),
        0xF000..=0xFFFF => match opcode & 0x00FF {
            0x07 => get_delay_timer(x, cpu), // FX07 - Set VX to delay timer
            0x0A => wait_for_key(x, cpu, window),
            0x15 => set_delay_timer(x, cpu),
            0x18 => set_sound_timer(x, cpu), // FX18 - Set sound timer to VX
            0x1E => add_to_index_register(x, cpu), // FX1E - Add VX to I
            0x29 => set_font_location(x, cpu), // FX29 - Set I to font location
            0x33 => store_bcd(x, cpu),       // FX33 - Store BCD of VX at I
            0x55 => store_registers_to_memory(x, cpu), // FX55 - Store V0-VX in memory
            0x65 => load_registers_from_memory(x, cpu), // FX65 - Fill V0-VX from memory
            _ => println!("Unknown F opcode: {:04X}", opcode),
        },
        0xC000..=0xCFFF => set_random_number(x, n, cpu),
        _ => println!("Unknown opcode: {:04X}", opcode),
    }
}

fn set_index_register(nnn: u16, cpu: &mut CPU) {
    cpu.i = nnn;
}

fn draw_sprite(x: usize, y: usize, n: usize, cpu: &mut CPU) {
    let vx = cpu.v_registers[x] as usize;
    let vy = cpu.v_registers[y] as usize;

    cpu.v_registers[0xF] = 0; // Initialize collision flag

    for i in 0..n {
        let row = cpu.memory[cpu.i as usize + i];
        for j in 0..8 {
            let pixel = (row >> (7 - j)) & 1;
            let x_pos = (vx + j) % 64;
            let y_pos = (vy + i) % 32;
            let display_index = y_pos * 64 + x_pos;

            // Store original pixel value
            let original_pixel = cpu.display[display_index];

            // XOR the pixel
            cpu.display[display_index] ^= pixel;

            // Check if pixel was turned OFF (collision)
            if original_pixel == 1 && cpu.display[display_index] == 0 {
                cpu.v_registers[0xF] = 1; // Collision detected
            }
        }
    }
}

fn jump_to_v0_plus_address(nnn: u16, cpu: &mut CPU) {
    cpu.pc = cpu.v_registers[0] as u16 + nnn;
}

fn get_delay_timer(x: usize, cpu: &mut CPU) {
    cpu.v_registers[x] = cpu.delay_timer; // Copy delay timer TO the register
}

fn set_delay_timer(x: usize, cpu: &mut CPU) {
    cpu.delay_timer = cpu.v_registers[x]; // Copy register TO delay timer
}

fn set_sound_timer(x: usize, cpu: &mut CPU) {
    cpu.sound_timer = cpu.v_registers[x];
}

fn wait_for_key(x: usize, cpu: &mut CPU, window: &mut Window) {
    for (i, &key) in KEYS.iter().enumerate() {
        if window.is_key_down(key) {
            cpu.v_registers[x] = i as u8; // Store key in VX, not V0
            return;
        }
    }

    cpu.pc -= 2;
}

fn skip_next_instruction(x: usize, nn: u8, cpu: &mut CPU) {
    let vx = cpu.v_registers[x];

    if vx == nn {
        cpu.pc += 2;
    }
}

fn skip_next_instruction_if_not_equal(x: usize, nn: u8, cpu: &mut CPU) {
    let vx = cpu.v_registers[x];

    if vx != nn {
        cpu.pc += 2;
    }
}

fn skip_next_instruction_if_key_pressed(x: usize, cpu: &mut CPU, window: &mut Window) {
    let vx = cpu.v_registers[x];

    if vx < 16 && window.is_key_down(KEYS[vx as usize]) {
        cpu.pc += 2;
    }
}

fn skip_next_instruction_if_key_not_pressed(x: usize, cpu: &mut CPU, window: &mut Window) {
    let vx = cpu.v_registers[x];

    if vx < 16 && !window.is_key_down(KEYS[vx as usize]) {
        cpu.pc += 2;
    }
}

fn call_subroutine(address: u16, cpu: &mut CPU) {
    assert!(cpu.sp < cpu.stack.len(), "Stack overflow!");

    // Push current PC
    cpu.stack[cpu.sp] = cpu.pc;
    cpu.sp += 1;

    // Jump to subroutine
    cpu.pc = address;
}

fn return_from_subroutine(cpu: &mut CPU) {
    assert!(cpu.sp > 0, "Stack underflow!");

    // Pop return address
    cpu.sp -= 1;
    cpu.pc = cpu.stack[cpu.sp];
}

fn copy_register(x: usize, y: usize, cpu: &mut CPU) {
    cpu.v_registers[x] = cpu.v_registers[y];
}

fn subtract_register(x: usize, y: usize, cpu: &mut CPU) {
    cpu.v_registers[x] = cpu.v_registers[x].wrapping_sub(cpu.v_registers[y]);
}

fn reverse_subtract_registers(x: usize, y: usize, cpu: &mut CPU) {
    cpu.v_registers[x] = cpu.v_registers[y].wrapping_sub(cpu.v_registers[x]);
}

fn shift_right(x: usize, cpu: &mut CPU) {
    cpu.v_registers[0xF] = cpu.v_registers[x] & 1; // Store LSB in VF
    cpu.v_registers[x] >>= 1;
}

fn shift_left(x: usize, cpu: &mut CPU) {
    cpu.v_registers[0xF] = (cpu.v_registers[x] >> 7) & 1; // Store MSB in VF
    cpu.v_registers[x] <<= 1;
}

fn skip_if_registers_equal(x: usize, y: usize, cpu: &mut CPU) {
    if cpu.v_registers[x] == cpu.v_registers[y] {
        cpu.pc += 2; // Skip next instruction
    }
}

fn skip_if_registers_not_equal(x: usize, y: usize, cpu: &mut CPU) {
    if cpu.v_registers[x] != cpu.v_registers[y] {
        cpu.pc += 2; // Skip next instruction
    }
}

fn add_to_index_register(x: usize, cpu: &mut CPU) {
    cpu.i = cpu.i.wrapping_add(cpu.v_registers[x] as u16);
}

fn store_registers_to_memory(x: usize, cpu: &mut CPU) {
    for i in 0..=x {
        if (cpu.i as usize + i) < MEMORY_SIZE {
            cpu.memory[cpu.i as usize + i] = cpu.v_registers[i];
        }
    }
}

fn load_registers_from_memory(x: usize, cpu: &mut CPU) {
    for i in 0..=x {
        if (cpu.i as usize + i) < MEMORY_SIZE {
            cpu.v_registers[i] = cpu.memory[cpu.i as usize + i];
        }
    }
}

fn set_random_number(x: usize, nn: u8, cpu: &mut CPU) {
    let random_number: u8 = rand::random();
    cpu.v_registers[x] = random_number & nn;
}

fn add_registers(x: usize, y: usize, cpu: &mut CPU) {
    let result = cpu.v_registers[x] as u16 + cpu.v_registers[y] as u16;

    cpu.v_registers[0xF] = if result > 255 { 1 } else { 0 }; // Set carry flag
    cpu.v_registers[x] = (result & 0xFF) as u8; // Store lower 8 bits
}

fn store_bcd(x: usize, cpu: &mut CPU) {
    let value = cpu.v_registers[x];

    let hundreds = value / 100;
    let tens = (value % 100) / 10;
    let ones = value % 10;

    if (cpu.i as usize) < MEMORY_SIZE {
        cpu.memory[cpu.i as usize] = hundreds;
    }
    if (cpu.i as usize + 1) < MEMORY_SIZE {
        cpu.memory[cpu.i as usize + 1] = tens;
    }
    if (cpu.i as usize + 2) < MEMORY_SIZE {
        cpu.memory[cpu.i as usize + 2] = ones;
    }
}

fn set_font_location(x: usize, cpu: &mut CPU) {
    let digit = cpu.v_registers[x] & 0xF; // Ensure it's 0-F
    cpu.i = FONT_START_ADDRESS + (digit as u16 * 5);
}

fn or_registers(x: usize, y: usize, cpu: &mut CPU) {
    cpu.v_registers[x] |= cpu.v_registers[y];
}

fn and_registers(x: usize, y: usize, cpu: &mut CPU) {
    cpu.v_registers[x] &= cpu.v_registers[y];
}

fn xor_registers(x: usize, y: usize, cpu: &mut CPU) {
    cpu.v_registers[x] ^= cpu.v_registers[y];
}
