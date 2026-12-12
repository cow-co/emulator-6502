mod host_layer;
mod machine_layer;
mod emulator_layer;

use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    file: String,
    #[arg(default_value_t = 0)]
    start_from: u16,
    #[arg(short, long)]
    execute_mode: bool,
    #[arg(short, long)]
    include_disassembly: bool,
}



fn main() {
    let args = Args::parse();
    println!("Running emulation with ROM file {} from address {} and execute mode set to {:?}, with displaying disassembly set to {:?}...", args.file, args.start_from, args.execute_mode, args.include_disassembly);
    host_layer::run(args.file.as_str(), args.start_from, args.execute_mode, args.include_disassembly);
}
