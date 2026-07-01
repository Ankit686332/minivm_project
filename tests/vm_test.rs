use minivm::isa::Op;
use minivm::vm::Vm;

#[test]
fn test_add() {
    let program = vec![Op::Push(5), Op::Push(10), Op::Add, Op::Halt];

    let mut vm = Vm::new(false);

    assert!(vm.execute(&program).is_ok());
}

#[test]
fn test_division_by_zero() {
    let program = vec![Op::Push(10), Op::Push(0), Op::Div, Op::Halt];

    let mut vm = Vm::new(false);

    assert!(vm.execute(&program).is_err());
}
