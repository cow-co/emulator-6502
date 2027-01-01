use crate::{
    cpu_layer::CPU6502,
    machine_layer::{
        audio::Pokey,
        bus::Bus,
        graphics::{DisplayParams, MissileCommandDisplayColour},
    },
};
use std::{fmt, fs::read};

pub mod audio;
mod bus;
mod graphics;
mod input;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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

pub struct MachineMissileCommand {
    cpu: CPU6502,
    rom_end_addr: usize,
    display_info: DisplayParams,
    bus: Bus,
    clock_speed_hz: u32,
    cycles_remaining: i32, // Number of cycles we've over-/under-shot for each scanline; this is how we ensure we keep as close as possible to real timings
    watchdog_reboot_count: u32, // Missile Command reboots the system if the watchdog counter reaches this value.
    pokey: Pokey,
}

impl MachineMissileCommand {
    pub fn new() -> Self {
        Self {
            cpu: CPU6502::new(),
            rom_end_addr: 0,
            display_info: DisplayParams::default(),
            bus: Bus::new(),
            clock_speed_hz: 1_250_000, // Missile Command CPU was clocked to 1.25MHz (compared to 6502 baseline of 1MHz)
            cycles_remaining: 0,
            watchdog_reboot_count: 8,
            pokey: Pokey::default(),
        }
    }

    pub fn display_params(&self) -> DisplayParams {
        self.display_info
    }

    pub fn pokey_state(&self) -> &Pokey {
        &self.pokey
    }

    pub fn clock_speed_hz(&self) -> u32 {
        self.clock_speed_hz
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
                // TODO Make this log every Nth (100th maybe? 10th?) instruction (by having a counter, and setting include_disassembly to (counter % N) == 0)
                let cycle_count =
                    self.cpu
                        .run_instruction(&mut self.bus, execute_mode, include_disassembly);
                self.cycles_remaining -= cycle_count as i32;
                self.pokey.step_by_cycles(cycle_count);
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
        self.bus
            .get_framebuffer(self.display_info.width(), self.display_info.height())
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
    use crate::cpu_layer::Byte;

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
