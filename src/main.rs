use chunk::Chunk;
use opcode::OpCode;

mod chunk;
mod lines;
mod opcode;
mod value;

fn main() {
    let mut c = Chunk::new();
    for l in 0_u16..1024 {
        c.write_constant((f64::from(l) / 100_f64).into(), (l / 4).into());
    }
    c.write_op_code(OpCode::Return, 123);
    c.disassemble("test chunk");
}
