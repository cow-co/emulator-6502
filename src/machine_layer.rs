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

pub enum MissileCommandLanguage {
    ENGLISH = 0,
    FRENCH = 1,
    GERMAN = 2,
    SPANISH = 3,
}

/// Represents the settings of the DIP switchs R8 and R10, 
/// which are not "dynamic" inputs as it were, but are still memory-mapped to the 
/// RAM.
pub struct MissileCommandConfig {
    // R8 DIP switch
    cocktail_cab: bool,
    bonus_cities: u8,
    trackball_large_input: bool,
    bonus_credit: bool,
    starting_cities: u8,

    // R10 DIP switch
    language: MissileCommandLanguage,
    coin_config: u8,
    coins_per_play: u8,
}

/// All the various flags and input values that the game needs
pub struct MissileCommandInput {
    coin_right: bool,
    coin_centre: bool,
    coin_left: bool,
    p1_start: bool,
    p2_start: bool,
    p2_l_fire: bool,
    p2_c_fire: bool,
    p2_r_fire: bool,
    p1_l_fire: bool,
    p1_c_fire: bool,
    p1_r_fire: bool,
    trackball_pos: u8,
    vblank_read: bool,
    self_test: bool,
    slam: bool,
    horiz_trackball: bool,
    vert_trackball: bool,
}

pub struct AudioChannel {
    freq: u8,
    control: u8,
}

/// Non-graphics output from the game
pub struct MissileCommandOutput {
    do_screen_flip: bool,   // Note: True if in normal orientation
    coin_count_left: u8,
    coin_count_right: u8,
    coin_count_centre: u8,
    p1_start_led: bool,
    p2_start_led: bool,
    ctrld: bool,    // This tells the machine whether to read input from the switches/buttons (false) or from the trackball (true)
    audio_1: AudioChannel,
    audio_2: AudioChannel,
    audio_3: AudioChannel,
    audio_4: AudioChannel,
    audio_control: u8,
}

// TODO Chuck a bunch of tests in for these
impl MachineMissileCommand {
    pub fn new() -> Self {
        Self {
            processor: CPU6502::new(),
            rom_end_addr: 0,
            display_info: DisplayParams { width: 256, height: 231 }
        }
    }

    /// Loads the given file into memory at the location the machine requires (which is generally machine-dependent)
    pub fn load_rom(&mut self, rom_file: &str, start_addr: u16) {
        println!("Loading ROM...");
        let bytes = read(rom_file).expect("ROM File could not be read!");
        self.rom_end_addr = self.processor.bulk_write_memory(start_addr, &bytes);
        self.processor.set_execution_address(start_addr);
        println!("{:#06x} bytes of ROM loaded, starting at address {:#06x}...", bytes.len(), start_addr);
    }

    /// Sets loads the given DIP switch configuration into the appropriate memory space.
    /// Intended to be used only once, right at the start (after `load_rom()`), though in theory you could 
    /// change the DIP settings on-the-fly this way, which might be an interesting way to see 
    /// how they affect gameplay.
    pub fn load_dip_config(&mut self, conf: MissileCommandConfig) {
        // Load up R8
        self.processor.write_memory(0x4808, 
            (conf.cocktail_cab as u8) << 7
            | conf.bonus_cities & 7 << 4
            | (conf.trackball_large_input as u8) << 3
            | (conf.bonus_credit as u8) << 2
            | (conf.starting_cities & 3) + 4
        );

        // Load up R10
        self.processor.write_memory(0x4808, 
            (conf.language as u8 & 3) << 5
            | conf.coin_config & 7 << 2
            | conf.coins_per_play & 3
        );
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
    /// XXX This maybe should return an iterator instead of a vec, since all we'll be doing is iterating over it. Profile it.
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
                    red: (palette_entry >> 3) & 1 > 0, 
                    green: (palette_entry >> 2) & 1 > 0, 
                    blue: (palette_entry >> 1) & 1 > 0 
                });
            }
        }
        colours
        // TODO If in final 32 lines, add the 3rd bit to the index
    }

    /// Grabs and parses the (non-graphical) output data from the output memory space.
    /// (the 6502 uses memory-mapped I/O). Includes POKEY (https://en.wikipedia.org/wiki/POKEY) data.
    /// Reference https://6502disassembly.com/va-missile-command/MissileCommand.html
    pub fn poll_output_data(&self) -> MissileCommandOutput {
        let out0 = self.processor.read_memory(0x4800);

        MissileCommandOutput { 
            do_screen_flip: out0 & 64 > 0, 
            coin_count_left: out0 & 32 > 0, 
            coin_count_right: out0 & 16 > 0, 
            coin_count_centre: out0 & 8 > 0, 
            p1_start_led: out0 & 2 > 0, 
            p2_start_led: out0 & 4 > 0, 
            ctrld: out0 & 1 > 0, 
            audio_1: AudioChannel { 
                freq: self.processor.read_memory(0x4000), 
                control: self.processor.read_memory(0x4001), 
            }, 
            audio_2: AudioChannel { 
                freq: self.processor.read_memory(0x4002), 
                control: self.processor.read_memory(0x4003), 
            }, 
            audio_3: AudioChannel { 
                freq: self.processor.read_memory(0x4004), 
                control: self.processor.read_memory(0x4005), 
            }, 
            audio_4: AudioChannel { 
                freq: self.processor.read_memory(0x4006), 
                control: self.processor.read_memory(0x4007), 
            }, 
            audio_control: () 
        }
    }

    pub fn send_input(&mut self, input_data: MissileCommandInput) {
        // TODO Fill this out
    }
}