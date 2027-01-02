use std::fmt;

use crate::machine_layer::bus::Bus;

// These type aliases allow us to be more explicit about our intent.
pub type Byte = u8;
pub type Address = u16;

pub struct CPU6502 {
    accumulator: Byte,
    psr: Byte,   // Processor status register (flags)
    sp: Byte,    // Stack pointer; the lower byte of the stack location
    idx_x: Byte, // Index X register for indirect addressing
    idx_y: Byte, // Index Y register for indirect addressing
    pc: Address, // Program counter; strictly, this was actually formed from two 8-bit registers (PCH and PCL)

    execution_complete: bool,
    execution_start: Address,
    // Returning the number of "cycles" taken to execute the operation
    instructions: [fn(&mut CPU6502, &mut Bus, bool, bool) -> u32; 256],

    // XXX Kinda janky
    previous_int_disable: bool,
}

impl CPU6502 {
    pub fn new() -> Self {
        Self {
            accumulator: 0,
            // On reset, unnamed flags are set
            // (p27 of the programming manual, plus https://6502.org/forum/viewtopic.php?t=7794
            // and https://www.falstad.com/6502/flags.html)
            psr: 0b00100000,
            sp: 0xFF,
            idx_x: 0,
            idx_y: 0,
            pc: 0,
            execution_complete: false,
            execution_start: 0,
            previous_int_disable: false,
            instructions: [
                CPU6502::brk,
                // 0x01
                CPU6502::ora_indirect_x,
                // 0x02
                CPU6502::nop,
                // 0x03
                CPU6502::nop,
                // 0x04
                CPU6502::nop,
                // 0x05
                CPU6502::ora_zero_page,
                // 0x06
                CPU6502::asl_zero_page,
                // 0x07
                CPU6502::nop,
                // 0x08
                CPU6502::php,
                // 0x09
                CPU6502::ora_imm,
                // 0x0A
                CPU6502::asl_a,
                // 0x0B
                CPU6502::nop,
                // 0x0C
                CPU6502::nop,
                // 0x0D
                CPU6502::ora_absolute,
                // 0x0E
                CPU6502::asl_absolute,
                // 0x0F
                CPU6502::nop,
                // 0x10
                CPU6502::bpl,
                // 0x11
                CPU6502::ora_indirect_y,
                // 0x12
                CPU6502::nop,
                // 0x13
                CPU6502::nop,
                // 0x14
                CPU6502::nop,
                // 0x15
                CPU6502::ora_zero_page_x,
                // 0x16
                CPU6502::asl_zero_page_x,
                // 0x17
                CPU6502::nop,
                // 0x18
                CPU6502::clc,
                // 0x19
                CPU6502::ora_absolute_y,
                // 0x1A
                CPU6502::nop,
                // 0x1B
                CPU6502::nop,
                // 0x1C
                CPU6502::nop,
                // 0x1D
                CPU6502::ora_absolute_x,
                // 0x1E
                CPU6502::asl_absolute_x,
                // 0x1F
                CPU6502::nop,
                // 0x20
                CPU6502::jsr,
                // 0x21
                CPU6502::and_indirect_x,
                // 0x22
                CPU6502::nop,
                // 0x23
                CPU6502::nop,
                // 0x24
                CPU6502::bit_zero_page,
                // 0x25
                CPU6502::and_zero_page,
                // 0x26
                CPU6502::rol_zero_page,
                // 0x27
                CPU6502::nop,
                // 0x28
                CPU6502::plp,
                // 0x29
                CPU6502::and_imm,
                // 0x2A
                CPU6502::rol_a,
                // 0x2B
                CPU6502::nop,
                // 0x2C
                CPU6502::bit_absolute,
                // 0x2D
                CPU6502::and_absolute,
                // 0x2E
                CPU6502::rol_absolute,
                // 0x2F
                CPU6502::nop,
                // 0x30
                CPU6502::bmi,
                // 0x31
                CPU6502::and_indirect_y,
                // 0x32
                CPU6502::nop,
                // 0x33
                CPU6502::nop,
                // 0x34
                CPU6502::nop,
                // 0x35
                CPU6502::and_zero_page_x,
                // 0x36
                CPU6502::rol_zero_page_x,
                // 0x37
                CPU6502::nop,
                // 0x38
                CPU6502::sec,
                // 0x39
                CPU6502::and_absolute_y,
                // 0x3A
                CPU6502::nop,
                // 0x3B
                CPU6502::nop,
                // 0x3C
                CPU6502::nop,
                // 0x3D
                CPU6502::and_absolute_x,
                // 0x3E
                CPU6502::rol_absolute_x,
                // 0x3F
                CPU6502::nop,
                // 0x40
                CPU6502::rti,
                // 0x41
                CPU6502::eor_indirect_x,
                // 0x42
                CPU6502::nop,
                // 0x43
                CPU6502::nop,
                // 0x44
                CPU6502::nop,
                // 0x45
                CPU6502::eor_zero_page,
                // 0x46
                CPU6502::lsr_zero_page,
                // 0x47
                CPU6502::nop,
                // 0x48
                CPU6502::pha,
                // 0x49
                CPU6502::eor_imm,
                // 0x4A
                CPU6502::lsr_a,
                // 0x4B
                CPU6502::nop,
                // 0x4C
                CPU6502::jmp_absolute,
                // 0x4D
                CPU6502::eor_absolute,
                // 0x4E
                CPU6502::lsr_absolute,
                // 0x4F
                CPU6502::nop,
                // 0x50
                CPU6502::bvc,
                // 0x51
                CPU6502::eor_indirect_y,
                // 0x52
                CPU6502::nop,
                // 0x53
                CPU6502::nop,
                // 0x54
                CPU6502::nop,
                // 0x55
                CPU6502::eor_zero_page_x,
                // 0x56
                CPU6502::lsr_zero_page_x,
                // 0x57
                CPU6502::nop,
                // 0x58
                CPU6502::cli,
                // 0x59
                CPU6502::eor_absolute_y,
                // 0x5A
                CPU6502::nop,
                // 0x5B
                CPU6502::nop,
                // 0x5C
                CPU6502::nop,
                // 0x5D
                CPU6502::eor_absolute_x,
                // 0x5E
                CPU6502::lsr_absolute_x,
                // 0x5F
                CPU6502::nop,
                // 0x60
                CPU6502::rts,
                // 0x61
                CPU6502::adc_indirect_x,
                // 0x62
                CPU6502::nop,
                // 0x63
                CPU6502::nop,
                // 0x64
                CPU6502::nop,
                // 0x65
                CPU6502::adc_zero_page,
                // 0x66
                CPU6502::ror_zero_page,
                // 0x67
                CPU6502::nop,
                // 0x68
                CPU6502::pla,
                // 0x69
                CPU6502::adc_imm,
                // 0x6A
                CPU6502::ror_a,
                // 0x6B
                CPU6502::nop,
                // 0x6C
                CPU6502::jmp_indirect,
                // 0x6D
                CPU6502::adc_absolute,
                // 0x6E
                CPU6502::ror_absolute,
                // 0x6F
                CPU6502::nop,
                // 0x70
                CPU6502::bvs,
                // 0x71
                CPU6502::adc_indirect_y,
                // 0x72
                CPU6502::nop,
                // 0x73
                CPU6502::nop,
                // 0x74
                CPU6502::nop,
                // 0x75
                CPU6502::adc_zero_page_x,
                // 0x76
                CPU6502::ror_zero_page_x,
                // 0x77
                CPU6502::nop,
                // 0x78
                CPU6502::sei,
                // 0x79
                CPU6502::adc_absolute_y,
                // 0x7A
                CPU6502::nop,
                // 0x7B
                CPU6502::nop,
                // 0x7C
                CPU6502::nop,
                // 0x7D
                CPU6502::adc_absolute_x,
                // 0x7E
                CPU6502::ror_absolute_x,
                // 0x7F
                CPU6502::nop,
                // 0x80
                CPU6502::nop,
                // 0x81
                CPU6502::sta_indirect_x,
                // 0x82
                CPU6502::nop,
                // 0x83
                CPU6502::nop,
                // 0x84
                CPU6502::sty_zero_page,
                // 0x85
                CPU6502::sta_zero_page,
                // 0x86
                CPU6502::stx_zero_page,
                // 0x87
                CPU6502::nop,
                // 0x88
                CPU6502::dey,
                // 0x89
                CPU6502::nop,
                // 0x8A
                CPU6502::txa,
                // 0x8B
                CPU6502::nop,
                // 0x8C
                CPU6502::sty_absolute,
                // 0x8D
                CPU6502::sta_absolute,
                // 0x8E
                CPU6502::stx_absolute,
                // 0x8F
                CPU6502::nop,
                // 0x90
                CPU6502::bcc,
                // 0x91
                CPU6502::sta_indirect_y,
                // 0x92
                CPU6502::nop,
                // 0x93
                CPU6502::nop,
                // 0x94
                CPU6502::sty_zero_page_x,
                // 0x95
                CPU6502::sta_zero_page_x,
                // 0x96
                CPU6502::stx_zero_page_y,
                // 0x97
                CPU6502::nop,
                // 0x98
                CPU6502::tya,
                // 0x99
                CPU6502::sta_absolute_y,
                // 0x9A
                CPU6502::txs,
                // 0x9B
                CPU6502::nop,
                // 0x9C
                CPU6502::nop,
                // 0x9D
                CPU6502::sta_absolute_x,
                // 0x9E
                CPU6502::nop,
                // 0x9F
                CPU6502::nop,
                // 0xA0
                CPU6502::ldy_imm,
                // 0xA1
                CPU6502::lda_indirect_x,
                // 0xA2
                CPU6502::ldx_imm,
                // 0xA3
                CPU6502::nop,
                // 0xA4
                CPU6502::ldy_zero_page,
                // 0xA5
                CPU6502::lda_zero_page,
                // 0xA6
                CPU6502::ldx_zero_page,
                // 0xA7
                CPU6502::nop,
                // 0xA8
                CPU6502::tay,
                // 0xA9
                CPU6502::lda_imm,
                // 0xAA
                CPU6502::tax,
                // 0xAB
                CPU6502::nop,
                // 0xAC
                CPU6502::ldy_absolute,
                // 0xAD
                CPU6502::lda_absolute,
                // 0xAE
                CPU6502::ldx_absolute,
                // 0xAF
                CPU6502::nop,
                // 0xB0
                CPU6502::bcs,
                // 0xB1
                CPU6502::lda_indirect_y,
                // 0xB2
                CPU6502::nop,
                // 0xB3
                CPU6502::nop,
                // 0xB4
                CPU6502::ldy_zero_page_x,
                // 0xB5
                CPU6502::lda_zero_page_x,
                // 0xB6
                CPU6502::ldx_zero_page_y,
                // 0xB7
                CPU6502::nop,
                // 0xB8
                CPU6502::clv,
                // 0xB9
                CPU6502::lda_absolute_y,
                // 0xBA
                CPU6502::tsx,
                // 0xBB
                CPU6502::nop,
                // 0xBC
                CPU6502::ldy_absolute_x,
                // 0xBD
                CPU6502::lda_absolute_x,
                // 0xBE
                CPU6502::ldx_absolute_y,
                // 0xBF
                CPU6502::nop,
                // 0xC0
                CPU6502::cpy_imm,
                // 0xC1
                CPU6502::cmp_indirect_x,
                // 0xC2
                CPU6502::nop,
                // 0xC3
                CPU6502::nop,
                // 0xC4
                CPU6502::cpy_zero_page,
                // 0xC5
                CPU6502::cmp_zero_page,
                // 0xC6
                CPU6502::dec_zero_page,
                // 0xC7
                CPU6502::nop,
                // 0xC8
                CPU6502::iny,
                // 0xC9
                CPU6502::cmp_imm,
                // 0xCA
                CPU6502::dex,
                // 0xCB
                CPU6502::nop,
                // 0xCC
                CPU6502::cpy_absolute,
                // 0xCD
                CPU6502::cmp_absolute,
                // 0xCE
                CPU6502::dec_absolute,
                // 0xCF
                CPU6502::nop,
                // 0xD0
                CPU6502::bne,
                // 0xD1
                CPU6502::cmp_indirect_y,
                // 0xD2
                CPU6502::nop,
                // 0xD3
                CPU6502::nop,
                // 0xD4
                CPU6502::nop,
                // 0xD5
                CPU6502::cmp_zero_page_x,
                // 0xD6
                CPU6502::dec_zero_page_x,
                // 0xD7
                CPU6502::nop,
                // 0xD8
                CPU6502::cld,
                // 0xD9
                CPU6502::cmp_absolute_y,
                // 0xDA
                CPU6502::nop,
                // 0xDB
                CPU6502::nop,
                // 0xDC
                CPU6502::nop,
                // 0xDD
                CPU6502::cmp_absolute_x,
                // 0xDE
                CPU6502::dec_absolute_x,
                // 0xDF
                CPU6502::nop,
                // 0xE0
                CPU6502::cpx_imm,
                // 0xE1
                CPU6502::sbc_indirect_x,
                // 0xE2
                CPU6502::nop,
                // 0xE3
                CPU6502::nop,
                // 0xE4
                CPU6502::cpx_zero_page,
                // 0xE5
                CPU6502::sbc_zero_page,
                // 0xE6
                CPU6502::inc_zero_page,
                // 0xE7
                CPU6502::nop,
                // 0xE8
                CPU6502::inx,
                // 0xE9
                CPU6502::sbc_imm,
                // 0xEA
                CPU6502::nop,
                // 0xEB
                CPU6502::nop,
                // 0xEC
                CPU6502::cpx_absolute,
                // 0xED
                CPU6502::sbc_absolute,
                // 0xEE
                CPU6502::inc_absolute,
                // 0xEF
                CPU6502::nop,
                // 0xF0
                CPU6502::beq,
                // 0xF1
                CPU6502::sbc_indirect_y,
                // 0xF2
                CPU6502::nop,
                // 0xF3
                CPU6502::nop,
                // 0xF4
                CPU6502::nop,
                // 0xF5
                CPU6502::sbc_zero_page_x,
                // 0xF6
                CPU6502::inc_zero_page_x,
                // 0xF7
                CPU6502::nop,
                // 0xF8
                CPU6502::sed,
                // 0xF9
                CPU6502::sbc_absolute_y,
                // 0xFA
                CPU6502::nop,
                // 0xFB
                CPU6502::nop,
                // 0xFC
                CPU6502::nop,
                // 0xFD
                CPU6502::sbc_absolute_x,
                // 0xFE
                CPU6502::inc_absolute_x,
                // 0xFF
                CPU6502::nop,
            ],
        }
    }

