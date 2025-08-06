use paste::paste;

pub const BASE_ADDRESS: u32 = 0x80000000;
pub const REG_NAMES: [&str; 32] = [
    "zero", "ra", "sp", "gp", "tp", "t0", "t1", "t2", "s0", "s1", "a0", "a1", "a2", "a3", "a4",
    "a5", "a6", "a7", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9", "s10", "s11", "t3", "t4",
    "t5", "t6",
];

const R_MASK: u32 = 0b11111110000000000111000001111111;
const I_MASK: u32 = 0b00000000000000000111000001111111;
const S_MASK: u32 = 0b00000000000000000111000001111111;
const B_MASK: u32 = 0b00000000000000000111000001111111;
const U_MASK: u32 = 0b00000000000000000000000001111111;
const J_MASK: u32 = 0b00000000000000000000000001111111;
const N_MASK: u32 = 0b11111111111111111111111111111111;

#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Copy)]
pub enum Instruction {
    // RV32 Base Integer Instructions
    LUI { rd: u8, imm: i32 },
    AUIPC { rd: u8, imm: i32 },
    JAL { rd: u8, imm: i32 },
    JALR { rd: u8, rs1: u8, imm: i32 },
    BEQ { rs1: u8, rs2: u8, imm: i32 },
    BNE { rs1: u8, rs2: u8, imm: i32 },
    BLT { rs1: u8, rs2: u8, imm: i32 },
    BGE { rs1: u8, rs2: u8, imm: i32 },
    BLTU { rs1: u8, rs2: u8, imm: i32 },
    BGEU { rs1: u8, rs2: u8, imm: i32 },
    LB { rd: u8, rs1: u8, imm: i32 },
    LH { rd: u8, rs1: u8, imm: i32 },
    LW { rd: u8, rs1: u8, imm: i32 },
    LBU { rd: u8, rs1: u8, imm: i32 },
    LHU { rd: u8, rs1: u8, imm: i32 },
    SB { rs1: u8, rs2: u8, imm: i32 },
    SH { rs1: u8, rs2: u8, imm: i32 },
    SW { rs1: u8, rs2: u8, imm: i32 },
    ADDI { rd: u8, rs1: u8, imm: i32 },
    SLTI { rd: u8, rs1: u8, imm: i32 },
    SLTIU { rd: u8, rs1: u8, imm: i32 },
    XORI { rd: u8, rs1: u8, imm: i32 },
    ORI { rd: u8, rs1: u8, imm: i32 },
    ANDI { rd: u8, rs1: u8, imm: i32 },
    SLLI { rd: u8, rs1: u8, rs2: u8 },
    SRLI { rd: u8, rs1: u8, rs2: u8 },
    SRAI { rd: u8, rs1: u8, rs2: u8 },
    ADD { rd: u8, rs1: u8, rs2: u8 },
    SUB { rd: u8, rs1: u8, rs2: u8 },
    SLL { rd: u8, rs1: u8, rs2: u8 },
    SLT { rd: u8, rs1: u8, rs2: u8 },
    SLTU { rd: u8, rs1: u8, rs2: u8 },
    XOR { rd: u8, rs1: u8, rs2: u8 },
    SRL { rd: u8, rs1: u8, rs2: u8 },
    SRA { rd: u8, rs1: u8, rs2: u8 },
    OR { rd: u8, rs1: u8, rs2: u8 },
    AND { rd: u8, rs1: u8, rs2: u8 },
    ECALL,
    EBREAK,

    // RV32M Extended Instructions
    MUL { rd: u8, rs1: u8, rs2: u8 },
    MULH { rd: u8, rs1: u8, rs2: u8 },
    MULHSU { rd: u8, rs1: u8, rs2: u8 },
    MULHU { rd: u8, rs1: u8, rs2: u8 },
    DIV { rd: u8, rs1: u8, rs2: u8 },
    DIVU { rd: u8, rs1: u8, rs2: u8 },
    REM { rd: u8, rs1: u8, rs2: u8 },
    REMU { rd: u8, rs1: u8, rs2: u8 },
}

macro_rules! sign_extend {
    ($value:expr, $bits:expr) => {
        if $value & (1 << ($bits - 1)) != 0 {
            $value | !((1 << $bits) - 1)
        } else {
            $value
        } as i32
    };
}

macro_rules! R_inst {
    ($inst:expr, $name:ident) => {{
        let rd: u8 = (($inst >> 7) & 0b11111) as u8;
        let rs1: u8 = (($inst >> 15) & 0b11111) as u8;
        let rs2: u8 = (($inst >> 20) & 0b11111) as u8;
        Instruction::$name { rd, rs1, rs2 }
    }};
}

macro_rules! I_inst {
    ($inst:expr, $name:ident) => {{
        let rd: u8 = (($inst >> 7) & 0b11111) as u8;
        let rs1: u8 = (($inst >> 15) & 0b11111) as u8;
        let imm: i32 = sign_extend!((($inst >> 20) & 0xFFF), 12);
        Instruction::$name { rd, rs1, imm }
    }};
}

macro_rules! S_inst {
    ($inst:expr, $name:ident) => {{
        let rs1: u8 = (($inst >> 15) & 0b11111) as u8;
        let rs2: u8 = (($inst >> 20) & 0b11111) as u8;
        let imm: i32 = sign_extend!(
            ((($inst >> 7) & 0b11111) | (($inst >> 25) & 0b1111111) << 5),
            12
        );
        Instruction::$name { rs1, rs2, imm }
    }};
}

