use crate::isa::Instruction;
use crate::mem::Memory;
use crate::remu::REMUState;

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

    pub fn execute(&mut self, n_inst: u64, mem: &mut Memory) -> REMUState {
        for _ in 0..n_inst {
            let inst = mem.read(self.pc, 4);
            self.pc = self.pc.wrapping_add(4);
            let state = self.execute_inst(inst, mem);
            if !matches!(state, REMUState::Running { pc: _ }) {
                return state;
            }
        }
        REMUState::Halted {
            pc: self.pc.wrapping_sub(4),
            ret_code: self.gpr[10],
        }
    }

    fn execute_inst(&mut self, inst: u32, mem: &mut Memory) -> REMUState {
        self.gpr[0] = 0; // x0 is always zero
        match Instruction::decode(inst) {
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
                let byte = mem.read(address, 1) as u8;
                self.gpr[rd as usize] = byte as i32 as u32;
            }
            Instruction::LH { rd, rs1, imm } => {
                let address = self.gpr[rs1 as usize].wrapping_add_signed(imm);
                let half_word = mem.read(address, 2) as u16;
                self.gpr[rd as usize] = half_word as i32 as u32;
            }
            Instruction::LW { rd, rs1, imm } => {
                let address = self.gpr[rs1 as usize].wrapping_add_signed(imm);
                let word = mem.read(address, 4);
                self.gpr[rd as usize] = word;
            }
            Instruction::LBU { rd, rs1, imm } => {
                let address = self.gpr[rs1 as usize].wrapping_add_signed(imm);
                let byte = mem.read(address, 1);
                self.gpr[rd as usize] = byte;
            }
            Instruction::LHU { rd, rs1, imm } => {
                let address = self.gpr[rs1 as usize].wrapping_add_signed(imm);
                let half_word = mem.read(address, 2);
                self.gpr[rd as usize] = half_word;
            }
            Instruction::SB { rs1, rs2, imm } => {
                let address = self.gpr[rs1 as usize].wrapping_add_signed(imm);
                let byte = (self.gpr[rs2 as usize] & 0xFF) as u8;
                mem.write(address, 1, byte as u32);
            }
            Instruction::SH { rs1, rs2, imm } => {
                let address = self.gpr[rs1 as usize].wrapping_add_signed(imm);
                let half_word = (self.gpr[rs2 as usize] & 0xFFFF) as u16;
                mem.write(address, 2, half_word as u32);
            }
            Instruction::SW { rs1, rs2, imm } => {
                let address = self.gpr[rs1 as usize].wrapping_add_signed(imm);
                let word = self.gpr[rs2 as usize];
                mem.write(address, 4, word);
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
                return REMUState::Halted {
                    pc: self.pc.wrapping_sub(4),
                    ret_code: self.gpr[10], // a0 register
                };
            }
        }
        REMUState::Running { pc: self.pc }
    }
}
