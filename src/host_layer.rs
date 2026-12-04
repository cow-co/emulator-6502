use crate::machine_layer::MachineMissileCommand;

pub fn run(rom_file: &str, execute_mode: bool, include_disassembly: bool) {
    let mut machine = MachineMissileCommand::new();
    machine.load_rom(rom_file, 0);
    machine.run_machine(execute_mode, include_disassembly);
}