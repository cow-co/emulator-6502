use crate::cpu_layer::{Address, Byte, CPU6502};
use std::{fmt, fs::read};

// TODO Potentially pull out the bus, display, lang, etc stuff out into a submodule of the machine_layer module.

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct DisplayParams {
    width: u16,
    height: u16,
    scanlines: u32,
    refresh_rate: u32,
    vblank_start_scanline: u32,
}

impl fmt::Debug for DisplayParams {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Dimensions: {}x{} ({} scanlines)
        Refresh rate: {}",
            self.width, self.height, self.scanlines, self.refresh_rate
        )
    }
}

impl DisplayParams {
    pub fn width(&self) -> u16 {
        self.width
    }
    pub fn height(&self) -> u16 {
        self.height
    }
    pub fn scanlines(&self) -> u32 {
        self.scanlines
    }
    pub fn refresh_rate(&self) -> u32 {
        self.refresh_rate
    }
    pub fn vblank_start_scanline(&self) -> u32 {
        self.vblank_start_scanline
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
            255,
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TrackballDisplacement {
    x: u8, // Note: must be restricted to 4 bits, otherwise it gets truncated to that width
    y: u8, // Note: must be restricted to 4 bits, otherwise it gets truncated to that width
}

impl Default for TrackballDisplacement {
    fn default() -> Self {
        Self { x: 0, y: 0 }
    }
}

#[derive(Debug, Clone)]
struct MemoryAccessError;

impl fmt::Display for MemoryAccessError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Invalid memory access!")
    }
}

#[derive(Clone, Copy)]
pub struct Bus {
    memory: [Byte; 65536], // The 650X series can address 65K of memory
    pub madsel_active: bool,
    pub irq_pending: bool,
    pub watchdog_counter: u32,
    pub is_in_vblank: bool,
}

impl Bus {
    pub fn new() -> Self {
        Self {
            memory: [0; 65536],
            madsel_active: false,
            irq_pending: false,
            watchdog_counter: 0,
            is_in_vblank: false,
        }
    }

    /// Writes a single byte to the given memory address.
    /// This handles all the Missile Command-specific quirks of memory access; including
    /// folding the address down into the 0x7FFF range (only the low 15 bits of addresses are actually used),
    /// and routing to MADSEL where appropriate.
    pub fn write_memory(&mut self, addr: Address, value: Byte) {
        if self.madsel_active && addr >= 0x1900 {
            self.write_madsel(addr, value);
        } else {
            // Memory accesses are folded down into the first 0x7FFF bytes; the rest being a RAM mirror
            match addr & 0x7FFF {
                // Watchdog circuit reset
                0x4C00 => {
                    self.watchdog_counter = 0;
                    self.memory[addr as usize] = value;
                }
                // Acknowledge interrupt
                0x4D00 => {
                    self.irq_pending = false;
                    self.memory[addr as usize] = value;
                }
                0x5000..0x7FFF => {
                    // TODO unit test for this
                    panic!("Attempted to write to ROM!");
                },
                _ => {
                    self.memory[addr as usize] = value;
                },
            }
        }
    }

