use chunk::Chunk;
use opcode::OpCode;

mod chunk;
mod opcode;
mod value;

fn main() {
    let mut c = Chunk::new();
    let constant = c.add_constant(1.2.into());
    c.write_op_code(OpCode::Constant);
    c.write_byte(constant);
    c.write_op_code(OpCode::Return);
    c.disassemble("test chunk");
}
