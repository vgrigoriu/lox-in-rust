use OpCode::OpReturn;

#[derive(Copy, Clone)]
#[repr(u8)]
pub enum OpCode {
    OpReturn,
}

impl OpCode {
    pub fn byte(self) -> u8 {
        self as u8
    }
}

impl TryFrom<u8> for OpCode {
    type Error = ();
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(OpReturn),
            _ => Err(())
        }
    }
}
