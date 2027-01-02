use crate::cpu_layer::Byte;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackballDisplacement {
    x: u8, // Note: must be restricted to 4 bits, otherwise it gets truncated to that width
    y: u8, // Note: must be restricted to 4 bits, otherwise it gets truncated to that width
}

impl Default for TrackballDisplacement {
    fn default() -> Self {
        Self { x: 0, y: 0 }
    }
}

impl TrackballDisplacement {
    pub fn add_delta(&mut self, x: u8, y: u8) {
        self.x = self.x.wrapping_add(x) & 0x0F;
        self.y = self.y.wrapping_sub(y) & 0x0F; // Missile Command screen coordinates are Up = positive
    }
}

/// https://www.mikesarcade.com/cgi-bin/spies.cgi?action=url&type=dip&page=MissileCommand.txt
/// and https://6502disassembly.com/va-missile-command/MissileCommand.html
#[derive(Debug, Clone, Copy)]
pub struct MissileCommandInput {
    pub coin_right: bool,
    pub coin_centre: bool,
    pub coin_left: bool,

    pub p1_start: bool,
    pub p2_start: bool,

    pub p2_fire_left: bool,
    pub p2_fire_centre: bool,
    pub p2_fire_right: bool,

    pub trackball: TrackballDisplacement,
    pub is_vblank: bool,
    pub self_test: bool,
    pub slam: bool,
    pub tb_horiz_input: bool,
    pub tb_vert_input: bool,
    pub p1_fire_left: bool,
    pub p1_fire_centre: bool,
    pub p1_fire_right: bool,

    pub dip_r8: Byte,
    pub dip_r10: Byte,

    pub ctrld: bool,
}

/// Note: Missile Command tended to use 0 to represent ON.
impl Default for MissileCommandInput {
    fn default() -> Self {
        Self {
            coin_right: false,
            coin_centre: false,
            coin_left: false,
            p1_start: false,
            p2_start: false,
            p2_fire_left: false,
            p2_fire_centre: false,
            p2_fire_right: false,
            trackball: TrackballDisplacement::default(),
            is_vblank: false,
            self_test: false,
            slam: false,
            tb_horiz_input: false,
            tb_vert_input: false,
            p1_fire_left: false,
            p1_fire_centre: false,
            p1_fire_right: false,
            // 6 cities, bonus every 10,000 points, regular cabinet
            dip_r8: 0b00001000,
            // Free play
            dip_r10: 0b00000010,
            ctrld: false,
        }
    }
}

impl MissileCommandInput {
    pub fn read_in0_data(&self) -> Byte {
        if self.ctrld {
            self.read_in0_tb()
        } else {
            self.read_in0_switches()
        }
    }

    fn read_in0_switches(&self) -> Byte {
        let mut data = 0xFF;
        // Slight jank because MC uses 0 = ON
        if self.p2_fire_right {
            data &= !(1 << 0);
        }
        if self.p2_fire_centre {
            data &= !(1 << 1);
        }
        if self.p2_fire_left {
            data &= !(1 << 2);
        }
        if self.p2_start {
            data &= !(1 << 3);
        }
        if self.p1_start {
            data &= !(1 << 4);
        }
        if self.coin_left {
            data &= !(1 << 5);
        }
        if self.coin_centre {
            data &= !(1 << 6);
        }
        if self.coin_right {
            data &= !(1 << 7);
        }
        data
    }

    fn read_in0_tb(&self) -> Byte {
        ((self.trackball.y & 0xF) << 4) | (self.trackball.x & 0x0F)
    }

    pub fn read_in1_data(&self) -> Byte {
        let mut data = 0x7F;
        // Slight jank because MC uses 0 = ON (except for the VBlank flag...)
        if self.p1_fire_right {
            data &= !(1 << 0);
        }
        if self.p1_fire_centre {
            data &= !(1 << 1);
        }
        if self.p1_fire_left {
            data &= !(1 << 2);
        }
        if self.tb_vert_input {
            data &= !(1 << 3);
        }
        if self.tb_horiz_input {
            data &= !(1 << 4);
        }
        if self.slam {
            data &= !(1 << 5);
        }
        if self.self_test {
            data &= !(1 << 6);
        }
        if self.is_vblank {
            data |= 1 << 7;
        }
        data
    }
}
