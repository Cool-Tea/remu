mod config;
mod cpu;
mod isa;
mod mem;
mod remu;
mod utils;

use crate::remu::{emu::REMU, mode::REMUMode, state::REMUState};
use std::{env, process};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <image_file>", args[0]);
        process::exit(1);
    }

    let img = args.get(1).unwrap();

    let mut remu = REMU::new(REMUMode::Normal);
    remu.load_image(img);
    remu.set_mode(REMUMode::Debug);
    match remu.run() {
        REMUState::Running { pc } => {
            unreachable!("REMU should not return to main loop: {pc:#010x}")
        }
        REMUState::Halted { pc, ret_code } => {
            println!("Halted at PC: {pc:#010x}, Return Code: {ret_code}")
        }
    }
}
