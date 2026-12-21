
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
    machine: MachineMissileCommand,
    dips: MissileCommandConfig,
}

impl EmulatorHost {
    pub fn new() -> Self {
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
        }
    }

    pub fn init(&mut self, rom_file: &str, exec_from: u16) {
        self.machine.load_rom(rom_file, 0, exec_from);
        self.machine.load_dip_config(self.dips);
    }

    pub fn run(&mut self, run_mode: RunMode, include_disassembly: bool) {
        match run_mode {
            RunMode::NoRun => self.run_simple(false, include_disassembly),
            RunMode::NoInputOutput => self.run_simple(true, include_disassembly),
            RunMode::FullInputOutput => self.run_full(include_disassembly),
        }
    }

    fn run_simple(&mut self, execute_mode: bool, include_disassembly: bool) {
        let mut exec_done = false;
        while !exec_done {
            exec_done = self.machine.run_iteration(execute_mode, include_disassembly);
            if exec_done {
                println!("EXEC COMPLETE");
            }
        }
        println!("Exiting...");
    }

    fn run_full(&mut self, include_disassembly: bool) {
        let (mut rl, thread) = raylib::init()
            .size(
                self.machine.display_params().width.into(),
                self.machine.display_params().height.into(),
            )
            .title("Missile Command")
            .build();

        // By taking the owned image from `GenImageColor()` and passing it to `Image` (via `from_raw()`),
        // we wrap the freeing of the image buffer from the former, in the Drop trait of the latter. This gives us relative
        // safety, despite `GenImageColor()` itself being unsafe.
        let mut render_image = unsafe {
            Image::from_raw(ffi::GenImageColor(
                self.machine.display_params().width.into(),
                self.machine.display_params().height.into(),
                Color::BLACK,
            ))
        };
        let mut render_texture = rl.load_texture_from_image(&thread, &render_image).unwrap();

        let mut exec_done = false;
        let palette = self.machine.colour_palette();
        println!("Colour palette starts as: ");
        for byte in palette {
            println!("{:010b}", byte);
        }
        while !exec_done && !rl.window_should_close() {
            exec_done = self.machine.run_iteration(true, include_disassembly);
            let frame = self.machine.frame_buffer();
            let non_gfx_output = self.machine.poll_output_data();
            self.render(&frame, &mut rl, &thread, &mut render_image, &mut render_texture);
        }
        // TODO Play sounds
        // TODO Get keyboard input
        // TODO Send input to game
    }

    fn render(&self, framebuffer: &Vec<MissileCommandDisplayColour>, rl: &mut RaylibHandle, thread: &RaylibThread, render_img: &mut Image, render_texture: &mut Texture2D) {
        for y in 0..self.machine.display_params().height {
            for x in 0..self.machine.display_params().width {
                let pixel_index = (self.machine.display_params().width * y + x) as usize;
                let pix_colour = &framebuffer[pixel_index];
                let rl_colour = Color {
                    //r: if pix_colour.red { 0 } else { 255 },
                    // g: if pix_colour.green { 0 } else { 255 },
                    // b: if pix_colour.blue { 0 } else { 255 },
                    // XXX Just for testing, to check that the pixel buffer renders correctly
                    r: 255, 
                    g: 0, 
                    b: 0, 
                    a: 255,
                };
                render_img.draw_pixel(x, y, rl_colour);
            }
        }
        // `render_img.data()` points to `width*height*sizeof(Color)=4` bytes that raylib owns 
        // (allocated by `GenImageColor()`); `UpdateTexture()` (in the underlying C) reads the
        // matching number of bytes for the texture's `R8G8B8A8` format. We build a slice
        // covering exactly that range and pass it to the *safe* `update_texture()` wrapper.
        let pixels = unsafe {
            std::slice::from_raw_parts(
                render_img.data() as *const u8,
                (self.machine.display_params().width * self.machine.display_params().height * 4) as usize,
            )
        };
        render_texture.update_texture(pixels).unwrap();
        rl.draw(&thread, |mut handle| {
            handle.clear_background(Color::RAYWHITE);
            handle.draw_texture(
                &render_texture,
                0,
                0,
                Color::WHITE,
            )
        });
    }
}
