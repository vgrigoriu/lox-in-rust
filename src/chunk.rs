#[derive(Debug)]
pub enum OpCode {
    OpReturn,
}

pub struct Chunk {
    // How many bytes are in use (as opposed to the actual length of the slice, which might be bigger).
    count: usize,
    code: Box<[u8]>,
}

impl Chunk {
    pub fn new() -> Chunk {
        Chunk { count: 0, code: Box::new([]) }
    }

    pub fn capacity(&self) -> usize {
        self.code.len()
    }

    pub fn count(&self) -> usize {
        self.count
    }
}
