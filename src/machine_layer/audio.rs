use crate::cpu_layer::Byte;

/// Represents the state of the polynomial counters in the POKEY chip
/// (used for pseudorandom number generation).
/// These work as linear-feedback shift registers https://en.wikipedia.org/wiki/Linear-feedback_shift_register
#[derive(Debug, Clone, Copy)]
struct PolyCounters {
    counter_17: u32,
    counter_5: Byte,
    counter_4: Byte,
}

impl Default for PolyCounters {
    fn default() -> Self {
        Self {
            counter_17: 0x1FFFF,
            counter_5: 0x1F,
            counter_4: 0x0F,
        }
    }
}

impl PolyCounters {
    pub fn step(&mut self, audctl_set: bool) {
        let bit_4 = ((self.counter_4 >> 3) ^ (self.counter_4 >> 2)) & 1;
        self.counter_4 = ((self.counter_4 << 1) | bit_4) & 0x0F;

        let bit_5 = ((self.counter_5 >> 4) ^ (self.counter_5 >> 2)) & 1;
        self.counter_5 = ((self.counter_5 << 1) | bit_5) & 0x1F;

        let bit_17 = ((self.counter_17 >> 16) ^ (self.counter_17 >> 11)) & 1;
        if audctl_set {
            self.counter_17 = ((self.counter_17 << 1) & 0x1FE) | bit_17;
        } else {
            self.counter_17 = ((self.counter_17 << 1) | bit_17) & 0x1FFFF;
        }
    }

    pub fn read_17(&self) -> u32 {
        self.counter_17
    }

    pub fn read_5(&self) -> Byte {
        self.counter_5
    }

    pub fn read_4(&self) -> Byte {
        self.counter_4
    }
}

#[derive(Clone, Copy)]
struct PokeyChannel {
    pub audf: Byte,
    pub audc: Byte,
    pub timer: Byte,
    pub is_output: bool,
}

impl Default for PokeyChannel {
    fn default() -> Self {
        Self {
            audf: 0,
            audc: 0,
            timer: 0,
            is_output: false,
        }
    }
}

/// Represents the state of a POKEY audio chip (Missile Command had one of these).
/// See https://en.wikipedia.org/wiki/POKEY for information about POKEYs in general.
/// Note: Missile Command does not use all POKEY register information, so we only list the ones it uses here.
#[derive(Clone, Copy)]
pub struct Pokey {
    channels: [PokeyChannel; 4],
    audctl: Byte, // Overall audio control
    skctl: Byte,  // Serial port control
    potgo: Byte,  // Start the potentiometer scan sequence
    allpot: Byte, // Read all 8 potentiometers
    poly_counters: PolyCounters,
    // These count down and act as the dividers for the clocks (see `step_channel` and co.), generating
    // base/28 and base/114 frequencies respectively.
    clock_divider_28: u32,
    clock_divider_114: u32,
}

impl Default for Pokey {
    fn default() -> Self {
        Self {
            channels: [PokeyChannel::default(); 4],
            audctl: 0,
            skctl: 0,
            potgo: 0,
            allpot: 0,
            poly_counters: PolyCounters::default(),
            clock_divider_28: 28,
            clock_divider_114: 114,
        }
    }
}

impl Pokey {
    pub fn set_freq_for_channel(&mut self, chan: usize, new_val: Byte) {
        //println!("[POKEY] Setting channel {} freq", chan+1);
        self.channels[chan].audf = new_val;
    }

    pub fn set_ctrl_for_channel(&mut self, chan: usize, new_val: Byte) {
        //println!("[POKEY] Setting channel {} ctrl", chan+1);
        self.channels[chan].audc = new_val;
    }

    pub fn set_ctrl(&mut self, new_val: Byte) {
        //println!("[POKEY] Setting control");
        self.audctl = new_val;
    }

    pub fn set_potgo(&mut self, new_val: Byte) {
        //println!("[POKEY] Setting POTGO");
        self.potgo = new_val;
    }

    pub fn set_serial_control(&mut self, new_val: Byte) {
        //println!("[POKEY] Setting serial control");
        self.skctl = new_val;
    }

