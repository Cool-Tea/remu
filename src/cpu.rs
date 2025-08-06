use crate::isa::{Instruction, REG_NAMES};
use crate::mem::Memory;
use crate::remu::State;

#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone)]
pub struct CPU {
    pc: u32,
    gpr: [u32; 32],
}

impl CPU {
    pub fn new(pc: u32) -> Self {
        CPU { pc, gpr: [0; 32] }
    }

    pub fn reset(&mut self, pc: u32) {
        self.pc = pc;
        self.gpr.fill(0);
    }

    pub fn get_pc(&self) -> u32 {
        self.pc
    }

    pub fn get_gprs(&self) -> &[u32; 32] {
        &self.gpr
    }

    pub fn get_mapping(&self) -> std::collections::HashMap<String, u32> {
        self.gpr
            .iter()
            .enumerate()
            .map(|(i, &v)| (REG_NAMES[i].to_string(), v))
            .collect()
    }

    pub fn execute(&mut self, n_inst: u64, mem: &mut Memory) -> State {
        let mut state = State::Running { pc: self.pc };
        for _ in 0..n_inst {
            state = self.execute_once(mem);
            if !matches!(state, State::Running { .. }) {
                break;
            }
        }
        state
    }

    pub fn execute_once(&mut self, mem: &mut Memory) -> State {
        let inst = mem.vread(self.pc, 4);
        self.pc = self.pc.wrapping_add(4);
        self.execute_inst(inst, mem)
    }

