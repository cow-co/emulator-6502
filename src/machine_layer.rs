use crate::emulator_layer::{Byte, CPU6502};
use std::{
    fmt,
    fs::read,
    time::{Duration, Instant},
};

#[derive(Debug, Clone)]
pub struct InvalidFlagCombinationError;

impl fmt::Display for InvalidFlagCombinationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Invalid combination of flags and input data!")
    }
}

#[derive(Clone, Copy)]
pub struct DisplayParams {
    pub width: i32,
    pub height: i32,
}

/// Missile command used an RGB colour palette, but only
/// one bit per colour channel (R1G1B1).
#[derive(Debug, PartialEq)]
pub struct MissileCommandDisplayColour {
    pub red: bool,
    pub green: bool,
    pub blue: bool,
}

#[derive(Clone, Copy)]
pub enum MissileCommandLanguage {
    ENGLISH = 0,
    FRENCH = 1,
    GERMAN = 2,
    SPANISH = 3,
}

/// Represents the settings of the DIP switchs R8 and R10,
/// which are not "dynamic" inputs as it were, but are still memory-mapped to the
/// RAM.
#[derive(Clone, Copy)]
pub struct MissileCommandConfig {
    // R8 DIP switch
    pub cocktail_cab: bool,
    pub bonus_cities: u8,
    pub trackball_large_input: bool,
    pub bonus_credit: bool,
    pub starting_cities: u8,

    // R10 DIP switch
    pub language: MissileCommandLanguage,
    pub coin_config: Byte,
    pub coins_per_play: u8,
}

pub struct TrackballDisplacement {
    x: u8, // Note: must be restricted to 4 bits, otherwise it gets truncated to that width
    y: u8, // Note: must be restricted to 4 bits, otherwise it gets truncated to that width
}

pub struct MissileCommandIN0Switches {
    coin_right: bool,
    coin_centre: bool,
    coin_left: bool,
    p1_start: bool,
    p2_start: bool,
    p2_l_fire: bool,
    p2_c_fire: bool,
    p2_r_fire: bool,
}

/// Which option we should be using depends on the value of the CTRLD bit in OUT0
pub enum MissileCommandIN0 {
    Trackball(TrackballDisplacement),
    Switches(MissileCommandIN0Switches),
}

pub struct MissileCommandIN1 {
    p1_l_fire: bool,
    p1_c_fire: bool,
    p1_r_fire: bool,
    vblank_read: bool,
    self_test: bool,
    slam: bool,
    horiz_trackball: bool,
    vert_trackball: bool,
}

/// All the various flags and input values that the game needs
pub struct MissileCommandInput {
    in0: MissileCommandIN0,
    in1: MissileCommandIN1,
}

pub struct AudioChannel {
    freq: u8,
    control: u8,
}

/// Non-graphics output from the game
pub struct MissileCommandOutput {
    do_screen_flip: bool, // Note: True if in normal orientation
    coin_count_left: bool,
    coin_count_right: bool,
    coin_count_centre: bool,
    p1_start_led: bool,
    p2_start_led: bool,
    ctrld: bool, // This tells the machine whether to read input from the switches/buttons (false) or from the trackball (true)
    audio_1: AudioChannel,
    audio_2: AudioChannel,
    audio_3: AudioChannel,
    audio_4: AudioChannel,
    audio_control: u8,
}

pub struct MachineMissileCommand {
    processor: CPU6502,
    rom_end_addr: usize,
    display_info: DisplayParams,
    last_cycle: Option<Instant>,
    next_int: Instant,
    interrupt_interval: Duration,
    irq_counter: u8,    // Used to check if an interrupt should be a VBlank interrupt
}

impl MachineMissileCommand {
    pub fn new() -> Self {
        Self {
            processor: CPU6502::new(),
            rom_end_addr: 0,
            display_info: DisplayParams {
                width: 256,
                height: 231,
            },
            last_cycle: None,
            next_int: Instant::now(),
            interrupt_interval: Duration::from_micros(1_000_000 / 240),
            irq_counter: 0,
        }
    }

    pub fn display_params(&self) -> DisplayParams {
        self.display_info
    }