    pub fn pc(&self) -> Address {
        self.pc
    }

    /// Executes a reset of the CPU, sending PC (back) to where the start of the program is.
    pub fn restart(&mut self, bus: &Bus) {
        // For more on RESET and other interrupt-like vectors, see the 6500 series manual and
        // https://www.pagetable.com/94
        self.assign_interrupt(true);
        let pcl = bus.read_memory(0xFFFC);
        let pch = bus.read_memory(0xFFFD);
        self.pc = double_byte_from_two_single_bytes(pcl, pch);
        // FIXME First instruction run appears to be the one AFTER where it should be?
    }

    /// Prefer to use `restart()` instead, to initialise PC.
    /// However, this is useful in disassembly mode, where the PC may not be initialised properly.
    pub fn force_pc_to(&mut self, addr: Address) {
        self.pc = addr;
    }

    /// Jumps to an IRQ routine, if any IRQs are pending, respecting the value of the interrupt-disabled flag.
    pub fn service_irq(&mut self, bus: &mut Bus) {
        if bus.irq_pending && !self.interrupt_flag() && !self.previous_int_disable {
            //println!("[CPU] Servicing IRQ");
            self.assign_interrupt(true);
            self.push(bus, self.pch());
            self.push(bus, self.pcl());
            self.push(bus, self.psr);
            let pcl = bus.read_memory(0xFFFE);
            let pch = bus.read_memory(0xFFFF);
            self.pc = double_byte_from_two_single_bytes(pcl, pch);
        }
    }

    /// Jumps to the NMI routine
    pub fn service_nmi(&mut self, bus: &mut Bus) {
        //println!("[CPU] Servicing NMI");
        self.assign_interrupt(true);
        self.push(bus, self.pch());
        self.push(bus, self.pcl());
        self.push(bus, self.psr);
        let pcl = bus.read_memory(0xFFFA);
        let pch = bus.read_memory(0xFFFB);
        self.pc = double_byte_from_two_single_bytes(pcl, pch);
    }

    pub fn run_instruction(
        &mut self,
        bus: &mut Bus,
        execute_mode: bool,
        include_disassembly: bool,
    ) -> u32 {
        let instr_byte = bus.load_instruction(self.pc);
        self.previous_int_disable = self.interrupt_flag();
        (self.instructions[instr_byte as usize])(self, bus, execute_mode, include_disassembly)
    }

    pub fn execution_complete(&self, program_end_addr: usize) -> bool {
        self.execution_complete || self.pc as usize > program_end_addr || self.pc as usize >= 65535
    }

    /// For use with the X register
    fn get_indexed_indirect_addr(&self, bus: &Bus, addr: Byte) -> Address {
        let indexed = addr.wrapping_add(self.idx_x);
        let effective_low = bus.read_memory(indexed as Address);
        let effective_high = bus.read_memory((indexed + 1) as Address);
        double_byte_from_two_single_bytes(effective_low, effective_high)
    }

    /// For use with the Y register
    /// Returns the indexed address and whether a page boundary was crossed
    fn get_indirect_indexed_addr(&self, bus: &Bus, addr: Byte) -> (Address, bool) {
        let effective_low = bus.read_memory(addr as Address);
        let effective_high = bus.read_memory((addr + 1) as Address);
        let effective = double_byte_from_two_single_bytes(effective_low, effective_high);
        let indexed = effective.wrapping_add(self.idx_y as Address);
        let crossed = ((indexed & 0xFF00) >> 8) as Byte == effective_high;
        (indexed, crossed)
    }

    /// For use with the X register
    fn get_indexed_indirect_value(&self, bus: &Bus, addr: Byte) -> Byte {
        bus.read_memory(self.get_indexed_indirect_addr(bus, addr))
    }

    /// For use with the Y register
    /// Returns the value, and whether we crossed a page boundary to get the address.
    /// These page crossings don't affect indirections using the X register, hence why
    /// `get_indexed_indirect_value(bus, )` does not return this tuple also.
    fn get_indirect_indexed_value(&self, bus: &Bus, addr: Byte) -> (Byte, bool) {
        let (indexed, crossed) = self.get_indirect_indexed_addr(bus, addr);
        (bus.read_memory(indexed), crossed)
    }

