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

struct CPU {
    memory: [u8; MEMORY_SIZE], // 4KB memory
    v_registers: [u8; 16],     // V0-VF registers
    pc: u16,                   // Program counter
    sp: u16,                    // Stack pointer
    i: u16,                    // Index register
    delay_timer: u8,           // Delay timer
    sound_timer: u8,           // Sound timer
    display: [u8; 64 * 32],    // 64x32 display
}

fn main() {
    let mut cpu = CPU {
        memory: [0u8; MEMORY_SIZE],
        v_registers: [0u8; 16],
        pc: PROGRAM_START,
        sp: 0xEA0,  // ✅ Start stack in high memory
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

    while window.is_open() && !window.is_key_down(Key::Escape) {
        // Execute only a few instructions per frame
        if cpu.pc >= 4096 {  // Check against total memory, not just ROM size
            println!("PC out of bounds: 0x{:04X}", cpu.pc);
            break;
        }

        let opcode =
            ((cpu.memory[cpu.pc as usize] as u16) << 8) | cpu.memory[cpu.pc as usize + 1] as u16;
        cpu.pc += 2;

        execute_instruction(opcode, &mut cpu, &mut window);

        // Decrement timers at 60Hz (every frame)
        if cpu.delay_timer > 0 {
            cpu.delay_timer -= 1;
        }
        if cpu.sound_timer > 0 {
            cpu.sound_timer -= 1;
        }

        // Update the display buffer to the window
        let display_buffer: Vec<u32> = cpu
            .display
            .iter()
            .map(|&pixel| if pixel != 0 { 0xFFFFFF } else { 0x000000 })
            .collect();

        window.update_with_buffer(&display_buffer, 64, 32).unwrap();

        // Control the frame rate
        thread::sleep(Duration::from_millis(8));
    }
}

fn load_rom(rom_path: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let data = fs::read(rom_path)?;

    if data.len() > MEMORY_SIZE {
        return Err("File too large to load into memory".to_string().into());
    }

    Ok(data)
}

fn execute_instruction(opcode: u16, cpu: &mut CPU, window: &mut Window) {
    println!("PC: 0x{:04X}, opcode: 0x{:04X}", cpu.pc - 2, opcode); // Add this
    match opcode {
        0x00E0 => clear_display(cpu),
        0x00EE => return_from_subroutine(cpu), // Add this line
        0x1000..=0x1FFF => jump_to_address(opcode, cpu),
        0x2000..=0x2FFF => call_subroutine(opcode, cpu),
        0x3000..=0x3FFF => skip_next_instruction(opcode, cpu),
        0x4000..=0x4FFF => skip_next_instruction_if_not_equal(opcode, cpu),
        0x5000..=0x5FFF => skip_if_registers_equal(opcode, cpu),
        0x6000..=0x6FFF => set_register_immediate(opcode, cpu),
        0x7000..=0x7FFF => add_to_register(opcode, cpu),
        0x9000..=0x9FFF => skip_if_registers_not_equal(opcode, cpu),
        0x8000..=0x8FFF => match opcode & 0x000F {
            0x0 => copy_register(opcode, cpu),
            0x1 => or_registers(opcode, cpu),
            0x2 => and_registers(opcode, cpu),
            0x3 => xor_registers(opcode, cpu),
            0x4 => add_registers(opcode, cpu), // 8XY4 - VX = VX + VY (with carry)
            0x5 => subtract_register(opcode, cpu), // VX = VX - VY
            0x6 => shift_right(opcode, cpu),
            0x7 => reverse_subtract_registers(opcode, cpu), // VX = VY
            0xE => shift_left(opcode, cpu),
            _ => println!("Unknown 8 opcode: {:04X}", opcode),
        },
        0xA000..=0xAFFF => set_index_register(opcode, cpu),
        0xD000..=0xDFFF => draw_sprite(opcode, cpu),
        0xE000..=0xEFFF => match opcode & 0x00FF {
            0x9E => skip_next_instruction_if_key_pressed(opcode, cpu, window),
            0xA1 => skip_next_instruction_if_key_not_pressed(opcode, cpu, window),
            _ => println!("Unknown E opcode: {:04X}", opcode),
        },
        0xB000..=0xBFFF => jump_to_v0_plus_address(opcode, cpu),
        0xF000..=0xFFFF => match opcode & 0x00FF {
            0x07 => get_delay_timer(opcode, cpu), // FX07 - Set VX to delay timer
            0x0A => wait_for_key(opcode, cpu, window),
            0x15 => set_delay_timer(opcode, cpu),
            0x18 => set_sound_timer(opcode, cpu), // FX18 - Set sound timer to VX
            0x1E => add_to_index_register(opcode, cpu), // FX1E - Add VX to I
            0x29 => set_font_location(opcode, cpu), // FX29 - Set I to font location
            0x33 => store_bcd(opcode, cpu),       // FX33 - Store BCD of VX at I
            0x55 => store_registers_to_memory(opcode, cpu), // FX55 - Store V0-VX in memory
            0x65 => load_registers_from_memory(opcode, cpu), // FX65 - Fill V0-VX from memory
            _ => println!("Unknown F opcode: {:04X}", opcode),
        },
        0xC000..=0xCFFF => set_random_number(opcode, cpu),
        _ => println!("Unknown opcode: {:04X}", opcode),
    }
}

fn clear_display(cpu: &mut CPU) {
    for pixel in cpu.display.iter_mut() {
        *pixel = 0;
    }
}

fn set_register_immediate(opcode: u16, cpu: &mut CPU) {
    // println!("set_register_immediate");
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let nn = opcode & 0x00FF;

    cpu.v_registers[x] = nn as u8;
}

fn set_index_register(opcode: u16, cpu: &mut CPU) {
    let nnn = opcode & 0x0FFF;
    cpu.i = nnn;
    // println!("Set I to 0x{:03X}", nnn);
}

fn draw_sprite(opcode: u16, cpu: &mut CPU) {
    let vx = cpu.v_registers[((opcode & 0x0F00) >> 8) as usize] as usize;
    let vy = cpu.v_registers[((opcode & 0x00F0) >> 4) as usize] as usize;
    let n = (opcode & 0x000F) as usize;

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

fn jump_to_address(opcode: u16, cpu: &mut CPU) {
    let nnn = opcode & 0x0FFF;
    cpu.pc = nnn;
    // println!("Jump to 0x{:03X}", nnn);
}

fn jump_to_v0_plus_address(opcode: u16, cpu: &mut CPU) {
    let nnn = opcode & 0x0FFF;
    cpu.pc = cpu.v_registers[0] as u16 + nnn;
}

fn get_delay_timer(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    cpu.v_registers[x] = cpu.delay_timer; // Copy delay timer TO the register
}

fn set_delay_timer(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    cpu.delay_timer = cpu.v_registers[x]; // Copy register TO delay timer
}

fn set_sound_timer(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    cpu.sound_timer = cpu.v_registers[x];
}

fn wait_for_key(opcode: u16, cpu: &mut CPU, window: &mut Window) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    for (i, &key) in KEYS.iter().enumerate() {
        if window.is_key_down(key) {
            cpu.v_registers[x] = i as u8;  // Store key in VX, not V0
            return;
        }
    }

    cpu.pc -= 2;
}

fn skip_next_instruction(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let nn = (opcode & 0x00FF) as u8;
    let vx = cpu.v_registers[x];

    if vx == nn {
        cpu.pc += 2;
    }
}

fn skip_next_instruction_if_not_equal(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let nn = (opcode & 0x00FF) as u8;
    let vx = cpu.v_registers[x];

    if vx != nn {
        cpu.pc += 2;
    }
}

fn skip_next_instruction_if_key_pressed(opcode: u16, cpu: &mut CPU, window: &mut Window) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let vx = cpu.v_registers[x];

    if vx < 16 && window.is_key_down(KEYS[vx as usize]) {
        cpu.pc += 2;
    }
}

