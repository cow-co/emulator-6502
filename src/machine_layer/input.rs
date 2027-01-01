use crate::cpu_layer::Byte;

#[derive(Clone, Copy, PartialEq, Eq)]
struct TrackballDisplacement {
    x: u8, // Note: must be restricted to 4 bits, otherwise it gets truncated to that width
    y: u8, // Note: must be restricted to 4 bits, otherwise it gets truncated to that width
}

impl Default for TrackballDisplacement {
    fn default() -> Self {
        Self { x: 0, y: 0 }
    }
}

/// https://www.mikesarcade.com/cgi-bin/spies.cgi?action=url&type=dip&page=MissileCommand.txt
/// and https://6502disassembly.com/va-missile-command/MissileCommand.html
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
    pub dip_10: Byte,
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
            dip_10: 0b00000010,
        }
    }
}