    fn inc_pc(&mut self, amount: Address) {
        if self.pc as usize + amount as usize >= 65535 {
            self.execution_complete = true;
            println!("Exec complete!");
        }
        self.pc = self.pc.wrapping_add(amount);
    }

    fn carry_flag(&self) -> bool {
        self.psr & 1 == 1
    }

    fn zero_flag(&self) -> bool {
        self.psr & 0b00000010 > 0
    }

    fn interrupt_flag(&self) -> bool {
        self.psr & 0b00000100 > 0
    }

    fn decimal_flag(&self) -> bool {
        self.psr & 0b00001000 > 0
    }

    fn overflow_flag(&self) -> bool {
        self.psr & 0b01000000 > 0
    }

    fn negative_flag(&self) -> bool {
        self.psr & 0b10000000 > 0
    }

    fn pcl(&self) -> Byte {
        (self.pc & 0xFF) as Byte
    }

    fn pch(&self) -> Byte {
        ((self.pc & 0xFF00) >> 8) as Byte
    }

    fn assign_carry(&mut self, set: bool) {
        self.psr = if set {
            self.psr | 1
        } else {
            self.psr & 0b11111110
        };
    }

    fn assign_zero(&mut self, set: bool) {
        self.psr = if set {
            self.psr | 2
        } else {
            self.psr & 0b11111101
        };
    }

    fn assign_interrupt(&mut self, set: bool) {
        self.psr = if set {
            self.psr | 4
        } else {
            self.psr & 0b11111011
        };
    }

    fn assign_decimal(&mut self, set: bool) {
        self.psr = if set {
            self.psr | 8
        } else {
            self.psr & 0b11110111
        };
    }

    fn assign_overflow(&mut self, set: bool) {
        self.psr = if set {
            self.psr | 64
        } else {
            self.psr & 0b10111111
        };
    }

    fn assign_negative(&mut self, set: bool) {
        self.psr = if set {
            self.psr | 128
        } else {
            self.psr & 0b01111111
        };
    }

    // NOP

