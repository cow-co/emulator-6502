use std::collections::VecDeque;

use crate::machine_layer::audio::Pokey;

pub const SAMPLE_RATE_HZ: u32 = 44_100;

/// The buffer and the queued samples are separate so that the queue can absorb
/// framerate jitter. The buffer is what actually gets sent to the audio library (raylib).
pub struct AudioAdapter {
    accumulated_cycles: u32,
    queued_samples: VecDeque<f32>,
    max_queue_len: usize,
    buffer: Vec<f32>,
    cycles_per_sample: u32,
}

impl AudioAdapter {
    pub fn new(buff_size: usize, cycles_per_sample: u32) -> Self {
        Self {
            accumulated_cycles: 0,
            queued_samples: VecDeque::with_capacity(buff_size * 4),
            max_queue_len: buff_size * 4,
            buffer: vec![0.0; buff_size],
            cycles_per_sample: cycles_per_sample,
        }
    }

    /// Note: This assumes `pokey_state` has already been stepped.
    pub fn step_by_cycles(&mut self, pokey_state: &Pokey, cycles: u32) {
        self.accumulated_cycles += cycles;
        while self.accumulated_cycles >= self.cycles_per_sample {
            self.accumulated_cycles -= self.cycles_per_sample;
            // If framerate spikes, we don't want this to grow indefinitely
            if self.queued_samples.len() < self.max_queue_len {
                self.queued_samples.push_back(pokey_state.get_sample());
            }
        }
    }

    /// Returns queued audio samples, if enough are available
    pub fn get_chunk(&mut self) -> Option<&[f32]> {
        if self.queued_samples.len() < self.max_queue_len {
            return None;
        }
        for element in self.buffer.iter_mut() {
            *element = self.queued_samples.pop_front().unwrap_or(0.0);
        }
        Some(&self.buffer)
    }
}