    pub fn step_by_cycles(&mut self, cycles: u32) {
        // 00 in the lowest bits indicates reset/init state
        if (self.skctl & 0x03) == 0 {
            return;
        }

        for _ in 0..cycles {
            // The audio can be clocked at base frequency (in Missile Command's case, 1.25MHz) or at
            // base/28 or base/114. Note the latter two are referred to as "64" and "15" kHz in online
            // sources, based on base clocks in NTSC/PAL systems. This is not accurate for the Missile Command
            // arcade machine (where the values would be more like 45 kHz and 11 kHz, respectively).
            let combine_chans_1_2 = (self.audctl & 0x10) > 0;
            let combine_chans_3_4 = (self.audctl & 0x08) > 0;
            let chan_1_at_base = (self.audctl & 0x40) > 0;
            let chan_3_at_base = (self.audctl & 0x20) > 0;

            let mut pulse_28_active = false;
            let mut pulse_114_active = false;
            self.clock_divider_28 -= 1;
            self.clock_divider_114 -= 1;
            if self.clock_divider_28 == 0 {
                self.clock_divider_28 = 28;
                pulse_28_active = true;
            }
            if self.clock_divider_114 == 0 {
                self.clock_divider_114 = 114;
                pulse_114_active = true;
            }

            let freq_divider_clocked = if (self.audctl & 1) > 0 {
                pulse_28_active
            } else {
                pulse_114_active
            };
            let counter_1_underflowed = self.step_channel(
                0,
                if chan_1_at_base {
                    true
                } else {
                    freq_divider_clocked
                },
            );
            // If combined, the two channels form a single 16-bit clock
            if combine_chans_1_2 {
                if counter_1_underflowed && self.step_channel(1, true) {
                    self.channels[0].timer = self.channels[0].audf;
                    self.channels[1].timer = self.channels[1].audf;
                }
            } else {
                self.step_channel(1, freq_divider_clocked);
            }

            let counter_2_underflowed = self.step_channel(
                2,
                if chan_3_at_base {
                    true
                } else {
                    freq_divider_clocked
                },
            );
            // If combined, the two channels form a single 16-bit clock
            if combine_chans_3_4 {
                if counter_2_underflowed && self.step_channel(3, true) {
                    self.channels[0].timer = self.channels[2].audf;
                    self.channels[1].timer = self.channels[3].audf;
                }
            } else {
                self.step_channel(3, freq_divider_clocked);
            }
        }
    }

    /// Returns true if the timer has underflowed
    fn step_channel(&mut self, channel: usize, clock_ticked: bool) -> bool {
        // Info from https://user.xmission.com/~trevin/atari/pokey_regs.html
        // The timers determine how many clock cycles remain until the state of the channel
        // is flipped (high --> low or low --> high). This is what generates the square wave of the desired frequency.
        // These timers are initialised/reset to the value of AUDF for that channel.
        if !clock_ticked {
            return false;
        }

        if self.channels[channel].timer == 0 {
            self.channels[channel].timer = self.channels[channel].audf;
            self.update_output_for_channel(channel);
            return true;
        }
        self.channels[channel].timer -= 1;
        false
    }

    fn update_output_for_channel(&mut self, channel: usize) {
        // Info from https://www.atariarchives.org/dere/chapt07.php and
        // https://en.wikipedia.org/wiki/POKEY#Audio_Channel_Control
        let noise = (self.channels[channel].audc & 0xE0) >> 5;

        // If the top bit is 0, the data passes through the 5-bit polycounter first
        if (noise & 0x04) > 0 && (self.poly_counters.read_5() & 1) == 0 {
            return;
        }

        match noise & 0x03 {
            0 => self.channels[channel].is_output = (self.poly_counters.read_17() & 1) > 0,
            1 | 3 => self.channels[channel].is_output = !self.channels[channel].is_output,
            2 => self.channels[channel].is_output = (self.poly_counters.read_4() & 1) > 0,
            _ => unreachable!(),
        }
    }

    pub fn random(&self) -> Byte {
        if (self.audctl & 0x80) > 0 {
            ((self.poly_counters.read_17() >> 1) & 0xFF) as Byte
        } else {
            ((self.poly_counters.read_17() >> 9) & 0xFF) as Byte
        }
    }

    /// Samples the audio stream.
    /// Returns the volume, normalised, mono (between -1 and +1)
    pub fn get_sample(&self) -> f32 {
        let mut total_vol = 0;

        // Volume for a channel N is accessible in the low nibble of
        // AUDCTL for that channel. Bit 4 tells us whether the channel is
        // volume-only (ignores some of the other controls eg. high-pass filter)
        for channel in 0..self.channels.len() {
            let vol = self.channels[channel].audc & 0x0F;
            let is_vol_only = (self.channels[channel].audc & 0x1F) > 0;
            if is_vol_only {
                total_vol += vol;
            }
        }

        (total_vol as f32 / 30.0) - 1.0
    }
}
