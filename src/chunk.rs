use crate::opcode::OpCode;
use crate::opcode::OpCode::OpReturn;

pub struct Chunk {
    code: Vec<u8>,
}

impl Chunk {
    pub fn new() -> Chunk {
        Chunk { code: vec!() }
    }

    pub fn count(&self) -> usize {
        self.code.len()
    }

    pub fn write_op_code(&mut self, op_code: OpCode) {
        self.write_byte(op_code.byte());
    }

    pub fn write_byte(&mut self, byte: u8) {
        self.code.push(byte);
    }

    pub fn disassemble(&self, name: &str) {
        println!("== {} ==", name);

        let mut offset = 0;
        while offset < self.count() {
            offset = self.disassemble_instruction(offset);
        }
    }

    fn disassemble_instruction(&self, offset: usize) -> usize {
        print!("{:04} ", offset);

        if let Ok(instruction) = self.code[offset].try_into() {

            match instruction {
                OpReturn => Self::simple_instruction("OP_RETURN", offset)
            }
        } else {
            println!("Unknowm opcode {}", self.code[offset]);
            offset + 1
        }
    }

    fn simple_instruction(name: &str, offset: usize) -> usize {
        println!("{}", name);
        offset + 1
    }
}
