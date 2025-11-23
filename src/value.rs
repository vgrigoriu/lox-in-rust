use std::{fmt::Display, ops::Index};

#[repr(transparent)]
#[derive(Copy, Clone)]
pub struct Value(f64);

impl From<f64> for Value {
    fn from(v: f64) -> Self {
        Value(v)
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

pub struct ValueArray {
    values: Vec<Value>,
}

impl ValueArray {
    pub fn new() -> ValueArray {
        ValueArray { values: vec![] }
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn write(&mut self, value: Value) {
        self.values.push(value);
    }
}

impl Index<u8> for ValueArray {
    type Output = Value;

    fn index(&self, index: u8) -> &Value {
        &self.values[index as usize]
    }
}

impl Index<usize> for ValueArray {
    type Output = Value;

    fn index(&self, index: usize) -> &Value {
        &self.values[index]
    }
}
