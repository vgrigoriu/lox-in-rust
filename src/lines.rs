use std::ops::Index;

pub struct Lines {
    lines: Vec<usize>,
}

impl Lines {
    pub fn new() -> Self {
        Lines { lines: vec![] }
    }
    pub fn add(&mut self, line: usize) {
        self.lines.push(line)
    }
}

impl Index<usize> for Lines {
    type Output = usize;

    fn index(&self, offset: usize) -> &usize {
        &self.lines[offset]
    }
}
