# MiniVM

A beginner-friendly **Stack-Based Virtual Machine** implemented in **Rust**. MiniVM includes an assembler, bytecode encoder/decoder, virtual machine, and disassembler. It demonstrates how a simple instruction set architecture (ISA) can be assembled, executed, and disassembled through a command-line interface.

---

## Features

* Stack-based Virtual Machine
* Custom Instruction Set Architecture (ISA)
* Assembly Language (`.tasm`)
* Bytecode Format (`.tbc`)
* Assembler (`.tasm` → `.tbc`)
* Disassembler (`.tbc` → Assembly)
* Bytecode Reader and Writer
* Runtime Error Handling
* Trace Mode for Debugging
* Command Line Interface using Clap
* Beginner-friendly Rust implementation

---

## Project Structure

```text
minivm/
│
├── Cargo.toml
├── README.md
│
├── programs/
│   ├── add.tasm
│   ├── sub.tasm
│   ├── mul.tasm
│   ├── div.tasm
│   ├── mod.tasm
│   ├── neg.tasm
│   ├── dup.tasm
│   ├── swap.tasm
│   ├── load_store.tasm
│   └── arith.tasm
│
└── src/
    ├── assembler.rs
    ├── bytecode.rs
    ├── cli.rs
    ├── disassembler.rs
    ├── error.rs
    ├── isa.rs
    ├── main.rs
    ├── util.rs
    └── vm.rs
```

---

## Instruction Set

| Instruction | Description                 |
| ----------- | --------------------------- |
| PUSH n      | Push a value onto the stack |
| POP         | Remove the top value        |
| DUP         | Duplicate the top value     |
| SWAP        | Swap the top two values     |
| ADD         | Add two values              |
| SUB         | Subtract two values         |
| MUL         | Multiply two values         |
| DIV         | Divide two values           |
| MOD         | Modulus operation           |
| NEG         | Negate the top value        |
| LOAD n      | Load a global variable      |
| STORE n     | Store a global variable     |
| PRINT       | Print the top value         |
| HALT        | Stop program execution      |

---

## Requirements

* Rust (latest stable)
* Cargo
* Visual Studio Code (recommended)

---

## Build the Project

```bash
cargo build
```

---

## Check for Compilation Errors

```bash
cargo check
```

---

## Format the Source Code

```bash
cargo fmt
```

---

## Lint the Project

```bash
cargo clippy
```

---

## Running the Project

### Assemble a Program

```bash
cargo run -- asm programs/add.tasm programs/add.tbc
```

Example Output

```text
Assembly completed successfully.
```

---

### Execute Bytecode

```bash
cargo run -- run programs/add.tbc
```

Example Output

```text
15
```

---

### Execute with Trace Mode

```bash
cargo run -- run programs/add.tbc --trace
```

Example Output

```text
IP 0000 | Push(5) | Stack []
IP 0001 | Push(10) | Stack [5]
IP 0002 | Add | Stack [5, 10]
IP 0003 | Print | Stack [15]
15
IP 0004 | Halt | Stack []
```

---

### Disassemble Bytecode

```bash
cargo run -- dis programs/add.tbc
```

Example Output

```text
PUSH 5
PUSH 10
ADD
PRINT
HALT
```

---

## Example Assembly Program

```text
PUSH 5
PUSH 10
ADD
PRINT
HALT
```

---

## Runtime Errors

MiniVM detects common runtime errors such as:

* Stack Underflow
* Division by Zero
* Invalid Instructions
* Invalid Bytecode

Example:

```text
Runtime Error: Division by zero at instruction 2
```

---

## Trace Mode

Trace mode displays the current instruction pointer, executed instruction, and stack contents after every instruction.

Example:

```text
IP 0000 | Push(5) | Stack []
IP 0001 | Push(10) | Stack [5]
IP 0002 | Add | Stack [5, 10]
IP 0003 | Print | Stack [15]
```

---

## Learning Objectives

This project demonstrates the following concepts:

* Rust Programming
* Command Line Applications
* Virtual Machines
* Stack-Based Architecture
* Bytecode Encoding and Decoding
* File Handling
* Error Handling
* Modular Project Design

---

## Future Improvements

* Conditional Branch Instructions
* Jump Instructions
* Labels in the Assembler
* Function Calls
* Interactive REPL
* Optimized Bytecode Format
* Unit and Integration Tests
* Register-Based Virtual Machine Variant

---

## Author

**Ankit Mohanty**

---

## License

This project is intended for educational purposes.
