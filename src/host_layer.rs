
use raylib::prelude::*;

use crate::machine_layer::{
    MachineMissileCommand, MissileCommandConfig, MissileCommandDisplayColour,
    MissileCommandLanguage,
};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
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
    render_image: Option<Image>,
    render_target: Option<Texture2D>, 
    machine: MachineMissileCommand,
    dips: MissileCommandConfig,
}

impl EmulatorHost {
    pub fn new() -> Self {
        let macheen = MachineMissileCommand::new();
        let (rl, thread) = raylib::init()
            .size(
                macheen.display_params().width.into(),
                macheen.display_params().height.into(),
            )
            .title("Missile Command")
            .build();
        Self {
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
            render_image: None,
            render_target: None,
        }
    }

    pub fn init(&mut self, rom_file: &str, exec_from: u16) {
        self.machine.load_rom(rom_file, 0, exec_from);
        self.machine.load_dip_config(self.dips);
    }

    pub fn run(&mut self, run_mode: RunMode, include_disassembly: bool) {
        let mut exec_done = false;
        if run_mode == RunMode::FullInputOutput {
            // By taking the owned image from `GenImageColor()` and passing it to `Image` (via `from_raw()`),
            // we wrap the freeing of the image buffer from the former, in the Drop trait of the latter. This gives us relative
            // safety, despite `GenImageColor()` itself being unsafe.
            self.render_image = Some(unsafe {
                Image::from_raw(ffi::GenImageColor(
                    self.machine.display_params().width.into(),
                    self.machine.display_params().height.into(),
                    Color::BLACK,
                ))
            });
            self.render_target = Some(self.rl
                .load_texture_from_image(&self.thread, &self.render_image.unwrap())
                .unwrap());
        }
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
                    self.render(&frame)

                    // TODO Play sounds
                    // TODO Get keyboard input
                    // TODO Send input to game
                }
            }
        }
    }

    fn render(&self, framebuffer: &Vec<MissileCommandDisplayColour>) {
        for y in 0..self.machine.display_params().height {
            for x in 0..self.machine.display_params().width {
                let pixel_index = (self.machine.display_params().width * y + x) as usize;
                let pix_colour: MissileCommandDisplayColour = framebuffer[pixel_index];
                let rl_colour = Color {
                    r: if pix_colour.red { 255 } else { 0 },
                    g: if pix_colour.green { 255 } else { 0 },
                    b: if pix_colour.blue { 255 } else { 0 },
                    a: 255,
                };
                self.render_image.draw_pixel(x, y, rl_colour);
            }
        }
        // SAFETY: screenImage.data points to image_width*image_height*sizeof(Color)=4
        // bytes that raylib owns (allocated by GenImageColor); UpdateTexture reads the
        // matching number of bytes for the texture's R8G8B8A8 format. We build a slice
        // covering exactly that range and pass it to the safe update_texture wrapper.
        let pixels = unsafe {
            std::slice::from_raw_parts(
                self.render_image.data() as *const u8,
                (self.machine.display_params().width * self.machine.display_params().height * 4) as usize,
            )
        };
        self.render_target.update_texture(pixels).unwrap();
        self.rl.draw(&self.thread, |handle| {
            handle.clear_background(Color::RAYWHITE);
            handle.draw_texture_ex(
                &self.render_target,
                Vector2::new(0.0, 0.0),
                0.0,
                2.0,
                Color::WHITE,
            )
        });
    }
}
