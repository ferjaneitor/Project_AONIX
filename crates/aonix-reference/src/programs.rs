//! The programs of the reference `acc8` for level 13, written as Rust values.
//! A program starts with its length: that is how `acc8` boots.

/// One byte of memory: an instruction or a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    Lda(u8),
    Sta(u8),
    Add(u8),
    Sub(u8),
    Jmp(u8),
    Jz(u8),
    Jc(u8),
    In,
    Out,
    Halt,
    Data(u8),
}

impl Instruction {
    pub fn encode(self) -> u8 {
        let with = |opcode: u8, address: u8| {
            assert!(address < 32, "an address has 5 bits");
            opcode << 5 | address
        };
        match self {
            Self::Lda(address) => with(0, address),
            Self::Sta(address) => with(1, address),
            Self::Add(address) => with(2, address),
            Self::Sub(address) => with(3, address),
            Self::Jmp(address) => with(4, address),
            Self::Jz(address) => with(5, address),
            Self::Jc(address) => with(6, address),
            Self::In => with(7, 0),
            Self::Out => with(7, 1),
            Self::Halt => with(7, 2),
            Self::Data(value) => value,
        }
    }
}

/// The bytes the world sends: the length, then the memory image.
pub fn image(memory: &[Instruction]) -> Vec<u8> {
    assert!(memory.len() <= 32, "the memory has 32 bytes");
    let mut bytes = vec![memory.len() as u8];
    bytes.extend(memory.iter().map(|instruction| instruction.encode()));
    bytes
}

use Instruction::*;

/// n, then n bytes back.
pub fn eco() -> Vec<u8> {
    const LOOP: u8 = 2;
    const END: u8 = 9;
    const ONE: u8 = 10;
    const N: u8 = 11;
    image(&[
        In,
        Sta(N),
        In, // loop
        Out,
        Lda(N),
        Sub(ONE),
        Sta(N),
        Jz(END),
        Jmp(LOOP),
        Halt, // end
        Data(1),
        Data(0),
    ])
}

/// n, then n bytes; their sum modulo 256.
pub fn suma() -> Vec<u8> {
    const LOOP: u8 = 2;
    const END: u8 = 10;
    const ONE: u8 = 13;
    const N: u8 = 14;
    const SUM: u8 = 15;
    image(&[
        In,
        Sta(N),
        In, // loop
        Add(SUM),
        Sta(SUM),
        Lda(N),
        Sub(ONE),
        Sta(N),
        Jz(END),
        Jmp(LOOP),
        Lda(SUM), // end
        Out,
        Halt,
        Data(1),
        Data(0),
        Data(0),
    ])
}

/// n, then n bytes; the largest.
pub fn maximo() -> Vec<u8> {
    const LOOP: u8 = 7;
    const SKIP: u8 = 13;
    const END: u8 = 18;
    const ONE: u8 = 21;
    const N: u8 = 22;
    const MAX: u8 = 23;
    const X: u8 = 24;
    image(&[
        In,
        Sub(ONE),
        Sta(N),
        In,
        Sta(MAX),
        Lda(N),
        Jz(END),
        In, // loop
        Sta(X),
        Sub(MAX), // borrow if x < max
        Jc(SKIP),
        Lda(X),
        Sta(MAX),
        Lda(N), // skip
        Sub(ONE),
        Sta(N),
        Jz(END),
        Jmp(LOOP),
        Lda(MAX), // end
        Out,
        Halt,
        Data(1),
        Data(0),
        Data(0),
        Data(0),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_labels_point_where_they_say() {
        let largest = maximo();
        assert_eq!(largest[1 + 7], In.encode(), "loop");
        assert_eq!(largest[1 + 13], Lda(22).encode(), "skip");
        assert_eq!(largest[1 + 18], Lda(23).encode(), "end");
        assert_eq!(eco()[1 + 9], Halt.encode());
        assert_eq!(suma()[1 + 10], Lda(15).encode());
        for program in [eco(), suma(), maximo()] {
            assert_eq!(usize::from(program[0]), program.len() - 1);
        }
    }
}
