use crate::{
    cpu_layer::{Address, CPU6502}, machine_layer::{
        audio::Pokey,
        bus::Bus,
        graphics::{DisplayParams, MissileCommandDisplayColour},
        input::MissileCommandInput,
    },
};
use std::{fmt, fs::read, path::PathBuf};

pub mod audio;
pub mod bus;
pub mod graphics;
mod input;

const LOG_EVERY_N_INSTRUCTIONS: u32 = 10;

pub struct MachineMissileCommand {
    cpu: CPU6502,
    rom_end_addr: usize,
    display_info: DisplayParams,
    bus: Bus,
    clock_speed_hz: u32,
    cycles_remaining: i32, // Number of cycles we've over-/under-shot for each scanline; this is how we ensure we keep as close as possible to real timings
    watchdog_reboot_count: u32, // Missile Command reboots the system if the watchdog counter reaches this value.
    debug_instrs: u32,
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
            debug_instrs: 0,
        }
    }

    pub fn display_params(&self) -> DisplayParams {
        self.display_info
    }

    pub fn pokey_state(&self) -> &Pokey {
        &self.bus.pokey_state
    }

    // XXX Maybe instead expose input methods here instead of just exposing the whole input struct
    pub fn input_state(&mut self) -> &mut MissileCommandInput {
        &mut self.bus.input_state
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
    pub fn load_rom(&mut self, rom_file: &PathBuf, start_addr: u16) {
        println!("Loading ROM...");
        let bytes = read(rom_file).expect("ROM File could not be read!");
        self.rom_end_addr = self.bus.bulk_write_memory(start_addr, &bytes);
        println!(
            "{:#06x} bytes of ROM loaded, starting at address {:#06x}...",
            bytes.len(),
            start_addr
        );
    }

    /// Only useful for disassembly mode.
    pub fn initialise_pc_to(&mut self, addr: Address) {
        self.cpu.force_pc_to(addr);
    }

    pub fn disassemble_step(&mut self) -> bool {
        self.cpu.run_instruction(&mut self.bus, false, true);
        self.cpu.execution_complete(self.rom_end_addr)
    }

    /// Runs one frame of the emulation. In short,
    /// it runs one frame's worth of instructions in the CPU, including handling any NMIs or IRQs.
    /// Note that this means it is the caller's responsibility to ensure the framerate is kept to the value
    /// required.
    /// Returns whether the program is complete.
    pub fn run_frame(&mut self) -> bool {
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
                let mut debug_log = false;
                if self.debug_instrs % LOG_EVERY_N_INSTRUCTIONS == 0 {
                    debug_log = true;
                    self.debug_instrs = 0;
                }
                let cycle_count = self
                    .cpu
                    .run_instruction(&mut self.bus, true, debug_log);
                self.cycles_remaining -= cycle_count as i32;
                self.bus.pokey_state.step_by_cycles(cycle_count);
                self.debug_instrs += 1;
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