use crate::lines::Lines;
use crate::opcode::OpCode;
use crate::opcode::OpCode::*;
use crate::value::Value;
use crate::value::ValueArray;

pub struct Chunk {
    code: Vec<u8>,
    constants: ValueArray,
    lines: Lines,
}

impl Chunk {
    pub fn new() -> Chunk {
        Chunk {
            code: vec![],
            constants: ValueArray::new(),
            lines: Lines::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.code.len()
    }

    pub fn write_op_code(&mut self, op_code: OpCode, line: usize) {
        self.write_byte(op_code.byte(), line);
    }

    pub fn write_constant(&mut self, value: Value, line: usize) {
        let constants_offset = self.add_constant(value);
        if constants_offset <= u8::MAX.into() {
            println!("writing constants_offset: {}", constants_offset);
            self.write_op_code(Constant, line);
            self.write_byte(constants_offset.try_into().unwrap(), line);
        }
    }

    fn write_byte(&mut self, byte: u8, line: usize) {
        println!("writing byte {}", byte);
        self.code.push(byte);
        self.lines.add(line);
    }

    fn add_constant(&mut self, value: Value) -> usize {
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

        if offset > 0 && self.lines[offset] == self.lines[offset - 1] {
            print!("   | ")
        } else {
            print!("{:4} ", self.lines[offset])
        }

        if let Ok(instruction) = self.code[offset].try_into() {
            match instruction {
                Constant => self.constant_instruction("OP_CONSTANT", offset),
                ConstantLong => panic!(),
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
