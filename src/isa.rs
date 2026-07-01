#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    Push(i64),
    Pop,
    Dup,
    Swap,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Neg,
    Load(u8),
    Store(u8),
    Print,
    Halt,
}

impl Op {
    pub fn opcode(&self) -> u8 {
        match self {
            Op::Push(_) => 0x01,
            Op::Pop => 0x02,
            Op::Dup => 0x03,
            Op::Swap => 0x04,
            Op::Add => 0x10,
            Op::Sub => 0x11,
            Op::Mul => 0x12,
            Op::Div => 0x13,
            Op::Mod => 0x14,
            Op::Neg => 0x15,
            Op::Load(_) => 0x40,
            Op::Store(_) => 0x41,
            Op::Print => 0x60,
            Op::Halt => 0xFF,
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::new();

        bytes.push(self.opcode());

        match self {
            Op::Push(value) => {
                bytes.extend_from_slice(&value.to_le_bytes());
            }

            Op::Load(slot) => {
                bytes.push(*slot);
            }

            Op::Store(slot) => {
                bytes.push(*slot);
            }

            _ => {}
        }

        bytes
    }

    pub fn decode(bytes: &[u8]) -> Option<(Self, usize)> {
        if bytes.is_empty() {
            return None;
        }

        match bytes[0] {
            0x01 => {
                if bytes.len() < 9 {
                    return None;
                }

                let mut data = [0u8; 8];
                data.copy_from_slice(&bytes[1..9]);

                Some((Op::Push(i64::from_le_bytes(data)), 9))
            }

            0x02 => Some((Op::Pop, 1)),
            0x03 => Some((Op::Dup, 1)),
            0x04 => Some((Op::Swap, 1)),
            0x10 => Some((Op::Add, 1)),
            0x11 => Some((Op::Sub, 1)),
            0x12 => Some((Op::Mul, 1)),
            0x13 => Some((Op::Div, 1)),
            0x14 => Some((Op::Mod, 1)),
            0x15 => Some((Op::Neg, 1)),

            0x40 => {
                if bytes.len() < 2 {
                    return None;
                }

                Some((Op::Load(bytes[1]), 2))
            }

            0x41 => {
                if bytes.len() < 2 {
                    return None;
                }

                Some((Op::Store(bytes[1]), 2))
            }

            0x60 => Some((Op::Print, 1)),
            0xFF => Some((Op::Halt, 1)),

            _ => None,
        }
    }
}
