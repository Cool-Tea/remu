mod cpu;
mod isa;
mod mem;
mod remu;

use crate::remu::{REMU, REMUMode};
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <image_file>", args[0]);
        process::exit(1);
    }

    let img = args.get(1).unwrap();

    let mut remu = REMU::new(REMUMode::Normal);
    remu.load_image(img);
    remu.set_mode(REMUMode::Debug);
    match remu.run() {
        remu::REMUState::Running { .. } => unreachable!("REMU should not return to main loop"),
        remu::REMUState::Halted { pc, ret_code } => {
            println!("Halted at PC: {pc:#010x}, Return Code: {ret_code}")
        }
        remu::REMUState::Aborted { pc, ret_code } => {
            println!("Aborted at PC: {pc:#010x}, Return Code: {ret_code}");
            process::exit(ret_code as i32);
        }
    }
}
