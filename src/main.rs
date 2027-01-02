mod cpu_layer;
mod host_layer;
mod machine_layer;

use std::path::PathBuf;

use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    file: PathBuf,
    #[arg(short, long)]
    only_disassemble: bool,
    #[arg(short, long)]
    load_rom_at_address: u16,
}

fn main() {
    let args = Args::parse();
    let mut host = host_layer::EmulatorHost::new();
    host.init(&args.file, args.load_rom_at_address);
    host.run(args.only_disassemble);
}
