use crate::cpu_layer::{Address, Byte, CPU6502};
use std::{
    fmt,
    fs::read,
};


// TODO Potentially pull out the bus, display, lang, etc stuff out into a submodule of the machine_layer module.

#[derive(Clone, Copy)]
pub struct DisplayParams {
    width: u16,
    height: u16,
    refresh_rate: u32,
}

impl DisplayParams {
    pub fn width(&self) -> u16 {
        self.width
    }
    pub fn height(&self) -> u16 {
        self.height
    }
    pub fn refresh_rate(&self) -> u32 {
        self.refresh_rate
    }
}

/// Missile command used an RGB colour palette, but only
/// one bit per colour channel (R1G1B1).
#[derive(Debug, PartialEq)]
pub struct MissileCommandDisplayColour {
    pub red: bool,
    pub green: bool,
    pub blue: bool,
}

impl MissileCommandDisplayColour {
    pub fn to_rgba(&self) -> (u8, u8, u8, u8) {
        (
            if self.red { 0 } else { 255 }, 
            if self.green { 0 } else { 255 }, 
            if self.blue { 0 } else { 255 }, 
            255
        )
    }
}

#[derive(Clone, Copy)]
pub enum MissileCommandLanguage {
    ENGLISH = 0,
    FRENCH = 1,
    GERMAN = 2,
    SPANISH = 3,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct TrackballDisplacement {
    x: u8, // Note: must be restricted to 4 bits, otherwise it gets truncated to that width
    y: u8, // Note: must be restricted to 4 bits, otherwise it gets truncated to that width
}

impl Default for TrackballDisplacement {
    fn default() -> Self {
        Self {x: 0, y: 0}
    }
}

#[derive(Clone, Copy)]
pub struct Bus {
    memory: [Byte; 65536], // The 650X series can address 65K of memory
}

impl Bus {
    pub fn new() -> Self {
        Self {
            memory: [0; 65536],
        }
    }

    /// Writes a single byte to the given memory address.
    /// This handles all the Missile Command-specific quirks of memory access; including 
    /// folding the address down into the 0x7FFF range, and routing to MADSEL where appropriate.
    pub fn write_memory(&mut self, addr: Address, value: Byte) {
        // TODO Route to MADSEL depending on address
        // TODO Error (panic, probably) if attempting to write to ROM

        // Memory accesses are folded down into the first 0x7FFF bytes; the rest being a RAM mirror
        match addr & 0x7FFF {

            _ => self.memory[addr as usize] = value,
        }
    }

    /// Writes a chunk of memory
    /// Note: This is intended really only for initial loading of the memory (from a ROM file); as such, it does 
    /// not do the same checking of addresses that `write_memory()` does. Do not use this where you want an actually 
    /// accurate replication of how memory access worked in Missile Command.
    pub fn bulk_write_memory(&mut self, addr: Address, values: &Vec<Byte>) -> usize {
        let addr = addr as usize;
        let end_addr = addr + values.len();
        if end_addr > self.memory.len() {
            panic!("Values would overrun the memory buffer!");
        } else {
            for (a, v) in values.iter().enumerate() {
                self.memory[addr + a] = *v;
            }
        }
        end_addr
    }

    /// Reads a single byte from the given memory address.
    /// This handles all the Missile Command-specific quirks of memory access; including 
    /// folding the address down into the 0x7FFF range, and routing to MADSEL where appropriate.
    pub fn read_memory(&self, addr: Address) -> Byte {
        // TODO Route to MADSEL depending on address
        self.memory[addr as usize]
    }

    /// Reads memory bytes from the given range. The start and end are included.
    /// Note: This is intended really only for debugging; as such, it does 
    /// not do the same checking of addresses that `read_memory()` does. Do not use this where you want an actually 
    /// accurate replication of how memory access worked in Missile Command. Notably, it does not 
    /// replicate the MADSEL handling.
    pub fn read_memory_range(&self, addr_start: Address, addr_end: Address) -> &[Byte] {
        &self.memory[addr_start as usize..(addr_end as usize + 1)]
    }
}

pub struct MachineMissileCommand {
    cpu: CPU6502,
    rom_end_addr: usize,
    display_info: DisplayParams,
    bus: Bus,
    clock_speed_hz: u32,
}

impl MachineMissileCommand {
    pub fn new() -> Self {
        Self {
            cpu: CPU6502::new(),
            rom_end_addr: 0,
            display_info: DisplayParams {
                width: 256,
                height: 231,
                refresh_rate: 60,
            },
            bus: Bus::new(),
            clock_speed_hz: 1_250_000,    // Missile Command CPU was clocked to 1.25MHz (compared to 6502 baseline of 1MHz)
        }
    }

