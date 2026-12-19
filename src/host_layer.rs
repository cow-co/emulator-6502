use crate::{
    host_layer::RunMode::{FullInputOutput, NoInputOutput},
    machine_layer::MachineMissileCommand,
};

#[derive(Debug)]
#[repr(u8)]
pub enum RunMode {
    NoRun = 0,
    NoInputOutput = 1,
    FullInputOutput = 2,
}

/// Implement this trait so that we can use `u8`s at the command line to specify `RunMode`
impl TryFrom<u8> for RunMode {
    type Error = u8;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::NoRun),
            1 => Ok(Self::NoInputOutput),
            2 => Ok(Self::FullInputOutput),
            other => Err(other),
        }
    }
}

pub fn run(rom_file: &str, exec_from: u16, run_mode: RunMode, include_disassembly: bool) {
    let mut machine = MachineMissileCommand::new();
    machine.load_rom(rom_file, 0, exec_from);

    let mut exec_done = false;
    while !exec_done {
        match run_mode {
            RunMode::NoRun => exec_done = machine.run_iteration(false, include_disassembly),
            RunMode::NoInputOutput => exec_done = machine.run_iteration(true, include_disassembly),
            RunMode::FullInputOutput => {
                exec_done = machine.run_iteration(true, include_disassembly)
                // TODO Get frame buffer
                // TODO Render
                // TODO Get audio output
                // TODO Play sounds
                // TODO Get keyboard input
                // TODO Send input to game
            }
        }
    }
}
