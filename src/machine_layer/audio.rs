use crate::cpu_layer::Byte;

/// Represents the state of the polynomial counter in the POKEY chip
/// (used for pseudorandom number generation).
/// These work as linear-feedback shift registers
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
    /// Steps the counters, which work as LFSRs: https://en.wikipedia.org/wiki/Linear-feedback_shift_register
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
    audctl: Byte,    // Overall audio control
    skctl: Byte,     // Serial port control
    potgo: Byte,     // Start the potentiometer scan sequence
    allpot: Byte,    // Read all 8 potentiometers
    poly_counters: PolyCounters,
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
        }
    }
}

impl Pokey {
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
            let freq_divider = if (self.audctl & 1) > 0 { 28 } else { 114 };
            let combine_chans_1_2 = (self.audctl & 0x10) > 0;
            let combine_chans_3_4 = (self.audctl & 0x08) > 0;
            let chan_1_at_base = (self.audctl & 0x40) > 0;
            let chan_3_at_base = (self.audctl & 0x20) > 0;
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
