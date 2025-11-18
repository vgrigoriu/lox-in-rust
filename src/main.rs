use opcode::OpCode;
use chunk::Chunk;

mod chunk;
mod opcode;

fn main() {
    let mut c = Chunk::new();
    c.write_op_code(OpCode::OpReturn);
    c.disassemble("test chunk");
}
