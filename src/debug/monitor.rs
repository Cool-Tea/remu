use crate::debug::{Command, Mode};
use crate::isa::Instruction;
use crate::isa::REG_NAMES;
use crate::remu::Emulator;
use crate::remu::State;

#[derive(Debug, Clone)]
pub struct Monitor {
    emu: Emulator,
    mode: Mode,
}

impl Monitor {
    pub fn new(emu: Emulator, mode: Mode) -> Self {
        Monitor { emu, mode }
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    pub fn load_image(&mut self, img: &str) {
        self.emu.load_image(img);
    }

    pub fn run(&mut self) {
        self.emu.reset();
        self.emu.set_state(State::Running {
            pc: self.emu.get_pc(),
        });
        match self.mode {
            Mode::Normal => self.run_normal(),
            Mode::Debug => self.run_debug(),
        }
    }

    fn run_normal(&mut self) {
        match self.emu.run(u64::MAX) {
            State::Halted { pc, ret_code } => {
                println!("Halted at PC: {pc:#010x}, Return Code: {ret_code}")
            }
            s => {
                unreachable!("REMU should halt, but got state: {:?}", s);
            }
        }
    }

    fn run_debug(&mut self) {
        use std::io::{Write, stdin, stdout};

        let state = loop {
            let pc = self.emu.get_pc();
            let bin_inst = self.emu.get_current_inst();
            let inst = Instruction::decode(bin_inst);
            println!("{pc:#010x} -> {bin_inst:#010x} {inst:?}");

            print!("(remu) ");
            stdout().flush().unwrap();

            let mut buffer = String::new();
            stdin().read_line(&mut buffer).unwrap();

            match Command::parse(buffer.trim()) {
                Some(Command::Help) => {
                    println!("{}", Command::help_msg());
                }
                Some(Command::Continue) => {
                    // TODO:
                    self.emu.run(u64::MAX);
                }
                Some(Command::Quit) => {
                    let state = State::Halted { pc, ret_code: 0 };
                    self.emu.set_state(state);
                    break state;
                }
                Some(Command::Step { count }) => {
                    self.emu.run(count as u64);
                }
                Some(Command::InfoRegs) => {
                    println!("==== GPRS ====");
                    for (i, &value) in self.emu.get_gprs().iter().enumerate() {
                        println!("{:4} {value:#010x}", REG_NAMES[i]);
                    }
                }
                Some(Command::InfoPoints) => {
                    todo!("Display breakpoints and watchpoints");
                }
                Some(Command::Scan { expr, len }) => {
                    if len == 0 {
                        continue;
                    }
                    match self.emu.eval_expr(&expr) {
                        Ok(addr) => {
                            print!("{addr:#010x} ->");
                            for i in 0..len {
                                let data = self.emu.read_memory(addr + i * 4, 4);
                                println!(" {data}");
                            }
                        }
                        Err(e) => {
                            println!("Error '{expr}': {e}");
                        }
                    }
                }
                Some(Command::Print { expr }) => match self.emu.eval_expr(&expr) {
                    Ok(value) => {
                        println!("'{expr}' = {}", value as i32);
                    }
                    Err(e) => {
                        println!("Error '{expr}': {e}");
                    }
                },
                Some(Command::Watchpoint { expr }) => {
                    todo!("Set watchpoint for expression: {expr}");
                }
                Some(Command::Breakpoint { expr }) => {
                    todo!("Set breakpoint for expression: {expr}");
                }
                Some(Command::Deletepoint { id }) => {
                    todo!("Delete watchpoint/breakpoint with ID: {id}");
                }
                None => {
                    println!("Unknown command");
                }
            }

            let state = self.emu.get_state();
            if !matches!(state, State::Running { .. }) {
                break state;
            }
        };

        match state {
            State::Halted { pc, ret_code } => {
                println!("Halted at PC: {pc:#010x}, Return Code: {ret_code}")
            }
            s => {
                unreachable!("REMU should halt, but got state: {:?}", s);
            }
        }
    }
}
