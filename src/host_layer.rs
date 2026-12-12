use crate::machine_layer::MachineMissileCommand;

pub fn run(rom_file: &str, exec_from: u16, execute_mode: bool, include_disassembly: bool) {
    let mut machine = MachineMissileCommand::new();
    machine.load_rom(rom_file, 0);
    machine.run_machine(exec_from, execute_mode, include_disassembly);
}