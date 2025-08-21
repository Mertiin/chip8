use minifb::{Key, Window, WindowOptions};
use std::fs;
use std::thread;
use std::time::Duration;
use std::env;

mod cpu;
mod instruction;

use cpu::{CPU, MEMORY_SIZE, PROGRAM_START};
use instruction::decode_opcode;

const DEFAULT_ROM_PATH: &str = "roms/snake.ch8";
const INSTRUCTIONS_PER_FRAME: usize = 10; // 10 instructions per frame

fn main() {
    let mut cpu = CPU::new();
    cpu.shift_uses_vy = true;

    // Get ROM path from command line arguments or use default
    let rom_path = env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_ROM_PATH.to_string());

    let mut window = Window::new(
        "CHIP-8 Emulator",
        64 * 8, // Scale up 8x for visibility
        32 * 8,
        WindowOptions::default(),
    )
    .unwrap();

    let rom = match load_rom(&rom_path) {
        Ok(rom) => rom,
        Err(e) => {
            println!("Error loading ROM '{}': {:?}", rom_path, e);
            println!("Usage: chip8.exe [rom_file]");
            println!("If no ROM file is specified, will try to load '{}'", DEFAULT_ROM_PATH);
            return;
        }
    };

    for (i, &byte) in rom.iter().enumerate() {
        cpu.memory[PROGRAM_START as usize + i] = byte;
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