    /// Loads the given file into memory at the location the machine requires (which is generally machine-dependent)
    pub fn load_rom(&mut self, rom_file: &str, start_addr: u16, init_pc: u16) {
        println!("Loading ROM...");
        let bytes = read(rom_file).expect("ROM File could not be read!");
        self.rom_end_addr = self.processor.bulk_write_memory(start_addr, &bytes);
        self.processor.set_execution_address(start_addr);
        println!(
            "{:#06x} bytes of ROM loaded, starting at address {:#06x}...",
            bytes.len(),
            start_addr
        );
        self.processor.set_execution_address(init_pc);
    }

    /// Sets loads the given DIP switch configuration into the appropriate memory space.
    /// Intended to be used only once, right at the start (after `load_rom()`), though in theory you could
    /// change the DIP settings on-the-fly this way, which might be an interesting way to see
    /// how they affect gameplay.
    pub fn load_dip_config(&mut self, conf: MissileCommandConfig) {
        // Load up R8
        self.processor.write_memory(
            0x4808,
            (conf.cocktail_cab as Byte) << 7
                | (conf.bonus_cities & 7) << 4
                | (conf.trackball_large_input as Byte) << 3
                | (conf.bonus_credit as Byte) << 2
                | conf.starting_cities & 3,
        );

        // Load up R10
        self.processor.write_memory(
            0x4A00,
            (conf.language as Byte & 3) << 5 | (conf.coin_config & 7) << 2 | conf.coins_per_play & 3,
        );
    }

    /// Runs an iteration of the emulation, keeping the cycle time roughly the same as the real processor.
    /// Returns whether the program is complete.
    /// NOTE IRQ routine at 0x7B2A, and RESET routine at 0x7B4B
    pub fn run_iteration(&mut self, execute_mode: bool, include_disassembly: bool) -> bool {
        let now = Instant::now();
        if self.last_cycle == None {
            self.last_cycle = Some(now);
            self.next_int = self.last_cycle.unwrap().checked_add(self.interrupt_interval).expect("Could not add the cycle durations!");
        }

        if now > self.next_int {
            self.irq_counter = self.irq_counter.wrapping_add(1);
            // Every fourth interrupt is a VBlank, the rest are not
            if self.irq_counter % 4 == 0 {
                // TODO Trigger the interrupts (call to a method on the Emulator layer struct) - IRQ handler is at address 0x7B2A
            } else {
                // TODO Trigger the interrupts (call to a method on the Emulator layer struct) - IRQ handler is at address 0x7B2A
            }
        }

        // We are OK with using just `unwrap()` here because `last_cycle` will only be `None`
        // on the first iteration, and even then will be made into `Some` before this code is hit.
        // If this is not the case, then we _want_ to panic.
        let time_since_last_op = now.duration_since(self.last_cycle.unwrap());
        let cycles_to_catch_up = time_since_last_op.as_micros() / self.processor.micros_per_cycle() as u128;
        let mut cycles = 0;

        // Since the 6502 runs at a much lower clock speed than our host processor, we need to throttle our execution
        // rate. If we didn't we'd get some weird behaviour!
        while cycles < cycles_to_catch_up {
            cycles += self.processor.run_instruction(execute_mode, include_disassembly) as u128;
            if self.processor.execution_complete(self.rom_end_addr) {
                return true
            }
            self.last_cycle = Some(now);
        }
        false
    }