macro_rules! B_inst {
    ($inst:expr, $name:ident) => {{
        let rs1: u8 = (($inst >> 15) & 0b11111) as u8;
        let rs2: u8 = (($inst >> 20) & 0b11111) as u8;
        let imm: i32 = sign_extend!(
            ((($inst >> 7) & 0b1) << 11
                | (($inst >> 8) & 0xF) << 1
                | (($inst >> 25) & 0b111111) << 5
                | (($inst >> 31) & 0b1) << 12),
            13
        );
        Instruction::$name { rs1, rs2, imm }
    }};
}

macro_rules! U_inst {
    ($inst:expr, $name:ident) => {{
        let rd: u8 = (($inst >> 7) & 0b11111) as u8;
        let imm: i32 = sign_extend!(($inst & !0xFFFu32), 20);
        Instruction::$name { rd, imm }
    }};
}

macro_rules! J_inst {
    ($inst:expr, $name:ident) => {{
        let rd: u8 = (($inst >> 7) & 0b11111) as u8;
        let imm: i32 = sign_extend!(
            ((($inst >> 12) & 0xFF) << 12
                | (($inst >> 20) & 0b1) << 11
                | (($inst >> 21) & 0b1111111111) << 1
                | (($inst >> 31) & 0b1) << 20),
            20
        );
        Instruction::$name { rd, imm }
    }};
}

macro_rules! N_inst {
    ($inst:expr, $name:ident) => {{ Instruction::$name }};
}

macro_rules! inst_pattern {
    ($inst:expr, $name:ident, $type:ident, $pattern:literal) => {
        paste! {
            if ($inst & [<$type _MASK>]) == $pattern {
                return [<$type _inst>]!($inst, $name);
            }
        }
    };
}

impl Instruction {
    pub fn decode(inst: u32) -> Self {
        inst_pattern!(inst, LUI, U, 0b00000000000000000000000000110111);
        inst_pattern!(inst, AUIPC, U, 0b00000000000000000000000000010111);
        inst_pattern!(inst, JAL, J, 0b00000000000000000000000001101111);
        inst_pattern!(inst, JALR, I, 0b00000000000000000000000001100111);
        inst_pattern!(inst, BEQ, B, 0b00000000000000000000000001100011);
        inst_pattern!(inst, BNE, B, 0b00000000000000000001000001100011);
        inst_pattern!(inst, BLT, B, 0b00000000000000000100000001100011);
        inst_pattern!(inst, BGE, B, 0b00000000000000000101000001100011);
        inst_pattern!(inst, BLTU, B, 0b00000000000000000110000001100011);
        inst_pattern!(inst, BGEU, B, 0b00000000000000000111000001100011);
        inst_pattern!(inst, LB, I, 0b00000000000000000000000000000011);
        inst_pattern!(inst, LH, I, 0b00000000000000000001000000000011);
        inst_pattern!(inst, LW, I, 0b00000000000000000010000000000011);
        inst_pattern!(inst, LBU, I, 0b00000000000000000100000000000011);
        inst_pattern!(inst, LHU, I, 0b00000000000000000101000000000011);
        inst_pattern!(inst, SB, S, 0b00000000000000000000000000100011);
        inst_pattern!(inst, SH, S, 0b00000000000000000001000000100011);
        inst_pattern!(inst, SW, S, 0b00000000000000000010000000100011);
        inst_pattern!(inst, ADDI, I, 0b00000000000000000000000000010011);
        inst_pattern!(inst, SLTI, I, 0b00000000000000000010000000010011);
        inst_pattern!(inst, SLTIU, I, 0b00000000000000000011000000010011);
        inst_pattern!(inst, XORI, I, 0b00000000000000000100000000010011);
        inst_pattern!(inst, ORI, I, 0b00000000000000000110000000010011);
        inst_pattern!(inst, ANDI, I, 0b00000000000000000111000000010011);
        inst_pattern!(inst, SLLI, R, 0b00000000000000000001000000010011);
        inst_pattern!(inst, SRLI, R, 0b00000000000000000101000000010011);
        inst_pattern!(inst, SRAI, R, 0b01000000000000000101000000010011);
        inst_pattern!(inst, ADD, R, 0b00000000000000000000000000110011);
        inst_pattern!(inst, SUB, R, 0b01000000000000000000000000110011);

        inst_pattern!(inst, MUL, R, 0b00000010000000000000000000110011);
        inst_pattern!(inst, MULH, R, 0b00000010000000000001000000110011);
        inst_pattern!(inst, MULHSU, R, 0b00000010000000000010000000110011);
        inst_pattern!(inst, MULHU, R, 0b00000010000000000011000000110011);
        inst_pattern!(inst, DIV, R, 0b00000010000000000100000000110011);
        inst_pattern!(inst, DIVU, R, 0b00000010000000000101000000110011);
        inst_pattern!(inst, REM, R, 0b00000010000000000110000000110011);
        inst_pattern!(inst, REMU, R, 0b00000010000000000111000000110011);

        inst_pattern!(inst, SLL, R, 0b00000000000000000001000000110011);
        inst_pattern!(inst, SLT, R, 0b00000000000000000010000000110011);
        inst_pattern!(inst, SLTU, R, 0b00000000000000000011000000110011);
        inst_pattern!(inst, XOR, R, 0b00000000000000000100000000110011);
        inst_pattern!(inst, SRL, R, 0b00000000000000000101000000110011);
        inst_pattern!(inst, SRA, R, 0b01000000000000000101000000110011);
        inst_pattern!(inst, OR, R, 0b00000000000000000110000000110011);
        inst_pattern!(inst, AND, R, 0b00000000000000000111000000110011);
        inst_pattern!(inst, ECALL, N, 0b00000000000000000000000001110011);
        inst_pattern!(inst, EBREAK, N, 0b00000000000100000000000001110011);
        panic!("Invalid instruction: {inst:#010x}");
    }
}
