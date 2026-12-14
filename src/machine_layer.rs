use crate::emulator_layer::CPU6502;
use std::fs::read;

pub struct DisplayParams {
    width: u16,
    height: u16,
    bits_per_pixel: u8,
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
            display_info: DisplayParams { width: 256, height: 231, bits_per_pixel: 2 }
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

    pub fn frame_buffer(&self) {
        
    }
}