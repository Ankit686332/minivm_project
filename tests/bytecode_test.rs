use minivm::isa::Op;

#[test]
fn test_push_encode_decode() {
    let instruction = Op::Push(100);

    let bytes = instruction.encode();

    let (decoded, _) = Op::decode(&bytes).unwrap();

    assert_eq!(instruction, decoded);
}

#[test]
fn test_add_encode_decode() {
    let instruction = Op::Add;

    let bytes = instruction.encode();

    let (decoded, _) = Op::decode(&bytes).unwrap();

    assert_eq!(instruction, decoded);
}

#[test]
fn test_halt_encode_decode() {
    let instruction = Op::Halt;

    let bytes = instruction.encode();

    let (decoded, _) = Op::decode(&bytes).unwrap();

    assert_eq!(instruction, decoded);
}