fn skip_next_instruction_if_key_not_pressed(opcode: u16, cpu: &mut CPU, window: &mut Window) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let vx = cpu.v_registers[x];

    if vx < 16 && !window.is_key_down(KEYS[vx as usize]) {
        cpu.pc += 2;
    }
}

fn add_to_register(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let nn = (opcode & 0x00FF) as u8;
    let vx = cpu.v_registers[x];

    // Use wrapping_add to prevent ALL overflow panics
    cpu.v_registers[x] = vx.wrapping_add(nn);
}

fn call_subroutine(opcode: u16, cpu: &mut CPU) {
    let nnn = opcode & 0x0FFF;

    // Save current PC on stack
    cpu.memory[cpu.sp as usize] = (cpu.pc >> 8) as u8;
    cpu.memory[cpu.sp as usize + 1] = cpu.pc as u8;

    // Use wrapping_add to prevent stack pointer overflow
    cpu.sp = cpu.sp.wrapping_add(2);

    // Jump to subroutine
    cpu.pc = nnn;

    // println!("Call subroutine at 0x{:03X}", nnn);
}

fn return_from_subroutine(cpu: &mut CPU) {
    // Pop return address from stack
    cpu.sp = cpu.sp.wrapping_sub(2);
    let high_byte = cpu.memory[cpu.sp as usize] as u16;
    let low_byte = cpu.memory[cpu.sp as usize + 1] as u16;
    cpu.pc = (high_byte << 8) | low_byte;

    println!("Return from subroutine to 0x{:04X}", cpu.pc);
}

