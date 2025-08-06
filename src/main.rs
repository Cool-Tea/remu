mod config;
mod cpu;
mod debug;
mod isa;
mod mem;
mod remu;
mod utils;

use crate::debug::{Mode, Monitor};
use crate::remu::Emulator;

fn main() {
    use std::{env, process};

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <image_file>", args[0]);
        process::exit(1);
    }

    let img = args.get(1).unwrap();
    let mut monitor = Monitor::new(Emulator::new(), Mode::Normal);
    monitor.load_image(img);
    monitor.set_mode(Mode::Debug);

    monitor.run();
}