    pub fn display_params(&self) -> DisplayParams {
        self.display_info
    }

    /// Loads the given file into memory at the location the machine requires (which is generally machine-dependent)
    pub fn load_rom(&mut self, rom_file: &str, start_addr: u16) {
        println!("Loading ROM...");
        let bytes = read(rom_file).expect("ROM File could not be read!");
        self.rom_end_addr = self.bus.bulk_write_memory(start_addr, &bytes);
        self.cpu.restart(&self.bus);
        println!(
            "{:#06x} bytes of ROM loaded, starting at address {:#06x}...",
            bytes.len(),
            start_addr
        );
    }

    /// Runs one frame of the emulation, keeping the cycle time roughly the same as the real cpu. In short, 
    /// it runs one frame's worth of instructions in the CPU, including handling any NMIs or IRQs.
    /// Note that this means it is the caller's responsibility to ensure the framerate is kept to the value 
    /// required. 
    /// Returns whether the program is complete.
    pub fn run_frame(&mut self, execute_mode: bool, include_disassembly: bool) -> bool {
        false
    }

    /// Returns the pixels in the frame buffer.
    /// The buffer has dimensions of the display width * display height.
    /// This is a non-trivial endeavour for Missile Command, since the
    /// VRAM resides in two different parts of memory, and is stored in two different formats!
    /// See https://6502disassembly.com/va-missile-command/MissileCommand.html for further information.
    /// XXX This maybe should return an iterator instead of a vec, since all we'll be doing is iterating over it. Profile it.
    /// TODO This should go on the Bus instead
    pub fn frame_buffer(&self) -> Vec<MissileCommandDisplayColour> {
        // Grab our array slices; references keeps the memory impact relatively small, whilst also allowing us not to
        // have to call `read_memory` numerous times later (though those calls would likely be inlined anyway).
        let third_bit_last_32_lines = self.bus.read_memory_range(0x0200, 0x05FF);
        let main_vram = self.bus.read_memory_range(0x0640, 0x3FFF);
        let palette = self.bus.read_memory_range(0x4B00, 0x4B07);

        let pixels_per_bit = 4;
        let pixel_number_last_16 = (self.display_info.height - 16) * self.display_info.width;
        let pixel_number_last_32 = (self.display_info.height - 32) * self.display_info.width;
        let mut colours: Vec<MissileCommandDisplayColour> = Vec::new();

        for row in 0..self.display_info.height {
            let lines_from_end = self.display_info.height - row - 1; // row is zero-based!
            for col in 0..self.display_info.width {
                // Index bits are packed into the bytes like so: ABCDabcd --> 00000Aa0, 00000Bb0, etc
                // with the LSB coming from the `third_bit_last_32_lines` if we're in the final 32 lines
                let pixel_number = row * self.display_info.width + col;
                let byte = main_vram[(pixel_number / pixels_per_bit) as usize];
                let offset = pixel_number % pixels_per_bit;
                // Note the parenthesising here; without it, the order of operations gets wonky (the shift left gets applied to the
                // "& 1" not the "offset & 1")
                let mut palette_index =
                    (((byte >> offset) & 1) << 1) | (((byte >> offset + 4) & 1) << 2);

                // The data for the last 32 lines is arranged slightly annoyingly; first 16 are in even bytes,
                // last 16 are in the odd bytes. So we need to index into the vec a little weirdly
                if lines_from_end < 16 {
                    let byte_number = ((pixel_number - pixel_number_last_16) / 8) * 2 + 1;
                    let lsb_byte = third_bit_last_32_lines[byte_number as usize];
                    let offset_in_byte = col % 8;
                    palette_index |= (lsb_byte >> offset_in_byte) & 1;
                } else if lines_from_end < 32 {
                    let byte_number = ((pixel_number - pixel_number_last_32) / 8) * 2;
                    let lsb_byte = third_bit_last_32_lines[byte_number as usize];
                    let offset_in_byte = col % 8;
                    palette_index |= (lsb_byte >> offset_in_byte) & 1;
                }

                let palette_entry = palette[palette_index as usize] & 0b00001110;
                colours.push(MissileCommandDisplayColour {
                    red: (palette_entry >> 3) & 1 > 0,
                    green: (palette_entry >> 2) & 1 > 0,
                    blue: (palette_entry >> 1) & 1 > 0,
                });
            }
        }
        colours
    }
}

impl fmt::Debug for MachineMissileCommand {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "cpu info: {:?}
            Display width, height: {}, {}",
            self.cpu, self.display_info.width, self.display_info.height
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correct_basic_palette_indexing() {
        let mut machine = MachineMissileCommand::new();
        // Initialise the colour palette
        let palette: Vec<Byte> = vec![
            0b00001110, 0b00001000, 0b00001000, 0b00000010, 0b00000010, 0b00000100, 0b00000100,
        ];
        machine.bus.bulk_write_memory(0x4B00, &palette);
        // Now insert the pixel colour indexes; first pixel on each of the first few rows
        // Each one indexes a different colour in our palette.
        machine.bus.write_memory(0x0640, 0b00000000);
        machine.bus.write_memory(0x0640 + 256 / 4, 0b00000001);
        machine.bus.write_memory(0x0640 + 512 / 4, 0b00010000);
        machine.bus.write_memory(0x0640 + 768 / 4, 0b00010011);

        let pixels = machine.frame_buffer();
        assert_eq!(
            MissileCommandDisplayColour {
                red: true,
                green: true,
                blue: true
            },
            pixels[0]
        );
        assert_eq!(
            MissileCommandDisplayColour {
                red: true,
                green: false,
                blue: false
            },
            pixels[256]
        );
        assert_eq!(
            MissileCommandDisplayColour {
                red: false,
                green: false,
                blue: true
            },
            pixels[512]
        );
        assert_eq!(
            MissileCommandDisplayColour {
                red: false,
                green: true,
                blue: false
            },
            pixels[768]
        );
        assert_eq!(
            MissileCommandDisplayColour {
                red: true,
                green: false,
                blue: false
            },
            pixels[769]
        );
    }

