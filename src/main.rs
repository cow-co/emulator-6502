mod emulator_layer;
mod host_layer;
mod machine_layer;

use clap::Parser;

use crate::host_layer::RunMode;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    file: String,
    #[arg(default_value_t = 0)]
    start_from: u16,
    #[arg(short, long)]
    execute_mode: u8,
    #[arg(short, long)]
    include_disassembly: bool,
}

fn main() {
    let args = Args::parse();
    let run_mode = RunMode::try_from(args.execute_mode).expect("Execution mode is invalid! Must be 0 (only disassemble), 1 (execute but without I/O), or 2 (execute with I/O).");
    println!(
        "Running emulation with ROM file {} from address {} and execute mode set to {:?}, with displaying disassembly set to {:?}...",
        args.file, args.start_from, run_mode, args.include_disassembly
    );
    let mut host = host_layer::EmulatorHost::new();
    host.init(args.file.as_str(), args.start_from); // NOTE: Missile command START is at 0x5001
    host.run(run_mode, args.include_disassembly);
}
