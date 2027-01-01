use raylib::prelude::*;

use crate::{
    host_layer::audio::{AudioAdapter, SAMPLE_RATE_HZ},
    machine_layer::{MachineMissileCommand, graphics::MissileCommandDisplayColour},
};

mod audio;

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
    audio_adapter: AudioAdapter,
}

impl EmulatorHost {
    pub fn new() -> Self {
        Self {
            machine: MachineMissileCommand::new(),
            audio_adapter: AudioAdapter::new(4096, 1_250_000 / SAMPLE_RATE_HZ),
        }
    }

    pub fn init(&mut self, rom_file: &str) {
        self.machine.load_rom(rom_file, 0);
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
            exec_done = self.machine.run_frame(execute_mode, include_disassembly);
            if exec_done {
                println!("EXEC COMPLETE");
            }
        }
        println!("Exiting...");
    }

    fn run_full(&mut self, include_disassembly: bool) {
        let (mut rl, thread) = raylib::init()
            .size(
                self.machine.display_params().width().into(),
                self.machine.display_params().height().into(),
            )
            .title("Missile Command")
            .build();

        rl.set_target_fps(self.machine.display_params().refresh_rate());
        // Since we use the mouse for the trackball inputs, let's make sure it doesn't go off the sides of the window
        rl.disable_cursor();

        // Initialise the rendering pipeline
        // By taking the owned image from `GenImageColor()` and passing it to `Image` (via `from_raw()`),
        // we wrap the freeing of the image buffer from the former, in the Drop trait of the latter. This gives us relative
        // safety, despite `GenImageColor()` itself being unsafe.
        let mut render_image = unsafe {
            Image::from_raw(ffi::GenImageColor(
                self.machine.display_params().width().into(),
                self.machine.display_params().height().into(),
                Color::BLACK,
            ))
        };
        let mut render_texture = rl
            .load_texture_from_image(&thread, &render_image)
            .expect("Failed to initilise render texture!");

        // Initialise audio pipeline
        let audio = RaylibAudio::init_audio_device().expect("Failed to initialise audio!");
        let mut audio_stream = audio.new_audio_stream(SAMPLE_RATE_HZ, 32, 1); // 32-bit mono audio
        audio_stream.play();

        let mut exec_done = false;
        while !exec_done && !rl.window_should_close() {
            self.read_input(&rl);
            exec_done = self.machine.run_frame(true, include_disassembly);
            self.audio_adapter.step_by_cycles(
                self.machine.pokey_state(),
                self.machine.clock_speed_hz() / self.machine.display_params().refresh_rate(),
            );
            let frame = self.machine.frame_buffer();
            self.render(
                &frame,
                &mut rl,
                &thread,
                &mut render_image,
                &mut render_texture,
            );
            self.play_audio(&mut audio_stream);
        }
    }

    fn render(
        &self,
        framebuffer: &Vec<MissileCommandDisplayColour>,
        rl: &mut RaylibHandle,
        thread: &RaylibThread,
        render_img: &mut Image,
        render_texture: &mut Texture2D,
    ) {
        for y in 0..self.machine.display_params().height() {
            for x in 0..self.machine.display_params().width() {
                let pixel_index = (self.machine.display_params().width() * y + x) as usize;
                let (r, g, b, a) = framebuffer[pixel_index].to_rgba();
                let rl_colour = Color { r, g, b, a };
                render_img.draw_pixel(x.into(), y.into(), rl_colour);
            }
        }
        // `render_img.data()` points to `width*height*sizeof(Color)=4` bytes that raylib owns
        // (allocated by `GenImageColor()`); `UpdateTexture()` (in the underlying C) reads the
        // matching number of bytes for the texture's `R8G8B8A8` format. We build a slice
        // covering exactly that range and pass it to the *safe* `update_texture()` wrapper.
        let pixels = unsafe {
            std::slice::from_raw_parts(
                render_img.data() as *const u8,
                self.machine.display_params().width() as usize
                    * self.machine.display_params().height() as usize
                    * 4,
            )
        };
        render_texture.update_texture(pixels).unwrap();
        rl.draw(&thread, |mut handle| {
            handle.clear_background(Color::RAYWHITE);
            handle.draw_texture(&render_texture, 0, 0, Color::WHITE)
        });
    }

    fn play_audio(&mut self, stream: &mut AudioStream) {
        while stream.is_processed() {
            if let Some(chunk) = self.audio_adapter.get_chunk() {
                stream.update(chunk).expect("Could not pass audio chunk to stream!");
            } else {
                break;
            }
        }
    }

    fn read_input(&mut self, rl: &RaylibHandle) {
        // Trackball input is read via mouse (which works via deltas)
        // We only implement 1-player inputs as a matter of convenience, but 2-player input 
        // would not be a great stretch (other aspects of supporting cocktail cabinet setup might be more involved though)
        // We also are working in free-play mode, so no "coin-insertion" inputs.
        let mouse_input = rl.get_mouse_delta();
        let dx = mouse_input.x.round() as i32;
        let dy = mouse_input.y.round() as i32;
        if dx != 0 || dy != 0 {
            self.machine.input_state().trackball.add_delta(dx as u8, dy as u8);
        }

        self.machine.input_state().p1_fire_left = rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT);
        self.machine.input_state().p1_fire_centre = rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_MIDDLE);
        self.machine.input_state().p1_fire_right = rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_RIGHT);
    }
}
