use crate::config::{BASE_ADDRESS, MEMORY_SIZE, REG_NAMES};
use crate::cpu::CPU;
use crate::isa::Instruction;
use crate::mem::Memory;
use crate::remu::{cmd::REMUCommand, mode::REMUMode, state::REMUState};
use crate::utils::expr::evaluate_with_variables;

#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone)]
pub struct REMU {
    cpu: CPU,
    mem: Memory,
    state: REMUState,
    mode: REMUMode,
}

impl REMU {
    pub fn new(mode: REMUMode) -> Self {
        let mut remu = REMU {
            cpu: CPU::new(BASE_ADDRESS),
            mem: Memory::new(BASE_ADDRESS, MEMORY_SIZE),
            state: REMUState::Running { pc: BASE_ADDRESS },
            mode,
        };
        let dummy = 0b00000000000100000000000001110011;
        remu.mem.pwrite(BASE_ADDRESS, 4, dummy);
        remu
    }

    pub fn load_image(&mut self, img: &str) {
        self.mem.load_image(img);
    }

    pub fn set_mode(&mut self, mode: REMUMode) {
        self.mode = mode;
    }

    pub fn run(&mut self) -> REMUState {
        match self.mode {
            REMUMode::Debug => {
                self.db_repl();
            }
            REMUMode::Normal => {
                self.state = self.cpu.execute(u64::MAX, &mut self.mem);
            }
        }
        self.state
    }

    fn db_repl(&mut self) {
        use std::io::{Write, stdin, stdout};

        loop {
            let pc = self.cpu.get_pc();
            let bin_inst = self.mem.vread(pc, 4);
            let inst = Instruction::decode(bin_inst);
            println!("{pc:#010x} -> {bin_inst:#010x} {inst:?}");

            print!("(remu) ");
            stdout().flush().unwrap();

            let mut buffer = String::new();
            stdin().read_line(&mut buffer).unwrap();

            match REMUCommand::parse(buffer.trim()) {
                Some(REMUCommand::Help) => {
                    println!("{}", REMUCommand::help_msg());
                }
                Some(REMUCommand::Continue) => {
                    // TODO:
                    self.state = self.cpu.execute(u64::MAX, &mut self.mem);
                }
                Some(REMUCommand::Quit) => {
                    self.state = REMUState::Halted { pc, ret_code: 0 };
                    break;
                }
                Some(REMUCommand::Step { count }) => {
                    self.state = self.cpu.execute(count as u64, &mut self.mem);
                }
                Some(REMUCommand::InfoRegs) => {
                    println!("==== GPRS ====");
                    for (i, &value) in self.cpu.get_gprs().iter().enumerate() {
                        println!("{:4} {value:#010x}", REG_NAMES[i]);
                    }
                }
                Some(REMUCommand::InfoPoints) => {
                    todo!("Display breakpoints and watchpoints");
                }
                Some(REMUCommand::Scan { expr, len }) => {
                    if len == 0 {
                        continue;
                    }
                    match evaluate_with_variables(&expr, &self.cpu.get_mapping()) {
                        Ok(addr) => {
                            print!("{addr:#010x} ->");
                            for i in 0..len {
                                let data = self.mem.vread(addr + i * 4, 4);
                                println!(" {data}");
                            }
                        }
                        Err(e) => {
                            println!("Error '{expr}': {e}");
                        }
                    }
                }
                Some(REMUCommand::Print { expr }) => {
                    match evaluate_with_variables(&expr, &self.cpu.get_mapping()) {
                        Ok(value) => {
                            println!("'{expr}' = {}", value as i32);
                        }
                        Err(e) => {
                            println!("Error '{expr}': {e}");
                        }
                    }
                }
                Some(REMUCommand::Watchpoint { expr }) => {
                    todo!("Set watchpoint for expression: {expr}");
                }
                Some(REMUCommand::Breakpoint { expr }) => {
                    todo!("Set breakpoint for expression: {expr}");
                }
                Some(REMUCommand::Deletepoint { id }) => {
                    todo!("Delete watchpoint/breakpoint with ID: {id}");
                }
                None => {
                    println!("Unknown command");
                }
            }
            if !matches!(self.state, REMUState::Running { .. }) {
                break;
            }
        }
    }
}
