use crate::isa::Op;

use std::fs;
use std::io;
use std::path::Path;

pub fn write_bytecode<P: AsRef<Path>>(path: P, bytes: &[u8]) -> io::Result<()> {
    fs::write(path, bytes)
}

pub fn read_bytecode<P: AsRef<Path>>(path: P) -> io::Result<Vec<u8>> {
    fs::read(path)
}

pub fn write_program<P: AsRef<Path>>(path: P, program: &[Op]) -> io::Result<()> {
    let mut bytes = Vec::new();

    for instruction in program {
        bytes.extend(instruction.encode());
    }

    write_bytecode(path, &bytes)
}

pub fn read_program<P: AsRef<Path>>(path: P) -> Result<Vec<Op>, Box<dyn std::error::Error>> {
    let bytes = read_bytecode(path)?;

    let mut program = Vec::new();
    let mut index = 0;

    while index < bytes.len() {
        let (instruction, size) = Op::decode(&bytes[index..]).ok_or("Invalid bytecode")?;

        program.push(instruction);
        index += size;
    }

    Ok(program)
}
