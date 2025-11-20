use std::ops::Index;

struct Line {
    line: usize,
    count: u8,
}

pub struct Lines {
    lines: Vec<Line>,
}

impl Lines {
    pub fn new() -> Self {
        Lines { lines: vec![] }
    }
    pub fn add(&mut self, line: usize) {
        if let Some(last_line) = self.lines.last_mut()
            && last_line.line == line
        {
            last_line.count += 1;
        } else {
            self.lines.push(Line { line, count: 1 });
        }
    }
}

impl Index<usize> for Lines {
    type Output = usize;

    fn index(&self, offset: usize) -> &usize {
        let mut remaining_offset = offset;
        for Line { line, count: c } in &self.lines {
            let count = (*c).into();
            if remaining_offset < count {
                return line;
            }
            remaining_offset -= count;
        }
        &0
    }
}
