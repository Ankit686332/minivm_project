use crate::error::VmError;
use crate::isa::Op;

pub struct Vm {
    stack: Vec<i64>,
    globals: [i64; 256],
    trace: bool,
}

impl Vm {
    pub fn new(trace: bool) -> Self {
        Self {
            stack: Vec::new(),
            globals: [0; 256],
            trace,
        }
    }

    fn trace_state(&self, ip: usize, instruction: &Op) {
        if self.trace {
            println!("IP {:04} | {:?} | Stack {:?}", ip, instruction, self.stack);
        }
    }

    fn pop(&mut self, ip: usize) -> Result<i64, VmError> {
        self.stack.pop().ok_or(VmError::StackUnderflow(ip))
    }

    fn push(&mut self, value: i64) {
        self.stack.push(value);
    }

    pub fn execute(&mut self, program: &[Op]) -> Result<(), VmError> {
        let mut ip = 0;

        while ip < program.len() {
            self.trace_state(ip, &program[ip]);

            match program[ip] {
                Op::Push(value) => {
                    self.push(value);
                }

                Op::Pop => {
                    self.pop(ip)?;
                }

                Op::Dup => {
                    let value = *self.stack.last().ok_or(VmError::StackUnderflow(ip))?;

                    self.push(value);
                }

                Op::Swap => {
                    if self.stack.len() < 2 {
                        return Err(VmError::StackUnderflow(ip));
                    }

                    let len = self.stack.len();
                    self.stack.swap(len - 1, len - 2);
                }

                Op::Add => {
                    let b = self.pop(ip)?;
                    let a = self.pop(ip)?;
                    self.push(a + b);
                }

                Op::Sub => {
                    let b = self.pop(ip)?;
                    let a = self.pop(ip)?;
                    self.push(a - b);
                }

                Op::Mul => {
                    let b = self.pop(ip)?;
                    let a = self.pop(ip)?;
                    self.push(a * b);
                }

                Op::Div => {
                    let b = self.pop(ip)?;
                    let a = self.pop(ip)?;

                    if b == 0 {
                        return Err(VmError::DivisionByZero(ip));
                    }

                    self.push(a / b);
                }

                Op::Mod => {
                    let b = self.pop(ip)?;
                    let a = self.pop(ip)?;

                    if b == 0 {
                        return Err(VmError::DivisionByZero(ip));
                    }

                    self.push(a % b);
                }

                Op::Neg => {
                    let value = self.pop(ip)?;
                    self.push(-value);
                }

                Op::Load(slot) => {
                    let value = self.globals[slot as usize];
                    self.push(value);
                }

                Op::Store(slot) => {
                    let value = self.pop(ip)?;
                    self.globals[slot as usize] = value;
                }

                Op::Print => {
                    let value = self.pop(ip)?;
                    println!("{}", value);
                }

                Op::Halt => {
                    break;
                }
            }

            ip += 1;
        }

        Ok(())
    }
}
