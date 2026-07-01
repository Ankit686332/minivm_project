use std::fmt;

#[derive(Debug)]
pub enum VmError {
    StackUnderflow(usize),
    DivisionByZero(usize),
    InvalidGlobal(usize),
    InvalidInstruction(usize),
}

impl fmt::Display for VmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VmError::StackUnderflow(ip) => {
                write!(f, "Stack underflow at instruction {}", ip)
            }

            VmError::DivisionByZero(ip) => {
                write!(f, "Division by zero at instruction {}", ip)
            }

            VmError::InvalidGlobal(ip) => {
                write!(f, "Invalid global access at instruction {}", ip)
            }

            VmError::InvalidInstruction(ip) => {
                write!(f, "Invalid instruction at {}", ip)
            }
        }
    }
}

impl std::error::Error for VmError {}

#[derive(Debug)]
pub enum AssemblerError {
    InvalidInstruction(String),
    MissingOperand(String),
    InvalidNumber(String),
}

impl fmt::Display for AssemblerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AssemblerError::InvalidInstruction(s) => {
                write!(f, "Unknown instruction '{}'", s)
            }

            AssemblerError::MissingOperand(s) => {
                write!(f, "Missing operand for '{}'", s)
            }

            AssemblerError::InvalidNumber(s) => {
                write!(f, "Invalid number '{}'", s)
            }
        }
    }
}

impl std::error::Error for AssemblerError {}
