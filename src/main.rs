mod host_layer;
mod machine_layer;
mod emulator_layer;

use std::env;

fn main() {
    let cli_args: Vec<String> = env::args().collect();
    if cli_args.len() > 2 {
        let file = cli_args[1].as_str();
        let disassemble_mode = cli_args[2].as_str().parse::<bool>().unwrap();
        println!("Running emulation with ROM file {} and disassemble mode set to {}...", file, disassemble_mode);
        host_layer::run(file, disassemble_mode);
    } else {
        println!("You should enter a path to a ROM file, and true or false for whether to use disassembly mode!");
    }
}
