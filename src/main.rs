mod host_layer;
mod machine_layer;
mod emulator_layer;

use std::env;

fn main() {
    let cli_args: Vec<String> = env::args().collect();
    if cli_args.len() > 3 {
        let file = cli_args[1].as_str();
        let execute_mode = cli_args[2].as_str().parse::<bool>().unwrap();
        let include_disassembly = cli_args[2].as_str().parse::<bool>().unwrap();
        println!("Running emulation with ROM file {} and execute mode set to {}, with displaying disassembly set to {}...", file, execute_mode, include_disassembly);
        host_layer::run(file, execute_mode, include_disassembly);
    } else {
        println!("You should enter a path to a ROM file, true or false for whether to operate in disassembly-only mode, and true or false for whether to actually execute the code.");
    }
}
