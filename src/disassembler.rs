use crate::bytecode::read_bytecode;
use crate::isa::Op;

use std::error::Error;
use std::path::Path;

pub fn disassemble<P: AsRef<Path>>(path: P) -> Result<(), Box<dyn Error>> {
    let bytes = read_bytecode(path)?;

    let mut index = 0;

    while index < bytes.len() {
        let (instruction, size) = Op::decode(&bytes[index..]).ok_or("Invalid bytecode")?;

        match instruction {
            Op::Push(value) => println!("PUSH {}", value),
            Op::Pop => println!("POP"),
            Op::Dup => println!("DUP"),
            Op::Swap => println!("SWAP"),
            Op::Add => println!("ADD"),
            Op::Sub => println!("SUB"),
            Op::Mul => println!("MUL"),
            Op::Div => println!("DIV"),
            Op::Mod => println!("MOD"),
            Op::Neg => println!("NEG"),
            Op::Load(slot) => println!("LOAD {}", slot),
            Op::Store(slot) => println!("STORE {}", slot),
            Op::Print => println!("PRINT"),
            Op::Halt => println!("HALT"),
        }

        index += size;
    }

    Ok(())
}
