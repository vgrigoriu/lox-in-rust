use crate::opcode::OpCode;
use crate::opcode::OpCode::*;
use crate::value::Value;
use crate::value::ValueArray;

pub struct Chunk {
    code: Vec<u8>,
    constants: ValueArray,
}

impl Chunk {
    pub fn new() -> Chunk {
        Chunk {
            code: vec![],
            constants: ValueArray::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.code.len()
    }

    pub fn write_op_code(&mut self, op_code: OpCode) {
        self.write_byte(op_code.byte());
    }

    pub fn write_byte(&mut self, byte: u8) {
        self.code.push(byte);
    }

    pub fn add_constant(&mut self, value: Value) -> u8 {
        self.constants.write(value);
        self.constants.len() - 1
    }

    pub fn disassemble(&self, name: &str) {
        println!("== {} ==", name);

        let mut offset = 0;
        while offset < self.len() {
            offset = self.disassemble_instruction(offset);
        }
    }

    fn disassemble_instruction(&self, offset: usize) -> usize {
        print!("{:04} ", offset);

        if let Ok(instruction) = self.code[offset].try_into() {
            match instruction {
                Constant => self.constant_instruction("OP_CONSTANT", offset),
                Return => Self::simple_instruction("OP_RETURN", offset),
            }
        } else {
            println!("Unknowm opcode {}", self.code[offset]);
            offset + 1
        }
    }

    fn constant_instruction(&self, name: &str, offset: usize) -> usize {
        let constant = self.code[offset + 1];
        println!("{:-16} {:4} '{}'", name, constant, self.constants[constant]);

        offset + 2
    }

    fn simple_instruction(name: &str, offset: usize) -> usize {
        println!("{}", name);
        offset + 1
    }
}
