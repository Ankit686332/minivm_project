use minivm::assembler::assemble;
use minivm::vm::Vm;

#[test]
fn test_complete_pipeline() {
    let program = assemble("programs/arith.tasm").unwrap();

    let mut vm = Vm::new(false);

    assert!(vm.execute(&program).is_ok());
}