    /// No-op! Does nothing!
    ///
    /// Define this explicitly for two reasons:
    /// - The opcodes require a function to execute (and this is easier and safer than allowing them to have that field empty)
    /// - This allows us to potentially slot some debugging in here to run whenever we get a NOP
    fn nop(&mut self, _bus: &mut Bus, _execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} NOP", self.pc);
        }
        self.inc_pc(1);
        2
    }

    // Flag interactions

    fn clc(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} CLC", self.pc);
        }
        if execute {
            self.assign_carry(false);
        }
        self.inc_pc(1);
        2
    }

    fn sec(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} SEC", self.pc);
        }
        if execute {
            self.assign_carry(true);
        }
        self.inc_pc(1);
        2
    }

    fn cld(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} CLD", self.pc);
        }
        if execute {
            self.assign_decimal(false);
        }
        self.inc_pc(1);
        2
    }

    fn sed(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} SED", self.pc);
        }
        if execute {
            self.assign_decimal(true);
        }
        self.inc_pc(1);
        2
    }

    fn cli(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} CLI", self.pc);
        }
        if execute {
            self.assign_interrupt(false);
        }
        self.inc_pc(1);
        2
    }

    fn sei(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} SEI", self.pc);
        }
        if execute {
            self.assign_interrupt(true);
        }
        self.inc_pc(1);
        2
    }

    fn clv(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} CLV", self.pc);
        }
        if execute {
            self.assign_overflow(false);
        }
        self.inc_pc(1);
        2
    }

    // ARITHMETIC

    /// Addition with carry
    ///
    /// Sets all the necessary flags; does *not* increment PC.
    /// Handles the addition as binary-coded decimal (BCD) if decimal flag is set; note that in this case only documented
    /// behaviour is used with the flags, ie. only carry is set/reset.
    fn adc(&mut self, value: Byte) -> () {
        if self.decimal_flag() {
            let acc_adj = decimal_adjust_value(self.accumulator);
            let val_adj = decimal_adjust_value(value);

            let mut low = (acc_adj & 0x0F) + (val_adj & 0x0F) + (self.carry_flag() as Byte); // 00001001 + 00000001 + 1 = 00001011 (11)
            // This adjustment skips the A-F hex digits
            if low > 0x09 {
                low += 0x06; // 00010001 (17)
            }

            let mut high = ((acc_adj >> 4) & 0x0F) + ((val_adj >> 4) & 0x0F) + ((low >> 4) & 0x0F); // 00001001 + 0000 + 0001 = 00001010 (10)
            if high > 0x09 {
                high += 0x06; // 00010000 (16)
            }
            self.assign_carry(high > 0x09); // true
            // Theoretically (apparently) shouldn't need the adjust because the operands *should*
            // always be BCD beforehand, but maybe not.
            self.accumulator = decimal_adjust_value((low & 0x0F) | (high & 0x0F) << 4); // adj(00000001) = 1?
        } else {
            let res_with_carry: Address = (self.accumulator as Address)
                .wrapping_add(value as Address)
                .wrapping_add(self.carry_flag() as Address);
            let res = self
                .accumulator
                .wrapping_add(value)
                .wrapping_add(self.carry_flag() as Byte);
            let acc_sign = self.accumulator & 128 > 0;
            let val_sign = value & 128 > 0;
            let res_sign = res & 128 > 0;
            let sign_same = acc_sign == val_sign;

            self.assign_carry(res_with_carry & 256 > 0);
            self.assign_negative(res & 128 > 0);
            self.assign_overflow(sign_same && (acc_sign != res_sign));
            self.assign_zero(res == 0);
            self.accumulator = res;
        }
    }

    fn adc_imm(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let imm = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} ADC #{:#04x}", self.pc, imm);
        }
        if execute {
            self.adc(imm);
        }
        self.inc_pc(2);
        2
    }

    fn adc_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} ADC ${:#04x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr as Address);
            self.adc(val);
        }
        self.inc_pc(2);
        3
    }

    fn adc_zero_page_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} ADC ${}, X", self.pc, addr);
        }
        if execute {
            // ZP addressing wraps because it can only address page zero (per the name) rather than carrying to the next page.
            let val = bus.read_memory((addr.wrapping_add(self.idx_x)) as Address);
            self.adc(val);
        }
        self.inc_pc(2);
        4
    }

    fn adc_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} ADC ${:#04x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr);
            self.adc(val);
        }
        self.inc_pc(3);
        4
    }

    fn adc_absolute_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        let indexed = addr + self.idx_x as Address;
        if disassemble {
            println!("{:#06x} ADC ${}, X", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(indexed);
            self.adc(val);
        }
        self.inc_pc(3);
        if ((indexed & 0xFF00) >> 8) as Byte == high {
            4
        } else {
            5
        }
    }

    fn adc_absolute_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        let indexed = addr + self.idx_y as Address;
        if disassemble {
            println!("{:#06x} ADC ${}, Y", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(indexed);
            self.adc(val);
        }
        self.inc_pc(3);
        if ((indexed & 0xFF00) >> 8) as Byte == high {
            4
        } else {
            5
        }
    }

    fn adc_indirect_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} ADC (${:#04X}, X)", self.pc, addr);
        }
        if execute {
            self.adc(self.get_indexed_indirect_value(bus, addr));
        }
        self.inc_pc(2);
        6
    }

    fn adc_indirect_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        let mut cycles = 5;
        if disassemble {
            println!("{:#06x} ADC (${:#04X}), Y", self.pc, addr);
        }
        if execute {
            let (val, crossed) = self.get_indirect_indexed_value(bus, addr);
            self.adc(val);
            cycles = if crossed { 6 } else { 5 };
        }
        self.inc_pc(2);
        cycles
    }

    /// Decrement memory by one
    ///
    /// Sets the necessary flags but does *not* increment PC
    fn dec(&mut self, bus: &mut Bus, addr: Address) -> () {
        let res = bus.read_memory(addr).wrapping_sub(1);
        bus.write_memory(addr, res);
        self.assign_negative(res & 128 > 0);
        self.assign_zero(res == 0);
    }

    fn dec_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr: Byte = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} DEC ${:#04x}", self.pc, addr);
        }
        if execute {
            self.dec(bus, addr as Address);
        }
        self.inc_pc(2);
        5
    }

    fn dec_zero_page_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr: Byte = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} DEC ${}, X", self.pc, addr);
        }
        if execute {
            // ZP addressing wraps because it can only address page zero (per the name) rather than carrying to the next page.
            let effective = (addr.wrapping_add(self.idx_x)) as Address;
            self.dec(bus, effective);
        }
        self.inc_pc(2);
        6
    }

    fn dec_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} DEC ${:#04x}", self.pc, addr);
        }
        if execute {
            self.dec(bus, addr);
        }
        self.inc_pc(3);
        6
    }

    fn dec_absolute_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} DEC ${}, X", self.pc, addr);
        }
        if execute {
            self.dec(bus, addr + self.idx_x as Address);
        }
        self.inc_pc(3);
        7
    }

    fn dex(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} DEX", self.pc);
        }
        if execute {
            self.idx_x = self.idx_x.wrapping_sub(1);
            self.assign_negative(self.idx_x & 128 > 0);
            self.assign_zero(self.idx_x == 0);
        }
        self.inc_pc(1);
        2
    }

    fn dey(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} DEY", self.pc);
        }
        if execute {
            self.idx_y = self.idx_y.wrapping_sub(1);
            self.assign_negative(self.idx_y & 128 > 0);
            self.assign_zero(self.idx_y == 0);
        }
        self.inc_pc(1);
        2
    }

    /// Increment memory by one
    ///
    /// Sets the necessary flags but does *not* increment PC
    fn inc(&mut self, bus: &mut Bus, addr: Address) -> () {
        let res = bus.read_memory(addr).wrapping_add(1);
        bus.write_memory(addr, res);
        self.assign_negative(res & 128 > 0);
        self.assign_zero(res == 0);
    }

    fn inc_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr: Byte = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} INC ${:#04x}", self.pc, addr);
        }
        if execute {
            self.inc(bus, addr as Address);
        }
        self.inc_pc(2);
        5
    }

    fn inc_zero_page_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr: Byte = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} INC ${}, X", self.pc, addr);
        }
        if execute {
            // ZP addressing wraps because it can only address page zero (per the name) rather than carrying to the next page.
            let effective = (addr.wrapping_add(self.idx_x)) as Address;
            self.inc(bus, effective);
        }
        self.inc_pc(2);
        6
    }

    fn inc_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} INC ${:#04x}", self.pc, addr);
        }
        if execute {
            self.inc(bus, addr);
        }
        self.inc_pc(3);
        6
    }

    fn inc_absolute_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} INC ${}, X", self.pc, addr);
        }
        if execute {
            self.inc(bus, addr + self.idx_x as Address);
        }
        self.inc_pc(3);
        7
    }

    fn inx(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} INX", self.pc);
        }
        if execute {
            self.idx_x = self.idx_x.wrapping_add(1);
            self.assign_negative(self.idx_x & 128 > 0);
            self.assign_zero(self.idx_x == 0);
        }
        self.inc_pc(1);
        2
    }

    fn iny(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} INY", self.pc);
        }
        if execute {
            self.idx_y = self.idx_y.wrapping_add(1);
            self.assign_negative(self.idx_y & 128 > 0);
            self.assign_zero(self.idx_y == 0);
        }
        self.inc_pc(1);
        2
    }

    /// Subtract with borrow
    ///
    /// Sets all the necessary flags; does *not* increment PC.
    fn sbc(&mut self, value: Byte) -> () {
        if !self.decimal_flag() {
            let ones_comp = !value;
            self.adc(ones_comp);
        } else {
            let borrowing = !self.carry_flag();
            let acc_adj = decimal_adjust_value(self.accumulator);
            let val_adj = decimal_adjust_value(value);
            let mut low = (acc_adj & 0x0F) as i16 - (val_adj & 0x0F) as i16 - borrowing as i16;
            let mut high = (acc_adj >> 4) as i16 - (val_adj >> 4) as i16;

            if low < 0 {
                low -= 6;
                high -= 1;
            }

            self.assign_carry(high >= 0);
            if high < 0 {
                high -= 6;
            }

            self.accumulator = (((high as Byte) & 0x0F) << 4) | ((low as Byte) & 0x0F);
        }
    }

    fn sbc_imm(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let imm = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} SBC #{:#04x}", self.pc, imm);
        }
        if execute {
            self.sbc(imm);
        }
        self.inc_pc(2);
        2
    }

    fn sbc_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} SBC ${:#04x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr as Address);
            self.sbc(val);
        }
        self.inc_pc(2);
        3
    }

    fn sbc_zero_page_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} SBC ${:#04x}, X", self.pc, addr);
        }
        if execute {
            // ZP addressing wraps because it can only address page zero (per the name) rather than carrying to the next page.
            let val = bus.read_memory((addr.wrapping_add(self.idx_x)) as Address);
            self.sbc(val);
        }
        self.inc_pc(2);
        4
    }

    fn sbc_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} SBC ${:#06x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr);
            self.sbc(val);
        }
        self.inc_pc(3);
        4
    }

    fn sbc_absolute_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        let indexed = addr + self.idx_x as Address;
        if disassemble {
            println!("{:#06x} SBC ${:#06x}, X", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(indexed);
            self.sbc(val);
        }
        self.inc_pc(3);
        if ((indexed & 0xFF00) >> 8) as Byte == high {
            4
        } else {
            5
        }
    }

    fn sbc_absolute_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        let indexed = addr + self.idx_y as Address;
        if disassemble {
            println!("{:#06x} SBC ${:#06x}, Y", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(indexed);
            self.sbc(val);
        }
        self.inc_pc(3);
        if ((indexed & 0xFF00) >> 8) as Byte == high {
            4
        } else {
            5
        }
    }

    fn sbc_indirect_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} SBC (${:#04X}, X)", self.pc, addr);
        }
        if execute {
            self.sbc(self.get_indexed_indirect_value(bus, addr));
        }
        self.inc_pc(2);
        6
    }

    fn sbc_indirect_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        let mut cycles = 5;
        if disassemble {
            println!("{:#06x} SBC (${:#04X}), Y", self.pc, addr);
        }
        if execute {
            let (val, crossed) = self.get_indirect_indexed_value(bus, addr);
            self.sbc(val);
            cycles = if crossed { 6 } else { 5 };
        }
        self.inc_pc(2);
        cycles
    }

    // LOGICAL

    /// Logical AND with accumulator
    ///
    /// Sets all the necessary flags; does *not* increment PC.
    fn and(&mut self, value: Byte) -> () {
        self.accumulator = self.accumulator & value;
        self.assign_negative(self.accumulator & 128 > 0);
        self.assign_zero(self.accumulator == 0);
    }

    fn and_imm(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let imm = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} AND #{:#04x}", self.pc, imm);
        }
        if execute {
            self.and(imm);
        }
        self.inc_pc(2);
        2
    }

    fn and_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} AND ${:#04x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr as Address);
            self.and(val);
        }
        self.inc_pc(2);
        3
    }

    fn and_zero_page_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} AND ${}, X", self.pc, addr);
        }
        if execute {
            // ZP addressing wraps because it can only address page zero (per the name) rather than carrying to the next page.
            let val = bus.read_memory((addr.wrapping_add(self.idx_x)) as Address);
            self.and(val);
        }
        self.inc_pc(2);
        4
    }

    fn and_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} AND ${:#04x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr);
            self.and(val);
        }
        self.inc_pc(3);
        4
    }

    fn and_absolute_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        let indexed = addr + self.idx_x as Address;
        if disassemble {
            println!("{:#06x} AND ${}, X", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(indexed);
            self.and(val);
        }
        self.inc_pc(3);
        if ((indexed & 0xFF00) >> 8) as Byte == high {
            4
        } else {
            5
        }
    }

    fn and_absolute_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        let indexed = addr + self.idx_y as Address;
        if disassemble {
            println!("{:#06x} AND ${}, Y", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(indexed);
            self.and(val);
        }
        self.inc_pc(3);
        if ((indexed & 0xFF00) >> 8) as Byte == high {
            4
        } else {
            5
        }
    }

    fn and_indirect_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} AND (${:#04X}, X)", self.pc, addr);
        }
        if execute {
            self.and(self.get_indexed_indirect_value(bus, addr));
        }
        self.inc_pc(2);
        6
    }

    fn and_indirect_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} AND (${:#04X}), Y", self.pc, addr);
        }
        if execute {
            let (val, _crossed) = self.get_indirect_indexed_value(bus, addr);
            self.and(val);
        }
        self.inc_pc(2);
        5
    }

    /// Logical OR with accumulator
    ///
    /// Sets the necessary flags but does *not* increment PC
    fn ora(&mut self, value: Byte) {
        self.accumulator = self.accumulator | value;
        self.assign_negative(self.accumulator & 128 > 0);
        self.assign_zero(self.accumulator == 0);
    }

    fn ora_imm(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let imm = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} ORA #{:#04x}", self.pc, imm);
        }
        if execute {
            self.ora(imm);
        }
        self.inc_pc(2);
        2
    }

    fn ora_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} ORA ${:#04x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr as Address);
            self.ora(val);
        }
        self.inc_pc(2);
        3
    }

    fn ora_zero_page_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} ORA ${}, X", self.pc, addr);
        }
        if execute {
            // ZP addressing wraps because it can only address page zero (per the name) rather than carrying to the next page.
            let val = bus.read_memory((addr.wrapping_add(self.idx_x)) as Address);
            self.ora(val);
        }
        self.inc_pc(2);
        4
    }

    fn ora_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} ORA ${:#04x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr);
            self.ora(val);
        }
        self.inc_pc(3);
        4
    }

    fn ora_absolute_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        let indexed = addr + self.idx_x as Address;
        if disassemble {
            println!("{:#06x} ORA ${}, X", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(indexed);
            self.ora(val);
        }
        self.inc_pc(3);
        if ((indexed & 0xFF00) >> 8) as Byte == high {
            4
        } else {
            5
        }
    }

    fn ora_absolute_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        let indexed = addr + self.idx_y as Address;
        if disassemble {
            println!("{:#06x} ORA ${}, Y", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(indexed);
            self.ora(val);
        }
        self.inc_pc(3);
        if ((indexed & 0xFF00) >> 8) as Byte == high {
            4
        } else {
            5
        }
    }

    fn ora_indirect_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} ORA (${:#04X}, X)", self.pc, addr);
        }
        if execute {
            self.ora(self.get_indexed_indirect_value(bus, addr));
        }
        self.inc_pc(2);
        6
    }

    fn ora_indirect_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} ORA (${:#04X}), Y", self.pc, addr);
        }
        if execute {
            let (val, _crossed) = self.get_indirect_indexed_value(bus, addr);
            self.ora(val);
        }
        self.inc_pc(2);
        5
    }

    /// Exclusive OR with accumulator
    ///
    /// Sets the necessary flags but does *not* increment PC
    fn eor(&mut self, value: Byte) {
        self.accumulator = self.accumulator ^ value;
        self.assign_negative(self.accumulator & 128 > 0);
        self.assign_zero(self.accumulator == 0);
    }

    fn eor_imm(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let imm = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} EOR #{:#04x}", self.pc, imm);
        }
        if execute {
            self.eor(imm);
        }
        self.inc_pc(2);
        2
    }

    fn eor_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} EOR ${:#04x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr as Address);
            self.eor(val);
        }
        self.inc_pc(2);
        3
    }

    fn eor_zero_page_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} EOR ${}, X", self.pc, addr);
        }
        if execute {
            // ZP addressing wraps because it can only address page zero (per the name) rather than carrying to the next page.
            let val = bus.read_memory((addr.wrapping_add(self.idx_x)) as Address);
            self.eor(val);
        }
        self.inc_pc(2);
        4
    }

    fn eor_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} EOR ${:#04x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr);
            self.eor(val);
        }
        self.inc_pc(3);
        4
    }

    fn eor_absolute_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        let indexed = addr + self.idx_x as Address;
        if disassemble {
            println!("{:#06x} EOR ${}, X", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(indexed);
            self.eor(val);
        }
        self.inc_pc(3);
        if ((indexed & 0xFF00) >> 8) as Byte == high {
            4
        } else {
            5
        }
    }

    fn eor_absolute_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        let indexed = addr + self.idx_y as Address;
        if disassemble {
            println!("{:#06x} EOR ${}, Y", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(indexed);
            self.eor(val);
        }
        self.inc_pc(3);
        if ((indexed & 0xFF00) >> 8) as Byte == high {
            4
        } else {
            5
        }
    }

    fn eor_indirect_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} EOR (${:#04X}, X)", self.pc, addr);
        }
        if execute {
            self.eor(self.get_indexed_indirect_value(bus, addr));
        }
        self.inc_pc(2);
        6
    }

    fn eor_indirect_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        let mut cycles = 5;
        if disassemble {
            println!("{:#06x} EOR (${:#04X}), Y", self.pc, addr);
        }
        if execute {
            let (val, crossed) = self.get_indirect_indexed_value(bus, addr);
            self.eor(val);
            cycles = if crossed { 6 } else { 5 };
        }
        self.inc_pc(2);
        cycles
    }

    // Interrupts etc

    fn brk(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        println!("{:#06x} BRK", self.pc);
        if disassemble {
            println!("{:#06x} BRK", self.pc);
        }
        if execute {
            self.assign_interrupt(true);
            let (low, high) = bytes_from_double_byte(self.pc + 2);
            self.push(bus, high);
            self.push(bus, low);
            self.push(bus, self.psr | 0b00110000); // The version of PSR pushed to the stack has its B and unnamed flags set
            self.pc = double_byte_from_two_single_bytes(low, high);
        } else {
            self.inc_pc(1);
        }
        7
    }

    fn bit(&mut self, value: Byte) {
        let res = self.accumulator & value;
        self.assign_negative((value & 128) > 0);
        self.assign_overflow((value & 64) > 0);
        self.assign_zero(res == 0);
    }

    fn bit_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} BIT ${:#06x}", self.pc, addr);
        }
        if execute {
            self.bit(bus.read_memory(addr as Address));
        }
        self.inc_pc(2);
        3
    }

    fn bit_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} BIT ${:#06x}", self.pc, addr);
        }
        if execute {
            self.bit(bus.read_memory(addr));
        }
        self.inc_pc(3);
        4
    }

    // Comparisons

    /// Compare memory with accumulator
    ///
    /// Sets the necessary flags but does *not* increment PC
    fn cmp(&mut self, value: Byte) {
        let res = self.accumulator.wrapping_sub(value);
        self.assign_zero(res == 0);
        self.assign_negative(res & 128 > 0);
        self.assign_carry(value <= self.accumulator);
    }

    fn cmp_imm(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let imm = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} CMP #{:#04x}", self.pc, imm);
        }
        if execute {
            self.cmp(imm);
        }
        self.inc_pc(2);
        2
    }

    fn cmp_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} CMP ${:#04x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr as Address);
            self.cmp(val);
        }
        self.inc_pc(2);
        3
    }

    fn cmp_zero_page_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} CMP ${:#04x}, X", self.pc, addr);
        }
        if execute {
            // ZP addressing wraps because it can only address page zero (per the name) rather than carrying to the next page.
            let val = bus.read_memory((addr.wrapping_add(self.idx_x)) as Address);
            self.cmp(val);
        }
        self.inc_pc(2);
        4
    }

    fn cmp_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} CMP ${:#06x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr);
            self.cmp(val);
        }
        self.inc_pc(3);
        4
    }

    fn cmp_absolute_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        let indexed = addr + self.idx_x as Address;
        if disassemble {
            println!("{:#06x} CMP ${:#06x}, X", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(indexed);
            self.cmp(val);
        }
        self.inc_pc(3);
        if ((indexed & 0xFF00) >> 8) as Byte == high {
            4
        } else {
            5
        }
    }

    fn cmp_absolute_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        let indexed = addr + self.idx_y as Address;
        if disassemble {
            println!("{:#06x} CMP ${:#06x}, Y", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(indexed);
            self.cmp(val);
        }
        self.inc_pc(3);
        if ((indexed & 0xFF00) >> 8) as Byte == high {
            4
        } else {
            5
        }
    }

    fn cmp_indirect_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} CMP (${:#04x}, X)", self.pc, addr);
        }
        if execute {
            self.cmp(self.get_indexed_indirect_value(bus, addr));
        }
        self.inc_pc(2);
        6
    }

    fn cmp_indirect_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        let mut cycles = 5;
        if disassemble {
            println!("{:#06x} CMP (${:#04x}), Y", self.pc, addr);
        }
        if execute {
            let (val, crossed) = self.get_indirect_indexed_value(bus, addr);
            self.cmp(val);
            cycles = if crossed { 6 } else { 5 };
        }
        self.inc_pc(2);
        cycles
    }

    /// Compare memory with index X
    ///
    /// Sets the necessary flags but does *not* increment PC
    fn cpx(&mut self, value: Byte) {
        let res = self.idx_x.wrapping_sub(value);
        self.assign_zero(res == 0);
        self.assign_negative(res & 128 > 0);
        self.assign_carry(value <= self.idx_x);
    }

    fn cpx_imm(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let imm = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} CPX #{:#04x}", self.pc, imm);
        }
        if execute {
            self.cpx(imm);
        }
        self.inc_pc(2);
        2
    }

    fn cpx_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} CPX ${:#04x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr as Address);
            self.cpx(val);
        }
        self.inc_pc(2);
        3
    }

    fn cpx_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} CPX ${:#04x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr as Address);
            self.cpx(val);
        }
        self.inc_pc(3);
        4
    }

    /// Compare memory with index Y
    ///
    /// Sets the necessary flags but does *not* increment PC
    fn cpy(&mut self, value: Byte) {
        let res = self.idx_y.wrapping_sub(value);
        self.assign_zero(res == 0);
        self.assign_negative(res & 128 > 0);
        self.assign_carry(value <= self.idx_y);
    }

    fn cpy_imm(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let imm = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} CPY #{:#04x}", self.pc, imm);
        }
        if execute {
            self.cpy(imm);
        }
        self.inc_pc(2);
        2
    }

    fn cpy_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} CPY ${:#04x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr as Address);
            self.cpy(val);
        }
        self.inc_pc(2);
        3
    }

    fn cpy_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} CPY ${:#04x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr);
            self.cpy(val);
        }
        self.inc_pc(3);
        4
    }

    // Stack Ops

    fn push(&mut self, bus: &mut Bus, value: Byte) {
        // This is a constant value added to the SP to get the actual stack address,
        // see page 123 of the MCS6500 Family Programming manual
        let offset_addr: Address = 0x0100;
        let stack_addr = offset_addr + self.sp as Address;
        bus.write_memory(stack_addr, value);
        self.sp = self.sp.wrapping_sub(1);
    }

    fn pull(&mut self, bus: &Bus) -> Byte {
        self.sp = self.sp.wrapping_add(1);
        // This is a constant value added to the SP to get the actual stack address,
        // see page 123 of the MCS6500 Family Programming manual
        let offset_addr: Address = 0x0100;
        let stack_addr = offset_addr + self.sp as Address;
        bus.read_memory(stack_addr)
    }

    fn pha(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} PHA", self.pc);
        }
        if execute {
            self.push(bus, self.accumulator);
        }
        self.inc_pc(1);
        3
    }

    fn php(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} PHP", self.pc);
        }
        if execute {
            self.push(bus, self.psr | 0b00110000); // B and unnamed flags always set when PHP
        }
        self.inc_pc(1);
        3
    }

    fn pla(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} PLA", self.pc);
        }
        if execute {
            self.accumulator = self.pull(bus);
            self.assign_negative(self.accumulator & 128 > 0);
            self.assign_zero(self.accumulator == 0);
        }
        self.inc_pc(1);
        4
    }

    fn plp(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} PLP", self.pc);
        }
        if execute {
            self.psr = self.pull(bus);
        }
        self.inc_pc(1);
        4
    }

    // Shifts

    fn asl_a(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} ASL A", self.pc);
        }
        if execute {
            let result = self.accumulator << 1;
            self.assign_carry(self.accumulator & 0b10000000 > 0);
            self.assign_negative(result & 128 > 0);
            self.assign_zero(result == 0);
            self.accumulator = result;
        }
        self.inc_pc(1);
        2
    }

    fn asl_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} ASL ${:#04x}", self.pc, addr);
        }
        if execute {
            let effective = addr as Address;
            let result = bus.read_memory(effective) << 1;
            self.assign_carry(bus.read_memory(effective) & 0b10000000 > 0);
            self.assign_negative(result & 128 > 0);
            self.assign_zero(result == 0);
            bus.write_memory(effective, result);
        }
        self.inc_pc(2);
        5
    }

    fn asl_zero_page_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} ASL ${}, X", self.pc, addr);
        }
        if execute {
            // ZP addressing wraps because it can only address page zero (per the name) rather than carrying to the next page.
            let effective = (addr.wrapping_add(self.idx_x)) as Address;
            let result = bus.read_memory(effective) << 1;
            self.assign_carry(bus.read_memory(effective) & 0b10000000 > 0);
            self.assign_negative(result & 128 > 0);
            self.assign_zero(result == 0);
            bus.write_memory(effective, result);
        }
        self.inc_pc(2);
        6
    }

    fn asl_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} ASL ${:#04x}", self.pc, addr);
        }
        if execute {
            let result = bus.read_memory(addr) << 1;
            self.assign_carry(bus.read_memory(addr) & 0b10000000 > 0);
            self.assign_negative(result & 128 > 0);
            self.assign_zero(result == 0);
            bus.write_memory(addr, result);
        }
        self.inc_pc(3);
        6
    }

    fn asl_absolute_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} ASL ${}, X", self.pc, addr);
        }
        if execute {
            let effective = addr + self.idx_x as Address;
            let result = bus.read_memory(effective) << 1;
            self.assign_carry(bus.read_memory(effective) & 0b10000000 > 0);
            self.assign_negative(result & 128 > 0);
            self.assign_zero(result == 0);
            bus.write_memory(effective, result);
        }
        self.inc_pc(3);
        7
    }

    fn lsr_a(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} LSR A", self.pc);
        }
        if execute {
            self.assign_carry(self.accumulator & 1 > 0);
            self.assign_negative(false);
            self.accumulator = self.accumulator >> 1;
            self.assign_zero(self.accumulator == 0);
        }
        self.inc_pc(1);
        2
    }

    fn lsr_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} LSR ${:#04x}", self.pc, addr);
        }
        if execute {
            let effective = addr as Address;
            let res = bus.read_memory(effective) >> 1;
            self.assign_carry(bus.read_memory(effective) & 1 > 0);
            self.assign_negative(false);
            bus.write_memory(effective, res);
            self.assign_zero(res == 0);
        }
        self.inc_pc(2);
        5
    }

    fn lsr_zero_page_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} LSR ${}, X", self.pc, addr);
        }
        if execute {
            // ZP addressing wraps because it can only address page zero (per the name) rather than carrying to the next page.
            let effective = (addr.wrapping_add(self.idx_x)) as Address;
            let res = bus.read_memory(effective) >> 1;
            self.assign_carry(bus.read_memory(effective) & 1 > 0);
            self.assign_negative(false);
            bus.write_memory(effective, res);
            self.assign_zero(res == 0);
        }
        self.inc_pc(2);
        6
    }

    fn lsr_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} LSR ${:#04x}", self.pc, addr);
        }
        if execute {
            let res = bus.read_memory(addr) >> 1;
            self.assign_carry(bus.read_memory(addr) & 1 > 0);
            self.assign_negative(false);
            bus.write_memory(addr, res);
            self.assign_zero(res == 0);
        }
        self.inc_pc(3);
        6
    }

    fn lsr_absolute_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} LSR ${}, X", self.pc, addr);
        }
        if execute {
            let effective = addr + self.idx_x as Address;
            let res = bus.read_memory(effective) >> 1;
            self.assign_carry(bus.read_memory(effective) & 1 > 0);
            self.assign_negative(false);
            bus.write_memory(effective, res);
            self.assign_zero(res == 0);
        }
        self.inc_pc(3);
        7
    }

    fn rol_a(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} ROL A", self.pc);
        }
        if execute {
            let should_set_carry = self.accumulator & 128 > 0;

            self.assign_negative(self.accumulator & 64 > 0);
            self.accumulator = self.accumulator << 1;
            if self.carry_flag() {
                self.accumulator = self.accumulator | 1;
            }
            self.assign_carry(should_set_carry);
            self.assign_zero(self.accumulator == 0);
        }
        self.inc_pc(1);
        2
    }

    fn rol_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} ROL ${:#04x}", self.pc, addr);
        }
        if execute {
            let effective = addr as Address;
            let val = bus.read_memory(effective);
            let mut res = val << 1;
            let should_set_carry = val & 128 > 0;

            self.assign_negative(val & 64 > 0);
            if self.carry_flag() {
                res = res | 1;
            }
            self.assign_carry(should_set_carry);
            bus.write_memory(effective, res);
            self.assign_zero(res == 0);
        }
        self.inc_pc(2);
        5
    }

    fn rol_zero_page_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} ROL ${}, X", self.pc, addr);
        }
        if execute {
            // ZP addressing wraps because it can only address page zero (per the name) rather than carrying to the next page.
            let effective = (addr.wrapping_add(self.idx_x)) as Address;
            let val = bus.read_memory(effective);
            let mut res = val << 1;
            let should_set_carry = val & 128 > 0;

            self.assign_negative(val & 64 > 0);
            if self.carry_flag() {
                res = res | 1;
            }
            self.assign_carry(should_set_carry);
            bus.write_memory(effective, res);
            self.assign_zero(res == 0);
        }
        self.inc_pc(2);
        6
    }

    fn rol_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} ROL ${:#04x}", self.pc, addr);
        }
        if execute {
            let val = bus.read_memory(addr);
            let mut res = val << 1;
            let should_set_carry = val & 128 > 0;

            self.assign_negative(val & 64 > 0);
            if self.carry_flag() {
                res = res | 1;
            }
            self.assign_carry(should_set_carry);
            bus.write_memory(addr, res);
            self.assign_zero(res == 0);
        }
        self.inc_pc(3);
        6
    }

    fn rol_absolute_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} ROL ${}, X", self.pc, addr);
        }
        if execute {
            let effective = addr + self.idx_x as Address;
            let val = bus.read_memory(effective);
            let mut res = val << 1;
            let should_set_carry = val & 128 > 0;

            self.assign_negative(val & 64 > 0);
            if self.carry_flag() {
                res = res | 1;
            }
            self.assign_carry(should_set_carry);
            bus.write_memory(effective, res);
            self.assign_zero(res == 0);
        }
        self.inc_pc(3);
        7
    }

    fn ror_a(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} ROR A", self.pc);
        }
        if execute {
            let should_set_carry = self.accumulator & 1 > 0;

            self.accumulator = self.accumulator >> 1;
            self.assign_negative(self.carry_flag());
            if self.carry_flag() {
                self.accumulator = self.accumulator | 128;
            }
            self.assign_zero(self.accumulator == 0);
            self.assign_carry(should_set_carry);
        }
        self.inc_pc(1);
        2
    }

    fn ror_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} ROR ${:#04x}", self.pc, addr);
        }
        if execute {
            let effective = addr as Address;
            let val = bus.read_memory(effective);
            let mut res = val >> 1;
            let should_set_carry = val & 1 > 0;

            if self.carry_flag() {
                res = res | 128;
            }
            self.assign_negative(self.carry_flag());
            self.assign_carry(should_set_carry);
            bus.write_memory(effective, res);
            self.assign_zero(res == 0);
        }
        self.inc_pc(2);
        5
    }

    fn ror_zero_page_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} ROR ${:#04x}, X", self.pc, addr);
        }
        if execute {
            // ZP addressing wraps because it can only address page zero (per the name) rather than carrying to the next page.
            let effective = (addr.wrapping_add(self.idx_x)) as Address;
            let val = bus.read_memory(effective);
            let mut res = val >> 1;
            let should_set_carry = val & 1 > 0;

            if self.carry_flag() {
                res = res | 128;
            }
            self.assign_negative(self.carry_flag());
            self.assign_carry(should_set_carry);
            bus.write_memory(effective, res);
            self.assign_zero(res == 0);
        }
        self.inc_pc(2);
        6
    }

    fn ror_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} ROR ${:#06x}", self.pc, addr);
        }
        if execute {
            let effective = addr as Address;
            let val = bus.read_memory(effective);
            let mut res = val >> 1;
            let should_set_carry = val & 1 > 0;

            if self.carry_flag() {
                res = res | 128;
            }
            self.assign_negative(self.carry_flag());
            self.assign_carry(should_set_carry);
            bus.write_memory(effective, res);
            self.assign_zero(res == 0);
        }
        self.inc_pc(3);
        6
    }

    fn ror_absolute_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} ROR ${:#06x}, X", self.pc, addr);
        }
        if execute {
            let effective = addr + self.idx_x as Address;
            let val = bus.read_memory(effective);
            let mut res = val >> 1;
            let should_set_carry = val & 1 > 0;

            if self.carry_flag() {
                res = res | 128;
            }
            self.assign_negative(self.carry_flag());
            self.assign_carry(should_set_carry);
            bus.write_memory(effective, res);
            self.assign_zero(res == 0);
        }
        self.inc_pc(3);
        7
    }

    // Branches/Jumps

    /// Branches use relative addressing which uses *signed* arithmetic
    fn branch(&mut self, relative_addr: Byte) {
        // Represents a negative number
        if relative_addr & 128 > 0 {
            let relative_pos = (!(relative_addr - 1)) as Address;
            if relative_pos == 2 {
                println!("Infinite loop (branch to self) caught at {:#06x}!", self.pc);
                self.execution_complete = true;
            }
            self.pc -= relative_pos;
        } else {
            self.pc += relative_addr as Address;
        }
    }

    fn bcc(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} BCC ${:#04x}", self.pc, addr);
        }
        let old_pch = self.pch();
        self.inc_pc(2);
        if execute && !self.carry_flag() {
            self.branch(addr);
        }
        if old_pch == self.pch() { 3 } else { 4 }
    }

    fn bcs(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} BCS ${:#04x}", self.pc, addr);
        }
        let old_pch = self.pch();
        self.inc_pc(2);
        if execute && self.carry_flag() {
            self.branch(addr);
        }
        if old_pch == self.pch() { 3 } else { 4 }
    }

    fn beq(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} BEQ ${:#04x}", self.pc, addr);
        }
        let old_pch = self.pch();
        self.inc_pc(2);
        if execute && self.zero_flag() {
            self.branch(addr);
        }
        if old_pch == self.pch() { 3 } else { 4 }
    }

    fn bmi(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} BMI ${:#04x}", self.pc, addr);
        }
        self.inc_pc(2);
        let old_pch = self.pch();
        if execute && self.negative_flag() {
            self.branch(addr);
        }
        if old_pch == self.pch() { 3 } else { 4 }
    }

    fn bne(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} BNE ${:#04x}", self.pc, addr);
        }
        self.inc_pc(2);
        let old_pch = self.pch();
        if execute && !self.zero_flag() {
            self.branch(addr);
        }
        if old_pch == self.pch() { 3 } else { 4 }
    }

    fn bpl(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} BPL ${:#04x}", self.pc, addr);
        }
        let old_pch = self.pch();
        self.inc_pc(2);
        if execute && !self.negative_flag() {
            self.branch(addr);
        }
        if old_pch == self.pch() { 3 } else { 4 }
    }

    fn bvc(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} BVC ${:#04x}", self.pc, addr);
        }
        let old_pch = self.pch();
        self.inc_pc(2);
        if execute && !self.overflow_flag() {
            self.branch(addr);
        }
        if old_pch == self.pch() { 3 } else { 4 }
    }

    fn bvs(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} BVS ${:#04x}", self.pc, addr);
        }
        let old_pch = self.pch();
        self.inc_pc(2);
        if execute && self.overflow_flag() {
            self.branch(addr);
        }
        if old_pch == self.pch() { 3 } else { 4 }
    }

    fn jmp(&mut self, addr: Address) {
        if addr == self.pc {
            self.execution_complete = true;
            println!("Infinite loop caught!");
        } else if addr == self.execution_start {
            self.execution_complete = true;
            println!("Program is looping back to the start!");
        }
        self.pc = addr;
    }

    fn jmp_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} JMP ${:#06x}", self.pc, addr);
        }
        if execute {
            self.jmp(addr);
        } else {
            self.inc_pc(3);
        }
        3
    }

    fn jmp_indirect(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let indirected = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} JMP (${:#06x})", self.pc, indirected);
        }
        if execute {
            let addr_low = bus.read_memory(indirected);
            let addr_high = bus.read_memory(indirected + 1);
            let addr = double_byte_from_two_single_bytes(addr_low, addr_high);
            self.jmp(addr);
        } else {
            self.inc_pc(3);
        }
        5
    }

    fn jsr(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} JSR ${:#06x}", self.pc, addr);
        }
        if execute {
            self.inc_pc(2);
            self.push(bus, self.pch());
            self.push(bus, self.pcl());
            self.jmp(addr);
        } else {
            self.inc_pc(3);
        }
        6
    }

    fn rti(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} RTI", self.pc);
        }
        if execute {
            self.psr = self.pull(bus);
            let low = self.pull(bus);
            let high = self.pull(bus);
            self.pc = double_byte_from_two_single_bytes(low, high);
            self.previous_int_disable = self.interrupt_flag();
        } else {
            self.inc_pc(1);
        }
        6
    }

    fn rts(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} RTS", self.pc);
        }
        if execute {
            let low = self.pull(bus);
            let high = self.pull(bus);
            self.pc = double_byte_from_two_single_bytes(low, high);
        }
        self.inc_pc(1);
        6
    }

    // Load/Store

    /// Loads the given value into the accumulator.
    ///
    /// Sets flags but does *not* set PC.
    fn lda(&mut self, value: Byte) {
        self.accumulator = value;
        self.assign_negative(self.accumulator & 128 > 0);
        self.assign_zero(self.accumulator == 0);
    }

    /// Loads the given value into the X index register.
    ///
    /// Sets flags but does *not* set PC.
    fn ldx(&mut self, value: Byte) {
        self.idx_x = value;
        self.assign_negative(self.idx_x & 128 > 0);
        self.assign_zero(self.idx_x == 0);
    }

    /// Loads the given value into the Y index register.
    ///
    /// Sets flags but does *not* set PC.
    fn ldy(&mut self, value: Byte) {
        self.idx_y = value;
        self.assign_negative(self.idx_y & 128 > 0);
        self.assign_zero(self.idx_y == 0);
    }

    /// Stores accumulator in addr
    ///
    /// Does *not* increment PC.
    fn sta(&mut self, bus: &mut Bus, addr: Address) {
        bus.write_memory(addr, self.accumulator);
    }

    /// Stores X index register in addr
    ///
    /// Does *not* increment PC.
    fn stx(&mut self, bus: &mut Bus, addr: Address) {
        bus.write_memory(addr, self.idx_x);
    }

    /// Stores Y index register in addr
    ///
    /// Does *not* increment PC.
    fn sty(&mut self, bus: &mut Bus, addr: Address) {
        bus.write_memory(addr, self.idx_y);
    }

    fn lda_imm(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let imm = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} LDA #{:#04x}", self.pc, imm);
        }
        if execute {
            self.lda(imm);
        }
        self.inc_pc(2);
        2
    }

    fn lda_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} LDA ${:#06x}", self.pc, addr);
        }
        if execute {
            let value = bus.read_memory(addr as Address);
            self.lda(value);
        }
        self.inc_pc(2);
        3
    }

    fn lda_zero_page_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} LDA ${:#04x}, X", self.pc, addr);
        }
        if execute {
            // ZP addressing wraps because it can only address page zero (per the name) rather than carrying to the next page.
            bus.madsel_active = true;
            let value = bus.read_memory((addr.wrapping_add(self.idx_x)) as Address);
            self.lda(value);
            bus.madsel_active = false;
        }
        self.inc_pc(2);
        4
    }

    fn lda_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} LDA ${:#06x}", self.pc, addr);
        }
        if execute {
            self.lda(bus.read_memory(addr));
        }
        self.inc_pc(3);
        4
    }

    fn lda_absolute_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        let indexed = addr + self.idx_x as Address;
        if disassemble {
            println!("{:#06x} LDA ${:#06x}, X", self.pc, addr);
        }
        if execute {
            self.lda(bus.read_memory(indexed));
        }
        self.inc_pc(3);
        if ((indexed & 0xFF00) >> 8) as Byte == high {
            4
        } else {
            5
        }
    }

    fn lda_absolute_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        let indexed = addr + self.idx_y as Address;
        if disassemble {
            println!("{:#06x} LDA ${:#06x}, Y", self.pc, addr);
        }
        if execute {
            self.lda(bus.read_memory(indexed));
        }
        self.inc_pc(3);
        if ((indexed & 0xFF00) >> 8) as Byte == high {
            4
        } else {
            5
        }
    }

    fn lda_indirect_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} LDA (${:#04x}, X)", self.pc, addr);
        }
        if execute {
            self.lda(self.get_indexed_indirect_value(bus, addr));
        }
        self.inc_pc(2);
        6
    }

    fn lda_indirect_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        let mut cycles = 5;
        if disassemble {
            println!("{:#06x} LDA (${:#04x}), Y", self.pc, addr);
        }
        if execute {
            let (val, crossed) = self.get_indirect_indexed_value(bus, addr);
            self.lda(val);
            cycles = if crossed { 6 } else { 5 };
        }
        self.inc_pc(2);
        cycles
    }

    fn ldx_imm(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let imm = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} LDX #{:#06x}", self.pc, imm);
        }
        if execute {
            self.ldx(imm);
        }
        self.inc_pc(2);
        2
    }

    fn ldx_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} LDX ${:#04x}", self.pc, addr);
        }
        if execute {
            let value = bus.read_memory(addr as Address);
            self.ldx(value);
        }
        self.inc_pc(2);
        3
    }

    fn ldx_zero_page_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} LDX ${}, Y", self.pc, addr);
        }
        if execute {
            // ZP addressing wraps because it can only address page zero (per the name) rather than carrying to the next page.
            let value = bus.read_memory((addr.wrapping_add(self.idx_y)) as Address);
            self.ldx(value);
        }
        self.inc_pc(2);
        4
    }

    fn ldx_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} LDX ${:#04x}", self.pc, addr);
        }
        if execute {
            self.ldx(bus.read_memory(addr));
        }
        self.inc_pc(3);
        4
    }

    fn ldx_absolute_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        let indexed = addr + self.idx_y as Address;
        if disassemble {
            println!("{:#06x} LDX ${}, Y", self.pc, addr);
        }
        if execute {
            self.ldx(bus.read_memory(indexed));
        }
        self.inc_pc(3);
        if ((indexed & 0xFF00) >> 8) as Byte == high {
            4
        } else {
            5
        }
    }

    fn ldy_imm(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let imm = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} LDY #{:#04x}", self.pc, imm);
        }
        if execute {
            self.ldy(imm);
        }
        self.inc_pc(2);
        2
    }

    fn ldy_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} LDY ${:#04x}", self.pc, addr);
        }
        if execute {
            let value = bus.read_memory(addr as Address);
            self.ldy(value);
        }
        self.inc_pc(2);
        3
    }

    fn ldy_zero_page_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} LDY ${}, Y", self.pc, addr);
        }
        if execute {
            // ZP addressing wraps because it can only address page zero (per the name) rather than carrying to the next page.
            let value = bus.read_memory((addr.wrapping_add(self.idx_x)) as Address);
            self.ldy(value);
        }
        self.inc_pc(2);
        4
    }

    fn ldy_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} LDY ${:#04x}", self.pc, addr);
        }
        if execute {
            self.ldy(bus.read_memory(addr));
        }
        self.inc_pc(3);
        4
    }

    fn ldy_absolute_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        let indexed = addr + self.idx_x as Address;
        if disassemble {
            println!("{:#06x} LDY ${}, X", self.pc, addr);
        }
        if execute {
            self.ldy(bus.read_memory(indexed));
        }
        self.inc_pc(3);
        if ((indexed & 0xFF00) >> 8) as Byte == high {
            4
        } else {
            5
        }
    }

    fn sta_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} STA ${:#04x}", self.pc, addr);
        }
        if execute {
            self.sta(bus, addr as Address);
        }
        self.inc_pc(2);
        3
    }

    fn sta_zero_page_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} STA ${}, X", self.pc, addr);
        }
        if execute {
            // ZP addressing wraps because it can only address page zero (per the name) rather than carrying to the next page.
            bus.madsel_active = true;
            self.sta(bus, (addr.wrapping_add(self.idx_x)) as Address);
            bus.madsel_active = false;
        }
        self.inc_pc(2);
        4
    }

    fn sta_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} STA ${:#04x}", self.pc, addr);
        }
        if execute {
            self.sta(bus, addr);
        }
        self.inc_pc(3);
        4
    }

    fn sta_absolute_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} STA ${}, X", self.pc, addr);
        }
        if execute {
            self.sta(bus, addr + self.idx_x as Address);
        }
        self.inc_pc(3);
        5
    }

    fn sta_absolute_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} STA ${}, X", self.pc, addr);
        }
        if execute {
            self.sta(bus, addr + self.idx_y as Address);
        }
        self.inc_pc(3);
        5
    }

    fn sta_indirect_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} STA (${:#04X}, X)", self.pc, addr);
        }
        if execute {
            self.sta(bus, self.get_indexed_indirect_addr(bus, addr));
        }
        self.inc_pc(2);
        6
    }

    fn sta_indirect_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} STA (${:#04X}), Y", self.pc, addr);
        }
        if execute {
            let (effective, _cross) = self.get_indirect_indexed_addr(bus, addr);
            self.sta(bus, effective);
        }
        self.inc_pc(2);
        6
    }

    fn stx_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} STX ${:#04x}", self.pc, addr);
        }
        if execute {
            self.stx(bus, addr as Address);
        }
        self.inc_pc(2);
        3
    }

    fn stx_zero_page_y(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} STX ${}, Y", self.pc, addr);
        }
        if execute {
            self.stx(bus, (addr.wrapping_add(self.idx_y)) as Address);
        }
        self.inc_pc(2);
        4
    }

    fn stx_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} STX ${:#04x}", self.pc, addr);
        }
        if execute {
            self.stx(bus, addr);
        }
        self.inc_pc(3);
        4
    }

    fn sty_zero_page(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} STY ${:#04x}", self.pc, addr);
        }
        if execute {
            self.sty(bus, addr as Address);
        }
        self.inc_pc(2);
        3
    }

    fn sty_zero_page_x(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let addr = bus.read_memory(self.pc + 1);
        if disassemble {
            println!("{:#06x} STY ${}, X", self.pc, addr);
        }
        if execute {
            self.sty(bus, (addr.wrapping_add(self.idx_x)) as Address);
        }
        self.inc_pc(2);
        4
    }

    fn sty_absolute(&mut self, bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        let low = bus.read_memory(self.pc + 1);
        let high = bus.read_memory(self.pc + 2);
        let addr = double_byte_from_two_single_bytes(low, high);
        if disassemble {
            println!("{:#06x} STY ${:#04x}", self.pc, addr);
        }
        if execute {
            self.sty(bus, addr);
        }
        self.inc_pc(3);
        4
    }

    fn tax(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} TAX", self.pc);
        }
        if execute {
            self.idx_x = self.accumulator;
            self.assign_negative(self.idx_x & 128 > 0);
            self.assign_zero(self.idx_x == 0);
        }
        self.inc_pc(1);
        2
    }

    fn tay(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} TAY", self.pc);
        }
        if execute {
            self.idx_y = self.accumulator;
            self.assign_negative(self.idx_y & 128 > 0);
            self.assign_zero(self.idx_y == 0);
        }
        self.inc_pc(1);
        2
    }

    fn tya(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} TYA", self.pc);
        }
        if execute {
            self.accumulator = self.idx_y;
            self.assign_negative(self.accumulator & 128 > 0);
            self.assign_zero(self.accumulator == 0);
        }
        self.inc_pc(1);
        2
    }

    fn tsx(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} TSX", self.pc);
        }
        if execute {
            self.idx_x = self.sp;
            self.assign_negative(self.idx_x & 128 > 0);
            self.assign_zero(self.idx_x == 0);
        }
        self.inc_pc(1);
        2
    }

    fn txa(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} TXA", self.pc);
        }
        if execute {
            self.accumulator = self.idx_x;
            self.assign_negative(self.accumulator & 128 > 0);
            self.assign_zero(self.accumulator == 0);
        }
        self.inc_pc(1);
        2
    }

    fn txs(&mut self, _bus: &mut Bus, execute: bool, disassemble: bool) -> u32 {
        if disassemble {
            println!("{:#06x} TXS", self.pc);
        }
        if execute {
            self.sp = self.idx_x;
        }
        self.inc_pc(1);
        2
    }
}

