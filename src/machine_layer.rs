use crate::emulator_layer::CPU6502;
use std::fs::read;

pub struct DisplayParams {
    width: u16,
    height: u16,
}

/// Missile command used an RGB colour palette, but only 
/// one bit per colour channel (R1G1B1).
pub struct MissileCommandDisplayColour {
    red: bool,
    green: bool,
    blue: bool,
}

pub struct MachineMissileCommand {
    processor: CPU6502,
    rom_end_addr: usize,
    display_info: DisplayParams,
}

impl MachineMissileCommand {
    pub fn new() -> Self {
        Self {
            processor: CPU6502::new(),
            rom_end_addr: 0,
            display_info: DisplayParams { width: 256, height: 231 }
        }
    }

    /// Loads the given file into memory at the location the machine requires (which is generally machine-dependent)
    pub fn load_rom(&mut self, rom_file: &str, start_addr: u16) -> () {
        println!("Loading ROM...");
        let bytes = read(rom_file).expect("ROM File could not be read!");
        self.rom_end_addr = self.processor.bulk_write_memory(start_addr, &bytes);
        self.processor.set_execution_address(start_addr);
        println!("{:#06x} bytes of ROM loaded, starting at address {:#06x}...", bytes.len(), start_addr);
    }

    pub fn run_machine(&mut self, init_pc: u16, execute_mode: bool, include_disassembly: bool) {
        println!("File is {} bytes long", self.rom_end_addr);
        println!("Running processor from {:#06x} until address {:#06x}...", init_pc, self.rom_end_addr);
        self.processor.set_execution_address(init_pc);
        while !self.processor.execution_complete(self.rom_end_addr) {
            self.processor.run_instruction(execute_mode, include_disassembly);
        }
    }

    /// Returns the pixels in the frame buffer.
    /// The buffer has dimensions of the display width * display height.
    /// This is a non-trivial endeavour for Missile Command, since the 
    /// VRAM resides in two different parts of memory, and is stored in two different formats!
    /// See https://6502disassembly.com/va-missile-command/MissileCommand.html for further information.
    pub fn frame_buffer(&self) -> Vec<MissileCommandDisplayColour> {
        let third_bit_last_32_lines = self.processor.read_memory_range(0x0200, 0x05FF);
        let main_vram = self.processor.read_memory_range(0x0640, 0x3FFF);
        let palette = self.processor.read_memory_range(0x4B00, 0x4B07);
        let pixels_per_bit = 4;
        let mut colours: Vec<MissileCommandDisplayColour> = Vec::new();
        for byte in main_vram {
            // Index bits are packed into the bytes like so: ABCDabcd --> 00000Aa0, 00000Bb0, etc
            for offset in 0..pixels_per_bit {
                let index: u8 = ((byte >> offset) & 1 << 1) | ((byte >> offset+4) & 1 << 2);
                let palette_entry = palette[index as usize] & 0b00000111;
                colours.push(MissileCommandDisplayColour { 
                    red: (palette_entry >> 2) & 1 > 0, 
                    green: (palette_entry >> 1) & 1 > 0, 
                    blue: palette_entry & 1 > 0 
                });
            }
        }
        colours
        // TODO If in final 32 lines, add the 3rd bit to the index
    }
}