    /// Returns the pixels in the frame buffer.
    /// The buffer has dimensions of the display width * display height.
    /// This is a non-trivial endeavour for Missile Command, since the
    /// VRAM resides in two different parts of memory, and is stored in two different formats!
    /// See https://6502disassembly.com/va-missile-command/MissileCommand.html for further information.
    /// XXX This maybe should return an iterator instead of a vec, since all we'll be doing is iterating over it. Profile it.
    pub fn frame_buffer(&self) -> Vec<MissileCommandDisplayColour> {
        // Grab our array slices; references keeps the memory impact relatively small, whilst also allowing us not to
        // have to call `read_memory` numerous times later (though those calls would likely be inlined anyway).
        let third_bit_last_32_lines = self.processor.read_memory_range(0x0200, 0x05FF);
        let main_vram = self.processor.read_memory_range(0x0640, 0x3FFF);
        let palette = self.processor.read_memory_range(0x4B00, 0x4B07);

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
            audio_control: self.processor.read_memory(0x4008),
        }
    }

    /// Deploys the input from the player(s) to the game.
    /// NOTE that this clobbers the OUT0 memory space!
    pub fn send_input(
        &mut self,
        input_data: MissileCommandInput,
    ) -> Result<(), InvalidFlagCombinationError> {
        let ctrld = self.processor.read_memory(0x4800);
        match input_data.in0 {
            MissileCommandIN0::Trackball(trackball_data) => {
                if ctrld > 0 {
                    self.processor.write_memory(
                        0x4800,
                        (trackball_data.y & 0x0F) << 4 | (trackball_data.x & 0x0F),
                    );
                } else {
                    return Err(InvalidFlagCombinationError);
                }
            }
            MissileCommandIN0::Switches(switch_state) => {
                if ctrld > 0 {
                    return Err(InvalidFlagCombinationError);
                } else {
                    self.processor.write_memory(
                        0x4800,
                        (switch_state.coin_right as Byte) << 7
                            | (switch_state.coin_centre as Byte) << 6
                            | (switch_state.coin_left as Byte) << 5
                            | (switch_state.p1_start as Byte) << 4
                            | (switch_state.p2_start as Byte) << 3
                            | (switch_state.p2_l_fire as Byte) << 2
                            | (switch_state.p2_c_fire as Byte) << 1
                            | (switch_state.p2_r_fire as Byte),
                    );
                }
            }
        }

        // IN1 parsing
        self.processor.write_memory(
            0x4900,
            (input_data.in1.vblank_read as Byte) << 7
                | (input_data.in1.self_test as Byte) << 6
                | (input_data.in1.slam as Byte) << 5
                | (input_data.in1.horiz_trackball as Byte) << 4
                | (input_data.in1.vert_trackball as Byte) << 3
                | (input_data.in1.p1_l_fire as Byte) << 2
                | (input_data.in1.p1_c_fire as Byte) << 1
                | input_data.in1.p1_r_fire as Byte,
        );
        Ok(())
    }

    /// Intended for debug purposes, returns the raw content of the 8-byte colour palette
    pub fn colour_palette(&self) -> &[Byte] {
        self.processor.read_memory_range(0x4B00, 0x4B07)
    }
}

impl fmt::Debug for MachineMissileCommand {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Processor info: {:?}
            Display width, height: {}, {}",
            self.processor, self.display_info.width, self.display_info.height
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correct_details_on_new() {
        let new_machine = MachineMissileCommand::new();
        assert_eq!(new_machine.display_info.height, 231);
        assert_eq!(new_machine.display_info.width, 256);
    }

    #[test]
    fn writes_correct_data_from_dips() {
        let mut machine = MachineMissileCommand::new();
        let dip_conf_1 = MissileCommandConfig {
            cocktail_cab: false,
            bonus_cities: 0,
            trackball_large_input: false,
            bonus_credit: false,
            starting_cities: 0,
            language: MissileCommandLanguage::ENGLISH,
            coin_config: 0,
            coins_per_play: 0,
        };
        machine.load_dip_config(dip_conf_1);
        assert_eq!(0, machine.processor.read_memory(0x4808));
        assert_eq!(0, machine.processor.read_memory(0x4A00));

        let dip_conf_2 = MissileCommandConfig {
            cocktail_cab: true,
            bonus_cities: 7,
            trackball_large_input: true,
            bonus_credit: true,
            starting_cities: 3,
            language: MissileCommandLanguage::SPANISH,
            coin_config: 7,
            coins_per_play: 3,
        };
        machine.load_dip_config(dip_conf_2);
        assert_eq!(0xFF, machine.processor.read_memory(0x4808));
        assert_eq!(0x7F, machine.processor.read_memory(0x4A00));

        let dip_conf_3 = MissileCommandConfig {
            cocktail_cab: false,
            bonus_cities: 2,
            trackball_large_input: false,
            bonus_credit: true,
            starting_cities: 2,
            language: MissileCommandLanguage::ENGLISH,
            coin_config: 3,
            coins_per_play: 2,
        };
        machine.load_dip_config(dip_conf_3);
        assert_eq!(0b00100110, machine.processor.read_memory(0x4808));
        assert_eq!(0b00001110, machine.processor.read_memory(0x4A00));
    }

