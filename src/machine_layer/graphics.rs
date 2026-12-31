/// The machine-specific graphics (eg. display information and framebuffer retrieval)
use std::fmt;

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct DisplayParams {
    width: u16,
    height: u16,
    scanlines: u32,
    refresh_rate: u32,
    vblank_start_scanline: u32,
}

impl fmt::Debug for DisplayParams {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Dimensions: {}x{} ({} scanlines)
        Refresh rate: {}",
            self.width, self.height, self.scanlines, self.refresh_rate
        )
    }
}

impl Default for DisplayParams {
    fn default() -> Self {
        Self {
            width: 256,
            height: 231,
            scanlines: 262,
            refresh_rate: 60,
            vblank_start_scanline: 231,
        }
    }
}

impl DisplayParams {
    pub fn width(&self) -> u16 {
        self.width
    }
    pub fn height(&self) -> u16 {
        self.height
    }
    pub fn scanlines(&self) -> u32 {
        self.scanlines
    }
    pub fn refresh_rate(&self) -> u32 {
        self.refresh_rate
    }
    pub fn vblank_start_scanline(&self) -> u32 {
        self.vblank_start_scanline
    }
}

/// Missile command used an RGB colour palette, but only
/// one bit per colour channel (R1G1B1).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct MissileCommandDisplayColour {
    pub red: bool,
    pub green: bool,
    pub blue: bool,
}

impl Default for MissileCommandDisplayColour {
    fn default() -> Self {
        Self {
            red: false,
            green: false,
            blue: false,
        }
    }
}

impl fmt::Debug for MissileCommandDisplayColour {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "R: {:?}, G: {:?}, B: {:?}",
            self.red, self.green, self.blue
        )
    }
}

impl MissileCommandDisplayColour {
    pub fn to_rgba(&self) -> (u8, u8, u8, u8) {
        (
            if self.red { 0 } else { 255 },
            if self.green { 0 } else { 255 },
            if self.blue { 0 } else { 255 },
            255,
        )
    }
}
