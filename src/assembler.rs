use crate::error::AssemblerError;
use crate::isa::Op;

use std::fs;
use std::path::Path;

pub fn assemble<P: AsRef<Path>>(path: P) -> Result<Vec<Op>, Box<dyn std::error::Error>> {
    let source = fs::read_to_string(path)?;

    let mut program = Vec::new();

    for (line_number, line) in source.lines().enumerate() {
        let line = line.trim();

        if line.is_empty() || line.starts_with(';') {
            continue;
        }

        let mut parts = line.split_whitespace();

        let instruction = parts.next().unwrap().to_uppercase();

        let op = match instruction.as_str() {
            "PUSH" => {
                let value = parts
                    .next()
                    .ok_or(AssemblerError::MissingOperand(format!(
                        "PUSH (line {})",
                        line_number + 1
                    )))?
                    .parse::<i64>()
                    .map_err(|_| {
                        AssemblerError::InvalidNumber(format!("line {}", line_number + 1))
                    })?;

                Op::Push(value)
            }

            "POP" => Op::Pop,

            "DUP" => Op::Dup,

            "SWAP" => Op::Swap,

            "ADD" => Op::Add,

            "SUB" => Op::Sub,

            "MUL" => Op::Mul,

            "DIV" => Op::Div,

            "MOD" => Op::Mod,

            "NEG" => Op::Neg,

            "LOAD" => {
                let slot = parts
                    .next()
                    .ok_or(AssemblerError::MissingOperand(format!(
                        "LOAD (line {})",
                        line_number + 1
                    )))?
                    .parse::<u8>()
                    .map_err(|_| {
                        AssemblerError::InvalidNumber(format!("line {}", line_number + 1))
                    })?;

                Op::Load(slot)
            }

            "STORE" => {
                let slot = parts
                    .next()
                    .ok_or(AssemblerError::MissingOperand(format!(
                        "STORE (line {})",
                        line_number + 1
                    )))?
                    .parse::<u8>()
                    .map_err(|_| {
                        AssemblerError::InvalidNumber(format!("line {}", line_number + 1))
                    })?;

                Op::Store(slot)
            }

            "PRINT" => Op::Print,

            "HALT" => Op::Halt,

            _ => {
                return Err(Box::new(AssemblerError::InvalidInstruction(format!(
                    "{} (line {})",
                    instruction,
                    line_number + 1
                ))));
            }
        };

        program.push(op);
    }

    Ok(program)
}
