use crate::cpu::CPU;
use crate::isa::BASE_ADDRESS;
use crate::mem::Memory;
use crate::remu::{MEMORY_SIZE, State};
use crate::utils::expr::evaluate_expr;

#[derive(Debug, Clone)]
pub struct Emulator {
    cpu: CPU,
    mem: Memory,
    state: State,
}

impl Emulator {
    pub fn new() -> Self {
        Emulator {
            cpu: CPU::new(BASE_ADDRESS),
            mem: Memory::new(BASE_ADDRESS, MEMORY_SIZE),
            state: State::Stopped { pc: BASE_ADDRESS },
        }
    }

    /* CPU operations */

    pub fn get_pc(&self) -> u32 {
        self.cpu.get_pc()
    }

    pub fn get_gprs(&self) -> &[u32; 32] {
        self.cpu.get_gprs()
    }

    /* Memory operations */

    pub fn load_image(&mut self, img: &str) {
        self.mem.load_image(img);
    }

    pub fn read_memory(&self, addr: u32, size: u32) -> u32 {
        self.mem.vread(addr, size)
    }

    /* Emulator related */

    pub fn reset(&mut self) {
        self.cpu.reset(BASE_ADDRESS);
        self.state = State::Stopped { pc: BASE_ADDRESS };
    }

    pub fn get_state(&self) -> State {
        self.state
    }

    pub fn set_state(&mut self, state: State) {
        self.state = state;
    }

    // pub fn get_current_inst(&self) -> u32 {
    //     let pc = self.cpu.get_pc();
    //     self.mem.vread(pc, 4)
    // }

    pub fn eval_expr(&self, expr: &str) -> Result<u32, String> {
        evaluate_expr(expr, &self.cpu.get_mapping(), &self.mem)
    }

    pub fn step(&mut self) -> State {
        self.state = self.cpu.execute_once(&mut self.mem);
        self.state
    }

    pub fn run(&mut self, n_inst: u64) -> State {
        self.state = self.cpu.execute(n_inst, &mut self.mem);
        self.state
    }
}
