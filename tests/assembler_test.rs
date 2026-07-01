use minivm::assembler::assemble;

#[test]
fn test_assemble_program() {
    let result = assemble("programs/arith.tasm");

    assert!(result.is_ok());
}