    /// Note: we don't populate a cached framebuffer here because (according to https://6502disassembly.com/va-missile-command/videomem.html)
    /// some writes to VRAM may _not_ go via MADSEL.
    fn write_madsel(&mut self, addr: Address, value: Byte) {
        // TODO unit test for this
        // TODO Handle the vertical flip if the flip flag is set
        // Note: the Y coordinate is counted from the bottom upwards (contrary to most modern screen coord systems)
        // but VRAM is laid out with the top of the screen first in memory.
        // In MADSEL mode, addressing treats the VRAM as though it is one byte per pixel, whereas in reality it's packed as 4 pixels per byte.
        let bit_0 = (value >> 7) & 1;
        let bit_1 = (value >> 6) & 1;
        let byte_index = ((addr - 0x1900) / 4) + 0x0640;
        let offset_in_byte = (addr - 0x1900) % 4;
        let mask = (bit_1 << (4 + offset_in_byte)) | (bit_0 << offset_in_byte);
        self.memory[byte_index as usize] = self.memory[byte_index as usize] & mask;

        // Bottom 32 scanlines have an extra bit; the other scanlines always have this bit set to zero
        // In this area of memory, values are packed as 8 pixels per byte
        if addr >= 0xE000 {
            let byte_index = (addr - 0xE000) + 0x0200;
            let offset_in_byte = (addr - 0xE000) % 8;
            let bit_2 = (value >> 5) & 1;
            self.memory[byte_index as usize] = self.memory[byte_index as usize] & (bit_2 << offset_in_byte);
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
    /// folding the address down into the 0x7FFF range (only the low 15 bits of addresses are actually used),
    /// and routing to MADSEL where appropriate.
    pub fn read_memory(&self, addr: Address) -> Byte {
        // Memory accesses are folded down into the first 0x7FFF bytes; the rest being a RAM mirror
        let addr = addr & 0x7FFF;
        if self.madsel_active && addr >= 0x1900 {
            return self.read_madsel(addr);
        }
        self.memory[addr as usize]
    }

    /// MADSEL presents a linearised view of the VRAM, rather than the "true" packed state it 
    /// actually has in memory. This simplifies per-pixel access, though is slower for bulk access.
    /// See https://6502disassembly.com/va-missile-command/videomem.html
    fn read_madsel(&self, addr: Address) -> Byte {
        // TODO unit test for this
        // Note: the Y coordinate is counted from the bottom upwards (contrary to most modern screen coord systems)
        // but VRAM is laid out with the top of the screen first in memory.
        // In MADSEL mode, addressing treats the VRAM as though it is one byte per pixel, whereas in reality it's packed as 4 pixels per byte.
        let byte_index = ((addr - 0x1900) / 4) + 0x0640;
        let offset_in_byte = (addr - 0x1900) % 4;
        let byte = self.memory[byte_index as usize];
        let bit_0 = (byte >> offset_in_byte) & 1;
        let bit_1 = (byte >> (offset_in_byte + 4)) & 1;

        // Bottom 32 scanlines have an extra bit; the other scanlines always have this bit set to zero
        // In this area of memory, values are packed as 8 pixels per byte
        let bit_2 = if addr >= 0xE000 {
            let byte_index = ((addr - 0xE000) / 8) + 0x0200;
            let offset_in_byte = (addr - 0xE000) % 8;
            let byte = self.memory[byte_index as usize];
            (byte >> offset_in_byte) & 1
        } else {
            0
        };
        // TODO Handle the vertical flip if the flip flag is set
        (bit_0 << 7) | (bit_1 << 6) | (bit_2 << 5)
    }

    /// Reads memory bytes from the given range. The start and end are included.
    /// Note: This is intended really only for debugging; as such, it does
    /// not do the same checking of addresses that `read_memory()` does. Do not use this where you want an actually
    /// accurate replication of how memory access worked in Missile Command. Notably, it does not
    /// replicate the MADSEL handling.
    pub fn read_memory_range(&self, addr_start: Address, addr_end: Address) -> &[Byte] {
        &self.memory[addr_start as usize..(addr_end as usize + 1)]
    }

    /// Reads an instruction from memory.
    /// Essentially the same as `read_memory()`, except this enables/disables MADSEL 
    /// as appropriate for the instruction.
    /// See https://6502disassembly.com/va-missile-command/videomem.html for more on MADSEL.
    pub fn load_instruction(&mut self, addr: Address) -> Byte {
        let opcode = self.read_memory(addr);
        self.madsel_active = opcode == 0x81 || opcode == 0xA1;
        opcode
    }

    /// Gets the framebuffer as a linear sequence of colours.
    /// This resolves the palette indices, and formats the framebuffer with Y=0 at the top (scanline 231) 
    /// rather than the Missile Command bottom-up coordinate system. This is to be in keeping with modern 
    /// screen coord systems.
    pub fn get_framebuffer(&self, width: u16, height: u16) -> Vec<MissileCommandDisplayColour> {
        let mut buffer: Vec<MissileCommandDisplayColour> = Vec::new();
        let palette = self.read_memory_range(0x4B00, 0x4B07);
        for y in 0..height {
            for x in 0..width {
                let index = y * width + x;
                let base = 0x1900;
                let palette_index = self.read_madsel(index + base);
                let palette_colour = palette[(palette_index >> 5) as usize];
                buffer.push(MissileCommandDisplayColour { 
                    red: (palette_colour & 0b0001000) > 0, 
                    green: (palette_colour & 0b0000100) > 0, 
                    blue:  (palette_colour & 0b0000010) > 0
                });
            }
        }
        buffer
    }
}

pub struct MachineMissileCommand {
    cpu: CPU6502,
    rom_end_addr: usize,
    display_info: DisplayParams,
    bus: Bus,
    clock_speed_hz: u32,
    cycles_remaining: i32, // Number of cycles we've over-/under-shot for each scanline; this is how we ensure we keep as close as possible to real timings
    watchdog_reboot_count: u32, // Missile Command reboots the system if the watchdog counter reaches this value.
}

impl MachineMissileCommand {
    pub fn new() -> Self {
        Self {
            cpu: CPU6502::new(),
            rom_end_addr: 0,
            display_info: DisplayParams {
                width: 256,
                height: 231,
                scanlines: 262,
                refresh_rate: 60,
                vblank_start_scanline: 231,
            },
            bus: Bus::new(),
            clock_speed_hz: 1_250_000, // Missile Command CPU was clocked to 1.25MHz (compared to 6502 baseline of 1MHz)
            cycles_remaining: 0,
            watchdog_reboot_count: 8,
        }
    }

    pub fn display_params(&self) -> DisplayParams {
        self.display_info
    }

    pub fn reset_machine(&mut self) {
        self.bus.irq_pending = false;
        self.bus.watchdog_counter = 0;
        self.bus.is_in_vblank = false;
        self.cycles_remaining = 0;
        self.cpu.restart(&self.bus);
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

    /// Runs one frame of the emulation. In short,
    /// it runs one frame's worth of instructions in the CPU, including handling any NMIs or IRQs.
    /// Note that this means it is the caller's responsibility to ensure the framerate is kept to the value
    /// required.
    /// Returns whether the program is complete.
    pub fn run_frame(&mut self, execute_mode: bool, include_disassembly: bool) -> bool {
        // Since interrupts are timed according to the progress of the rasteriser along the scanlines
        // of the CRT display, we want to handle this scanline-by-scanline in order to get the most accurate
        // emulation of the machine's behaviour.
        let cycles_per_frame = self.clock_speed_hz / self.display_info.refresh_rate();
        for scanline in 0..self.display_info.scanlines() {
            // VBlank on the last 30 scanlines
            self.bus.is_in_vblank = scanline >= self.display_info.vblank_start_scanline();
            // Schedule four IRQs per frame
            if scanline > 0 && scanline % 64 == 0 {
                self.bus.irq_pending = true;
            }

            // Each scanline should get an even (ish) share of our available cycle budget
            let scanline_start_cycle_num =
                scanline * cycles_per_frame / self.display_info.scanlines();
            let scanline_end_cycle_num =
                (scanline + 1) * cycles_per_frame / self.display_info.scanlines();
            // We shouldn't get any over/underflow really (and if so, a panic is appropriate anyway)
            self.cycles_remaining += (scanline_end_cycle_num - scanline_start_cycle_num) as i32;
            while self.cycles_remaining > 0 {
                self.cpu.service_irq(&mut self.bus);
                let cycle_count =
                    self.cpu
                        .run_instruction(&mut self.bus, execute_mode, include_disassembly);
                self.cycles_remaining -= cycle_count as i32;
            }

            // For more about the mechanics of the watchdog, see https://forums.arcade-museum.com/threads/missile-command-watchdog.474495/
            if scanline == 128 {
                self.bus.watchdog_counter += 1;
            }
            if self.bus.watchdog_counter >= self.watchdog_reboot_count {
                println!("System watchdog tripped!");
                self.reset_machine();
                return false;
            }
        }
        false
    }

    /// Returns the pixels in the frame buffer.
    /// The buffer has dimensions of the display width * display height.
    /// This is a non-trivial endeavour for Missile Command, since the
    /// VRAM resides in two different parts of memory, and is stored in two different formats!
    /// See https://6502disassembly.com/va-missile-command/MissileCommand.html for further information.
    pub fn frame_buffer(&self) -> Vec<MissileCommandDisplayColour> {
        self.bus.get_framebuffer(self.display_info.width(), self.display_info.height())
    }
}

impl fmt::Debug for MachineMissileCommand {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "CPU info: {:?}
            Display info: {:?}",
            self.cpu, self.display_info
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