    #[test]
    fn correctly_handles_input_data() {
        let mut machine = MachineMissileCommand::new();
        machine.processor.write_memory(0x4800, 1); // Loading "true" into the CTRLD flag
        assert!(
            machine
                .send_input(MissileCommandInput {
                    in0: MissileCommandIN0::Trackball(TrackballDisplacement { x: 2, y: 1 }),
                    in1: MissileCommandIN1 {
                        p1_l_fire: false,
                        p1_c_fire: false,
                        p1_r_fire: false,
                        slam: false,
                        horiz_trackball: false,
                        vert_trackball: false,
                        vblank_read: false,
                        self_test: false,
                    }
                })
                .is_ok()
        );

        machine.processor.write_memory(0x4800, 1); // Loading "true" into the CTRLD flag
        assert!(
            machine
                .send_input(MissileCommandInput {
                    in0: MissileCommandIN0::Switches(MissileCommandIN0Switches {
                        coin_right: true,
                        coin_centre: true,
                        coin_left: true,
                        p1_start: true,
                        p2_start: false,
                        p2_l_fire: true,
                        p2_c_fire: true,
                        p2_r_fire: false,
                    }),
                    in1: MissileCommandIN1 {
                        p1_l_fire: false,
                        p1_c_fire: false,
                        p1_r_fire: false,
                        slam: false,
                        horiz_trackball: false,
                        vert_trackball: false,
                        vblank_read: false,
                        self_test: false,
                    }
                })
                .is_err()
        );

        machine.processor.write_memory(0x4800, 0); // Loading "false" into the CTRLD flag
        assert!(
            machine
                .send_input(MissileCommandInput {
                    in0: MissileCommandIN0::Trackball(TrackballDisplacement { x: 2, y: 1 }),
                    in1: MissileCommandIN1 {
                        p1_l_fire: false,
                        p1_c_fire: false,
                        p1_r_fire: false,
                        slam: false,
                        horiz_trackball: false,
                        vert_trackball: false,
                        vblank_read: false,
                        self_test: false,
                    }
                })
                .is_err()
        );

        machine.processor.write_memory(0x4800, 0); // Loading "false" into the CTRLD flag
        assert!(
            machine
                .send_input(MissileCommandInput {
                    in0: MissileCommandIN0::Switches(MissileCommandIN0Switches {
                        coin_right: true,
                        coin_centre: true,
                        coin_left: true,
                        p1_start: true,
                        p2_start: false,
                        p2_l_fire: true,
                        p2_c_fire: true,
                        p2_r_fire: false,
                    }),
                    in1: MissileCommandIN1 {
                        p1_l_fire: false,
                        p1_c_fire: false,
                        p1_r_fire: false,
                        slam: false,
                        horiz_trackball: false,
                        vert_trackball: false,
                        vblank_read: false,
                        self_test: false,
                    }
                })
                .is_ok()
        );
    }

    #[test]
    fn correct_basic_palette_indexing() {
        let mut machine = MachineMissileCommand::new();
        // Initialise the colour palette
        let palette: Vec<Byte> = vec![
            0b00001110, 0b00001000, 0b00001000, 0b00000010, 0b00000010, 0b00000100, 0b00000100,
        ];
        machine.processor.bulk_write_memory(0x4B00, &palette);
        // Now insert the pixel colour indexes; first pixel on each of the first few rows
        // Each one indexes a different colour in our palette.
        machine.processor.write_memory(0x0640, 0b00000000);
        machine.processor.write_memory(0x0640 + 256 / 4, 0b00000001);
        machine.processor.write_memory(0x0640 + 512 / 4, 0b00010000);
        machine.processor.write_memory(0x0640 + 768 / 4, 0b00010011);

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
        machine.processor.bulk_write_memory(0x4B00, &palette);
        // Now insert the pixel colour indexes; first pixel on each of the first few rows
        // Each one indexes a different colour in our palette.
        machine
            .processor
            .write_memory(0x0640 + (256 * 199) / 4, 0b00000001); // 2
        machine
            .processor
            .write_memory(0x0640 + (256 * 199 + 128) / 4, 0b00010000); // 4
        machine
            .processor
            .write_memory(0x0640 + (256 * 215) / 4, 0b00010001); // 6
        machine
            .processor
            .write_memory(0x0640 + (256 * 215 + 128) / 4, 0b00000001); // 2

        // This memory block contains the third-bits of the last 32 lines
        machine.processor.write_memory(0x0200, 0b00000000); // first one on the 32nd line from the end
        machine.processor.write_memory(0x0220, 0b00000001); // centre of the 32nd line from the end
        machine.processor.write_memory(0x0201, 0b00000001); // first one on the 16th line from the end
        machine.processor.write_memory(0x0221, 0b00000001); // centre of the 16th line from the end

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