impl fmt::Debug for CPU6502 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "A   = {:#04x}
            X   = {:#04x}
            Y   = {:#04x}
            PSR = {:#010b}
            PC  = {:#06x}
            SP  = {:#04x}",
            self.accumulator, self.idx_x, self.idx_y, self.psr, self.pc, self.sp
        )
    }
}

/// Concatenates two single-byte values into one 16-bit value. Usually used for constructing memory addresses.
///
/// Note the order of the low and high bytes.
fn double_byte_from_two_single_bytes(low_byte: Byte, high_byte: Byte) -> Address {
    let mut result = low_byte as Address;
    result = result | (high_byte as Address) << 8;
    result
}

fn decimal_adjust_value(value: Byte) -> Byte {
    let low_nib = value & 0x0F;
    let low_dig = if low_nib > 9 { 9 } else { low_nib };
    let high_nib = (value & 0xF0) >> 4;
    let high_dig = if high_nib > 9 { 9 } else { high_nib };
    return low_dig | (high_dig << 4);
}

/// Splits a 16-bit value into two 8-bit values (low, high).
///
/// Note the order of the low and high bytes.
fn bytes_from_double_byte(double_byte: Address) -> (Byte, Byte) {
    (
        (double_byte & 0xFF) as Byte,
        ((double_byte >> 8) & 0x00FF) as Byte,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_address_from_single_bytes() {
        let low: Byte = 0;
        let high: Byte = 0;
        assert_eq!(double_byte_from_two_single_bytes(low, high), 0);
    }

    #[test]
    fn low_byte_address_from_single_bytes() {
        let low: Byte = 11;
        let high: Byte = 0;
        assert_eq!(double_byte_from_two_single_bytes(low, high), 11);
    }

    #[test]
    fn high_byte_address_from_single_bytes() {
        let low: Byte = 0;
        let high: Byte = 11;
        assert_eq!(double_byte_from_two_single_bytes(low, high), 2816);
    }

    #[test]
    fn address_from_single_bytes_both_bytes_set() {
        let low: Byte = 11;
        let high: Byte = 11;
        assert_eq!(double_byte_from_two_single_bytes(low, high), 2827);
    }

    #[test]
    fn address_from_single_bytes_max_value() {
        let low: Byte = 255;
        let high: Byte = 255;
        assert_eq!(double_byte_from_two_single_bytes(low, high), 65535);
    }

    #[test]
    fn decimal_adjust_zero() {
        assert_eq!(decimal_adjust_value(0), 0);
    }

    #[test]
    fn decimal_adjust_one() {
        assert_eq!(decimal_adjust_value(0), 0);
    }

    #[test]
    fn decimal_adjust_low_nibble_greater_than_nine() {
        assert_eq!(decimal_adjust_value(0b00001010), 0b00001001);
    }

    #[test]
    fn decimal_adjust_high_nibble_greater_than_nine() {
        assert_eq!(decimal_adjust_value(0b10100000), 0b10010000);
    }

    #[test]
    fn decimal_adjust_both_nibbles_greater_than_nine() {
        assert_eq!(decimal_adjust_value(0b10101010), 0b10011001);
    }
}
