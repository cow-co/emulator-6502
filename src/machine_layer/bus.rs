/// Encapsulates items relating to the auxiliary (non-6502) hardware of the machine.
use std::fmt;

use crate::{
    cpu_layer::{Address, Byte},
    machine_layer::{
        audio::Pokey, graphics::MissileCommandDisplayColour, input::MissileCommandInput,
    },
};

#[derive(Clone, Copy)]
pub struct Bus {
    memory: [Byte; 65536], // The 650X series can address 65K of memory
    pub madsel_active: bool,
    pub irq_pending: bool,
    pub watchdog_counter: u32,
    pub is_in_vblank: bool,
    pub pokey_state: Pokey,
    pub input_state: MissileCommandInput,
}

impl Bus {
    pub fn new() -> Self {
        Self {
            memory: [0; 65536],
            madsel_active: false,
            irq_pending: false,
            watchdog_counter: 0,
            is_in_vblank: false,
            pokey_state: Pokey::default(),
            input_state: MissileCommandInput::default(),
        }
    }

    /// Writes a single byte to the given memory address.
    /// This handles all the Missile Command-specific quirks of memory access; including
    /// folding the address down into the 0x7FFF range (only the low 15 bits of addresses are actually used),
    /// and routing to MADSEL/POKEY where appropriate.
    pub fn write_memory(&mut self, addr: Address, value: Byte) {
        if self.madsel_active && addr >= 0x1900 {
            self.write_madsel(addr, value);
        } else {
            // Memory accesses are folded down into the first 0x7FFF bytes; the rest being a RAM mirror
            match addr & 0x7FFF {
                // POKEY controls
                0x4000 => {
                    self.pokey_state.set_freq_for_channel(0, value);
                }
                0x4001 => {
                    self.pokey_state.set_ctrl_for_channel(0, value);
                }
                0x4002 => {
                    self.pokey_state.set_freq_for_channel(1, value);
                }
                0x4003 => {
                    self.pokey_state.set_ctrl_for_channel(1, value);
                }
                // Apparently (https://6502disassembly.com/va-missile-command/MissileCommand.html) there's no write
                // location for AUDF3?
                0x4004 => {
                    println!("Attempting write to unmapped POKEY memory!");
                }
                0x4005 => {
                    self.pokey_state.set_ctrl_for_channel(2, value);
                }
                0x4006 => {
                    self.pokey_state.set_freq_for_channel(3, value);
                }
                0x4007 => {
                    self.pokey_state.set_ctrl_for_channel(3, value);
                }
                0x4008 => {
                    self.pokey_state.set_ctrl(value);
                }
                0x400B => {
                    self.pokey_state.set_potgo(value);
                }
                0x400F => {
                    self.pokey_state.set_serial_control(value);
                }
                // OUT0, only CTRLD is relevant in our (current) case
                0x4800 => {
                    self.input_state.ctrld = (value & 0x01) > 0;
                }
                // Watchdog circuit reset
                0x4C00 => {
                    self.watchdog_counter = 0;
                }
                // Acknowledge interrupt
                0x4D00 => {
                    println!("INT ACK");
                    self.irq_pending = false;
                }
                0x5000..0x7FFF => {
                    // TODO unit test for this
                    panic!("Attempted to write to ROM!");
                }
                _ => {}
            }
            self.memory[addr as usize] = value;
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
            self.memory[byte_index as usize] =
                self.memory[byte_index as usize] & (bit_2 << offset_in_byte);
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
        match addr {
            0x400A => self.pokey_state.random(),
            0x4800 => self.input_state.read_in0_data(),
            0x4808 => self.input_state.dip_r8,
            0x4900 => self.input_state.read_in1_data(),
            0x4A00 => self.input_state.dip_r10,
            _ => self.memory[addr as usize],
        }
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

    pub fn display_memory_range(&self, addr_start: Address, addr_end: Address) {
        let rng = self.read_memory_range(addr_start, addr_end);
        for (i, b) in rng.iter().enumerate() {
            println!("{:#06x}: {:#04x}", i, b);
        }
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
        let mut buffer: Vec<MissileCommandDisplayColour> = vec![];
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
                    blue: (palette_colour & 0b0000010) > 0,
                });
            }
        }
        buffer
    }
}
