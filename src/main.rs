mod assembler;
mod bytecode;
mod cli;
mod disassembler;
mod error;
mod isa;
mod util;
mod vm;

use assembler::assemble;
use bytecode::{read_program, write_program};
use clap::Parser;
use cli::{Cli, Commands};
use disassembler::disassemble;
use vm::Vm;

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Asm { input, output } => {
            let program = match assemble(&input) {
                Ok(program) => program,
                Err(error) => {
                    eprintln!("Assembly Error: {}", error);
                    return;
                }
            };

            if let Err(error) = write_program(&output, &program) {
                eprintln!("Bytecode Write Error: {}", error);
                return;
            }

            println!("Assembly completed successfully.");
        }

        Commands::Run { input, trace } => {
            let program = match read_program(&input) {
                Ok(program) => program,
                Err(error) => {
                    eprintln!("Bytecode Read Error: {}", error);
                    return;
                }
            };

            let mut vm = Vm::new(trace);

            if let Err(error) = vm.execute(&program) {
                eprintln!("Runtime Error: {}", error);
            }
        }

        Commands::Dis { input } => {
            if let Err(error) = disassemble(&input) {
                eprintln!("Disassembler Error: {}", error);
            }
        }
    }
}