    fn execute_inst(&mut self, inst: u32, mem: &mut Memory) -> State {
        self.gpr[0] = 0; // x0 is always zero
        match Instruction::decode(inst) {
            // RV32 Base Integer Instructions
            Instruction::LUI { rd, imm } => {
                self.gpr[rd as usize] = imm as u32;
            }
            Instruction::AUIPC { rd, imm } => {
                self.gpr[rd as usize] = self.pc.wrapping_add_signed(imm).wrapping_sub(4);
            }
            Instruction::JAL { rd, imm } => {
                let target = self.pc.wrapping_add_signed(imm).wrapping_sub(4);
                self.gpr[rd as usize] = self.pc;
                self.pc = target;
            }
            Instruction::JALR { rd, rs1, imm } => {
                let target = self.gpr[rs1 as usize].wrapping_add_signed(imm) & !1; // Ensure target is even
                self.gpr[rd as usize] = self.pc;
                self.pc = target;
            }
            Instruction::BEQ { rs1, rs2, imm } => {
                let target = self.pc.wrapping_add_signed(imm).wrapping_sub(4);
                if self.gpr[rs1 as usize] == self.gpr[rs2 as usize] {
                    self.pc = target;
                }
            }
            Instruction::BNE { rs1, rs2, imm } => {
                let target = self.pc.wrapping_add_signed(imm).wrapping_sub(4);
                if self.gpr[rs1 as usize] != self.gpr[rs2 as usize] {
                    self.pc = target;
                }
            }
            Instruction::BLT { rs1, rs2, imm } => {
                let target = self.pc.wrapping_add_signed(imm).wrapping_sub(4);
                if (self.gpr[rs1 as usize] as i32) < (self.gpr[rs2 as usize] as i32) {
                    self.pc = target;
                }
            }
            Instruction::BGE { rs1, rs2, imm } => {
                let target = self.pc.wrapping_add_signed(imm).wrapping_sub(4);
                if (self.gpr[rs1 as usize] as i32) >= (self.gpr[rs2 as usize] as i32) {
                    self.pc = target;
                }
            }
            Instruction::BLTU { rs1, rs2, imm } => {
                let target = self.pc.wrapping_add_signed(imm).wrapping_sub(4);
                if self.gpr[rs1 as usize] < self.gpr[rs2 as usize] {
                    self.pc = target;
                }
            }
            Instruction::BGEU { rs1, rs2, imm } => {
                let target = self.pc.wrapping_add_signed(imm).wrapping_sub(4);
                if self.gpr[rs1 as usize] >= self.gpr[rs2 as usize] {
                    self.pc = target;
                }
            }
            Instruction::LB { rd, rs1, imm } => {
                let address = self.gpr[rs1 as usize].wrapping_add_signed(imm);
                let byte = mem.vread(address, 1) as u8;
                self.gpr[rd as usize] = byte as i32 as u32;
            }
            Instruction::LH { rd, rs1, imm } => {
                let address = self.gpr[rs1 as usize].wrapping_add_signed(imm);
                let half_word = mem.vread(address, 2) as u16;
                self.gpr[rd as usize] = half_word as i32 as u32;
            }
            Instruction::LW { rd, rs1, imm } => {
                let address = self.gpr[rs1 as usize].wrapping_add_signed(imm);
                let word = mem.vread(address, 4);
                self.gpr[rd as usize] = word;
            }
            Instruction::LBU { rd, rs1, imm } => {
                let address = self.gpr[rs1 as usize].wrapping_add_signed(imm);
                let byte = mem.vread(address, 1);
                self.gpr[rd as usize] = byte;
            }
            Instruction::LHU { rd, rs1, imm } => {
                let address = self.gpr[rs1 as usize].wrapping_add_signed(imm);
                let half_word = mem.vread(address, 2);
                self.gpr[rd as usize] = half_word;
            }
            Instruction::SB { rs1, rs2, imm } => {
                let address = self.gpr[rs1 as usize].wrapping_add_signed(imm);
                let byte = (self.gpr[rs2 as usize] & 0xFF) as u8;
                mem.vwrite(address, 1, byte as u32);
            }
            Instruction::SH { rs1, rs2, imm } => {
                let address = self.gpr[rs1 as usize].wrapping_add_signed(imm);
                let half_word = (self.gpr[rs2 as usize] & 0xFFFF) as u16;
                mem.vwrite(address, 2, half_word as u32);
            }
            Instruction::SW { rs1, rs2, imm } => {
                let address = self.gpr[rs1 as usize].wrapping_add_signed(imm);
                let word = self.gpr[rs2 as usize];
                mem.vwrite(address, 4, word);
            }
            Instruction::ADDI { rd, rs1, imm } => {
                self.gpr[rd as usize] = self.gpr[rs1 as usize].wrapping_add_signed(imm);
            }
            Instruction::SLTI { rd, rs1, imm } => {
                self.gpr[rd as usize] = if (self.gpr[rs1 as usize] as i32) < imm {
                    1
                } else {
                    0
                };
            }
            Instruction::SLTIU { rd, rs1, imm } => {
                self.gpr[rd as usize] = if self.gpr[rs1 as usize] < (imm as u32) {
                    1
                } else {
                    0
                };
            }
            Instruction::XORI { rd, rs1, imm } => {
                self.gpr[rd as usize] = self.gpr[rs1 as usize] ^ (imm as u32);
            }
            Instruction::ORI { rd, rs1, imm } => {
                self.gpr[rd as usize] = self.gpr[rs1 as usize] | (imm as u32);
            }
            Instruction::ANDI { rd, rs1, imm } => {
                self.gpr[rd as usize] = self.gpr[rs1 as usize] & (imm as u32);
            }
            Instruction::SLLI {
                rd,
                rs1,
                rs2: shamt,
            } => {
                self.gpr[rd as usize] = self.gpr[rs1 as usize] << shamt;
            }
            Instruction::SRLI {
                rd,
                rs1,
                rs2: shamt,
            } => {
                self.gpr[rd as usize] = self.gpr[rs1 as usize] >> shamt;
            }
            Instruction::SRAI {
                rd,
                rs1,
                rs2: shamt,
            } => {
                self.gpr[rd as usize] = (self.gpr[rs1 as usize] as i32 >> shamt) as u32;
            }
            Instruction::ADD { rd, rs1, rs2 } => {
                self.gpr[rd as usize] = self.gpr[rs1 as usize].wrapping_add(self.gpr[rs2 as usize]);
            }
            Instruction::SUB { rd, rs1, rs2 } => {
                self.gpr[rd as usize] = self.gpr[rs1 as usize].wrapping_sub(self.gpr[rs2 as usize]);
            }
            Instruction::SLL { rd, rs1, rs2 } => {
                self.gpr[rd as usize] = self.gpr[rs1 as usize] << (self.gpr[rs2 as usize] & 0x1F);
            }
            Instruction::SLT { rd, rs1, rs2 } => {
                self.gpr[rd as usize] =
                    if (self.gpr[rs1 as usize] as i32) < (self.gpr[rs2 as usize] as i32) {
                        1
                    } else {
                        0
                    };
            }
            Instruction::SLTU { rd, rs1, rs2 } => {
                self.gpr[rd as usize] = if self.gpr[rs1 as usize] < self.gpr[rs2 as usize] {
                    1
                } else {
                    0
                };
            }
            Instruction::XOR { rd, rs1, rs2 } => {
                self.gpr[rd as usize] = self.gpr[rs1 as usize] ^ self.gpr[rs2 as usize];
            }
            Instruction::SRL { rd, rs1, rs2 } => {
                self.gpr[rd as usize] = self.gpr[rs1 as usize] >> (self.gpr[rs2 as usize] & 0x1F);
            }
            Instruction::SRA { rd, rs1, rs2 } => {
                self.gpr[rd as usize] =
                    (self.gpr[rs1 as usize] as i32 >> (self.gpr[rs2 as usize] & 0x1F)) as u32;
            }
            Instruction::OR { rd, rs1, rs2 } => {
                self.gpr[rd as usize] = self.gpr[rs1 as usize] | self.gpr[rs2 as usize];
            }
            Instruction::AND { rd, rs1, rs2 } => {
                self.gpr[rd as usize] = self.gpr[rs1 as usize] & self.gpr[rs2 as usize];
            }
            Instruction::ECALL => todo!(),
            Instruction::EBREAK => {
                return State::Halted {
                    pc: self.pc.wrapping_sub(4),
                    ret_code: self.gpr[10], // a0 register
                };
            }

            // RV32M Extended Instructions
            Instruction::MUL { rd, rs1, rs2 } => {
                self.gpr[rd as usize] = self.gpr[rs1 as usize].wrapping_mul(self.gpr[rs2 as usize]);
            }
            Instruction::MULH { rd, rs1, rs2 } => {
                let a = self.gpr[rs1 as usize] as i32 as i64;
                let b = self.gpr[rs2 as usize] as i32 as i64;
                self.gpr[rd as usize] = ((a * b) >> 32) as u32;
            }
            Instruction::MULHSU { rd, rs1, rs2 } => {
                let a = self.gpr[rs1 as usize] as i32 as i64;
                let b = self.gpr[rs2 as usize] as i64;
                self.gpr[rd as usize] = ((a * b) >> 32) as u32;
            }
            Instruction::MULHU { rd, rs1, rs2 } => {
                let a = self.gpr[rs1 as usize] as u64;
                let b = self.gpr[rs2 as usize] as u64;
                self.gpr[rd as usize] = ((a * b) >> 32) as u32;
            }
            Instruction::DIV { rd, rs1, rs2 } => {
                if self.gpr[rs2 as usize] == 0 {
                    self.gpr[rd as usize] = u32::MAX; // Division by zero
                } else {
                    let a = self.gpr[rs1 as usize] as i32;
                    let b = self.gpr[rs2 as usize] as i32;
                    self.gpr[rd as usize] = a.wrapping_div(b) as u32;
                }
            }
            Instruction::DIVU { rd, rs1, rs2 } => {
                if self.gpr[rs2 as usize] == 0 {
                    self.gpr[rd as usize] = u32::MAX; // Division by zero
                } else {
                    let a = self.gpr[rs1 as usize];
                    let b = self.gpr[rs2 as usize];
                    self.gpr[rd as usize] = a / b;
                }
            }
            Instruction::REM { rd, rs1, rs2 } => {
                if self.gpr[rs2 as usize] == 0 {
                    self.gpr[rd as usize] = self.gpr[rs1 as usize]; // Remainder by zero
                } else {
                    let a = self.gpr[rs1 as usize] as i32;
                    let b = self.gpr[rs2 as usize] as i32;
                    self.gpr[rd as usize] = a.wrapping_rem(b) as u32;
                }
            }
            Instruction::REMU { rd, rs1, rs2 } => {
                if self.gpr[rs2 as usize] == 0 {
                    self.gpr[rd as usize] = self.gpr[rs1 as usize]; // Remainder by zero
                } else {
                    let a = self.gpr[rs1 as usize];
                    let b = self.gpr[rs2 as usize];
                    self.gpr[rd as usize] = a % b;
                }
            }
        }
        State::Running { pc: self.pc }
    }
}
