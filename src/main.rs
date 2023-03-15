use chunk::OpCode;
use chunk::Chunk;

mod chunk;

fn main() {
    println!("{:?}", OpCode::OpReturn);

    let c = Chunk::new();
    println!("{}/{}", c.count(), c.capacity());
}
