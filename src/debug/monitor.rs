use crate::debug::{Command, DBPoint, INST_VIEW_LEN, Mode};
use crate::isa::{Instruction, REG_NAMES};
use crate::remu::{Emulator, State};

#[derive(Debug, Clone)]
pub struct Monitor {
    emu: Emulator,
    mode: Mode,
    points: Vec<DBPoint>,
}

impl Monitor {
    pub fn new(emu: Emulator, mode: Mode) -> Self {
        Monitor {
            emu,
            mode,
            points: Vec::new(),
        }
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

    pub fn print_inst(&self, addr: u32, n_inst: u32) {
        for i in 0..n_inst {
            let pc = addr.wrapping_add(i * 4);
            let bin_inst = self.emu.read_memory(pc, 4);
            let inst = Instruction::decode(bin_inst);
            println!("{pc:#010x} -> {bin_inst:#010x} {inst:?}");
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
            self.print_inst(pc, 1);

            print!("(remu) ");
            stdout().flush().unwrap();

            let mut buffer = String::new();
            stdin().read_line(&mut buffer).unwrap();

            match Command::parse(buffer.trim()) {
                Some(Command::Help) => {
                    println!("{}", Command::help_msg());
                }
                Some(Command::Continue) => {
                    self.run_with_dbpoints(u64::MAX);
                }
                Some(Command::Quit) => {
                    let state = State::Halted { pc, ret_code: 0 };
                    self.emu.set_state(state);
                }
                Some(Command::Step { count }) => {
                    self.run_with_dbpoints(count as u64);
                }
                Some(Command::InfoRegs) => {
                    println!("==== GPRS ====");
                    for (i, &value) in self.emu.get_gprs().iter().enumerate() {
                        println!("{:4} {value:#010x}", REG_NAMES[i]);
                    }
                }
                Some(Command::InfoPoints) => {
                    println!("ID  Type        Expr");
                    for (i, point) in self.points.iter().enumerate() {
                        match point {
                            DBPoint::Breakpoint { addr, cond } => {
                                println!(
                                    "{i:2}  Breakpoint  {addr:#010x} ({})",
                                    cond.as_deref().unwrap_or("no condition")
                                );
                            }
                            DBPoint::Watchpoint { expr, old } => {
                                println!(
                                    "{i:2}  Watchpoint  '{expr}' (last value: {})",
                                    *old as i32
                                );
                            }
                        }
                    }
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
                    let old = match self.emu.eval_expr(&expr) {
                        Ok(value) => value,
                        Err(e) => {
                            println!("{e}");
                            continue;
                        }
                    };
                    let p = DBPoint::new_watchpoint(expr, old);
                    self.points.push(p);
                }
                Some(Command::Breakpoint { expr, cond }) => {
                    let addr = match self.emu.eval_expr(&expr) {
                        Ok(value) => value,
                        Err(e) => {
                            println!("{e}");
                            continue;
                        }
                    };
                    let p = DBPoint::new_breakpoint(addr, cond);
                    self.points.push(p);
                }
                Some(Command::Deletepoint { id }) => {
                    if id as usize >= self.points.len() {
                        println!("Invalid ID: {id}");
                    } else {
                        self.points.remove(id as usize);
                    }
                }
                Some(Command::List { expr }) => {
                    if let Some(expr) = expr {
                        match self.emu.eval_expr(&expr) {
                            Ok(addr) => self.print_inst(addr, INST_VIEW_LEN),
                            Err(e) => println!("{e}"),
                        }
                    } else {
                        self.print_inst(pc, INST_VIEW_LEN);
                    }
                }
                None => {
                    println!("Unknown command");
                }
            }

            let state = self.emu.get_state();
            if matches!(state, State::Halted { .. }) {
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

    fn run_with_dbpoints(&mut self, n_inst: u64) -> State {
        self.emu.set_state(State::Running {
            pc: self.emu.get_pc(),
        });
        for _ in 0..n_inst {
            // Check for breakpoints
            if !matches!(self.check_breakpoints(), State::Running { .. }) {
                break;
            }

            if !matches!(self.emu.step(), State::Running { .. }) {
                break;
            }

            // Check for watchpoints
            if !matches!(self.check_watchpoints(), State::Running { .. }) {
                break;
            }
        }
        self.emu.get_state()
    }

    fn check_breakpoints(&mut self) -> State {
        let pc = self.emu.get_pc();
        for (i, point) in self.points.iter().enumerate() {
            if let DBPoint::Breakpoint { addr, cond } = point {
                if *addr == pc {
                    if let Some(cond) = cond {
                        let value = match self.emu.eval_expr(cond) {
                            Ok(value) => value,
                            _ => continue,
                        };
                        if value != 0 {
                            println!(
                                "Breakpoint {i} hit at {pc:#010x} with condition '{cond}' evaluated to {value}"
                            );
                            self.emu.set_state(State::Stopped { pc });
                            break;
                        }
                    } else {
                        println!("Breakpoint {i} hit at {pc:#010x}");
                        self.emu.set_state(State::Stopped { pc });
                        break;
                    }
                }
            }
        }
        self.emu.get_state()
    }

    fn check_watchpoints(&mut self) -> State {
        let pc = self.emu.get_pc().wrapping_sub(4);
        let mut update: Option<(usize, u32)> = None;
        for (i, point) in self.points.iter().enumerate() {
            if let DBPoint::Watchpoint { expr, old } = point {
                let new_value = match self.emu.eval_expr(expr) {
                    Ok(value) => value,
                    _ => continue,
                };
                if new_value != *old {
                    println!(
                        "Watchpoint {i} triggered at {pc:#010x}: '{expr}' changed from {} to {}",
                        *old as i32, new_value as i32
                    );
                    update = Some((i, new_value));
                    self.emu.set_state(State::Stopped { pc });
                    break;
                }
            }
        }
        if let Some((i, new_value)) = update {
            if let Some(DBPoint::Watchpoint { old, .. }) = self.points.get_mut(i) {
                *old = new_value;
            }
        }
        self.emu.get_state()
    }
}
