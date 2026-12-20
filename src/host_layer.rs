use raylib::{RaylibHandle, RaylibThread, texture::Image};

use crate::machine_layer::{MachineMissileCommand, MissileCommandConfig, MissileCommandLanguage};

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

pub struct EmulatorHost {
    rl: RaylibHandle,
    thread: RaylibThread,
    machine: MachineMissileCommand,
    dips: MissileCommandConfig,
}

impl EmulatorHost {
    pub fn new(
        rom_file: &str,
        exec_from: u16,
        run_mode: RunMode,
        include_disassembly: bool,
    ) -> Self {
        let macheen = MachineMissileCommand::new();
        let (mut rl, thread) = raylib::init()
            .size(
                macheen.display_params().width.into(),
                macheen.display_params().height.into(),
            )
            .title("Missile Command")
            .build();
        let mut host = Self {
            machine: MachineMissileCommand::new(),
            dips: MissileCommandConfig {
                cocktail_cab: false,
                bonus_cities: 2,
                trackball_large_input: false,
                bonus_credit: false,
                starting_cities: 3,
                language: MissileCommandLanguage::ENGLISH,
                coin_config: 3,
                coins_per_play: 1,
            },
            rl: rl,
            thread: thread,
        };

        host.machine.load_rom(rom_file, 0, exec_from);
        host.machine.load_dip_config(dips);
        host
    }

    pub fn run(&mut self, run_mode: RunMode, include_disassembly: bool) {
        let mut exec_done = false;
        
        let render_tex = self.rl.load_render_texture(&self.thread, self.machine.display_params().width as u32, self.machine.display_params().height as u32).unwrap();
        while !exec_done && !self.rl.window_should_close() {
            match run_mode {
                RunMode::NoRun => {
                    exec_done = self.machine.run_iteration(false, include_disassembly)
                }
                RunMode::NoInputOutput => {
                    exec_done = self.machine.run_iteration(true, include_disassembly)
                }
                RunMode::FullInputOutput => {
                    exec_done = self.machine.run_iteration(true, include_disassembly);
                    let frame = self.machine.frame_buffer();
                    let non_gfx_output = self.machine.poll_output_data();
                    
                    // TODO Render
                    // TODO Play sounds
                    // TODO Get keyboard input
                    // TODO Send input to game
                }
            }
        }
    }
}
