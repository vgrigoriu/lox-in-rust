use chunk::Chunk;
use opcode::OpCode;

mod chunk;
mod lines;
mod opcode;
mod value;

fn main() {
    let mut c = Chunk::new();
    c.write_constant(1.2.into(), 123);
    c.write_op_code(OpCode::Return, 123);
    c.disassemble("test chunk");
}
