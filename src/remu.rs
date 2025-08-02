use crate::cpu::CPU;
use crate::mem::Memory;

#[derive(Debug, Clone, Copy)]
pub enum REMUState {
    Running { pc: u32 },
    Halted { pc: u32, ret_code: u32 },
    Aborted { pc: u32, ret_code: u32 },
}

impl PartialEq for REMUState {
    fn eq(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Self::Running { pc: _ }, Self::Running { pc: _ })
                | (
                    Self::Halted { pc: _, ret_code: _ },
                    Self::Halted { pc: _, ret_code: _ }
                )
                | (
                    Self::Aborted { pc: _, ret_code: _ },
                    Self::Aborted { pc: _, ret_code: _ }
                )
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum REMUMode {
    Debug,
    Normal,
}

const BASE_ADDRESS: u32 = 0x80000000;
const MEMORY_SIZE: u32 = 1024 * 1024; // 1 MB

#[allow(clippy::upper_case_acronyms)]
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
        remu.mem.write(BASE_ADDRESS, 4, dummy);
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
                use crate::isa::Instruction;
                use std::io::stdin;

                loop {
                    let pc = self.cpu.get_pc();
                    let bin_inst = self.mem.read(pc, 4);
                    let inst = Instruction::decode(bin_inst);
                    println!("{pc:#010x} -> {bin_inst:#010x} {inst:?}");

                    let mut buffer = String::new();
                    stdin().read_line(&mut buffer).unwrap();
                    self.state = self.cpu.execute(1, &mut self.mem);

                    if !matches!(self.state, REMUState::Running { .. }) {
                        break;
                    }
                }
            }
            REMUMode::Normal => {
                self.state = self.cpu.execute(u64::MAX, &mut self.mem);
            }
        }
        self.state
    }
}