fn copy_register(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let y = ((opcode & 0x00F0) >> 4) as usize;
    cpu.v_registers[x] = cpu.v_registers[y];
}

fn subtract_register(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let y = ((opcode & 0x00F0) >> 4) as usize;
    cpu.v_registers[x] = cpu.v_registers[x].wrapping_sub(cpu.v_registers[y]);
}

fn reverse_subtract_registers(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let y = ((opcode & 0x00F0) >> 4) as usize;
    cpu.v_registers[x] = cpu.v_registers[y].wrapping_sub(cpu.v_registers[x]);
}

fn shift_right(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    cpu.v_registers[0xF] = cpu.v_registers[x] & 1; // Store LSB in VF
    cpu.v_registers[x] >>= 1;
}

fn shift_left(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    cpu.v_registers[0xF] = (cpu.v_registers[x] >> 7) & 1; // Store MSB in VF
    cpu.v_registers[x] <<= 1;
}

fn skip_if_registers_equal(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let y = ((opcode & 0x00F0) >> 4) as usize;

    if cpu.v_registers[x] == cpu.v_registers[y] {
        cpu.pc += 2; // Skip next instruction
    }
}

fn skip_if_registers_not_equal(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let y = ((opcode & 0x00F0) >> 4) as usize;

    if cpu.v_registers[x] != cpu.v_registers[y] {
        cpu.pc += 2; // Skip next instruction
    }
}

fn add_to_index_register(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    cpu.i = cpu.i.wrapping_add(cpu.v_registers[x] as u16);
}

fn store_registers_to_memory(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;

    for i in 0..=x {
        if (cpu.i as usize + i) < MEMORY_SIZE {
            cpu.memory[cpu.i as usize + i] = cpu.v_registers[i];
        }
    }
}

fn load_registers_from_memory(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;

    for i in 0..=x {
        if (cpu.i as usize + i) < MEMORY_SIZE {
            cpu.v_registers[i] = cpu.memory[cpu.i as usize + i];
        }
    }
}

fn set_random_number(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let nn = (opcode & 0x00FF) as u8;

    let random_number: u8 = rand::random();
    cpu.v_registers[x] = random_number & nn;
}

fn add_registers(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let y = ((opcode & 0x00F0) >> 4) as usize;

    let result = cpu.v_registers[x] as u16 + cpu.v_registers[y] as u16;

    cpu.v_registers[0xF] = if result > 255 { 1 } else { 0 }; // Set carry flag
    cpu.v_registers[x] = (result & 0xFF) as u8; // Store lower 8 bits
}

fn store_bcd(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let value = cpu.v_registers[x];

    let hundreds = value / 100;
    let tens = (value % 100) / 10;
    let ones = value % 10;

    if (cpu.i as usize + 0) < MEMORY_SIZE {
        cpu.memory[cpu.i as usize + 0] = hundreds;
    }
    if (cpu.i as usize + 1) < MEMORY_SIZE {
        cpu.memory[cpu.i as usize + 1] = tens;
    }
    if (cpu.i as usize + 2) < MEMORY_SIZE {
        cpu.memory[cpu.i as usize + 2] = ones;
    }
}

fn set_font_location(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let digit = cpu.v_registers[x] & 0xF; // Ensure it's 0-F
    cpu.i = FONT_START_ADDRESS + (digit as u16 * 5);
}

fn or_registers(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let y = ((opcode & 0x00F0) >> 4) as usize;

    cpu.v_registers[x] |= cpu.v_registers[y];
}

fn and_registers(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let y = ((opcode & 0x00F0) >> 4) as usize;

    cpu.v_registers[x] &= cpu.v_registers[y];
}

fn xor_registers(opcode: u16, cpu: &mut CPU) {
    let x = ((opcode & 0x0F00) >> 8) as usize;
    let y = ((opcode & 0x00F0) >> 4) as usize;

    cpu.v_registers[x] ^= cpu.v_registers[y];
}