    #[test]
    fn correct_palette_indexing_for_last_32_lines() {
        let mut machine = MachineMissileCommand::new();
        // Initialise the colour palette
        let palette: Vec<Byte> = vec![
            0b00001110, 0b00001000, 0b00001000, 0b00001000, 0b00000010, 0b00000100, 0b00000100,
            0b00000010,
        ];
        machine.bus.bulk_write_memory(0x4B00, &palette);
        // Now insert the pixel colour indexes; first pixel on each of the first few rows
        // Each one indexes a different colour in our palette.
        machine
            .bus
            .write_memory(0x0640 + (256 * 199) / 4, 0b00000001); // 2
        machine
            .bus
            .write_memory(0x0640 + (256 * 199 + 128) / 4, 0b00010000); // 4
        machine
            .bus
            .write_memory(0x0640 + (256 * 215) / 4, 0b00010001); // 6
        machine
            .bus
            .write_memory(0x0640 + (256 * 215 + 128) / 4, 0b00000001); // 2

        // This memory block contains the third-bits of the last 32 lines
        machine.bus.write_memory(0x0200, 0b00000000); // first one on the 32nd line from the end
        machine.bus.write_memory(0x0220, 0b00000001); // centre of the 32nd line from the end
        machine.bus.write_memory(0x0201, 0b00000001); // first one on the 16th line from the end
        machine.bus.write_memory(0x0221, 0b00000001); // centre of the 16th line from the end

        let pixels = machine.frame_buffer();
        assert_eq!(
            MissileCommandDisplayColour {
                red: true,
                green: false,
                blue: false
            },
            pixels[256 * 199]
        );
        assert_eq!(
            MissileCommandDisplayColour {
                red: false,
                green: true,
                blue: false
            },
            pixels[256 * 199 + 128]
        );
        assert_eq!(
            MissileCommandDisplayColour {
                red: false,
                green: false,
                blue: true
            },
            pixels[256 * 215]
        );
        assert_eq!(
            MissileCommandDisplayColour {
                red: true,
                green: false,
                blue: false
            },
            pixels[256 * 215 + 128]
        );
    }
}
