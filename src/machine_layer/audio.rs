use crate::cpu_layer::Byte;


/// Represents the state of a POKEY audio chip (Missile Command had one of these).
/// See https://en.wikipedia.org/wiki/POKEY for information about POKEYs in general.
/// Note: Missile Command does not use all POKEY register information, so we only list the ones it uses here.
#[derive(Clone, Copy)]
pub struct Pokey {
    audf: [Byte; 4],    // Frequencies for the channels
    audc: [Byte; 4],    // Control for each channel
    audctl: Byte,       // Overall audio control
    skctl: Byte,        // Serial port control
    potgo: Byte,        // Start the potentiometer scan sequence
    allpot: Byte,       // Read all 8 potentiometers
}

impl Default for Pokey {
    fn default() -> Self {
        Self {
            audf: [0; 4],
            audc: [0; 4],
            audctl: 0,
            skctl: 0,
            potgo: 0,
            allpot: 0,
        }
    }
}

impl Pokey {

}