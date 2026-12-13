use std::io::{self, Read, Write};

pub const PAYMENTS: &[u8] = b"type,client,tx,amount\ndeposit,7,9,2\nwithdrawal,7,2,1.25\n";

pub struct ReadFailure {
    pub attempts: usize,
}

impl Read for ReadFailure {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        self.attempts += 1;
        Err(io::Error::other("read failed"))
    }
}

pub struct NoOutput;

impl Write for NoOutput {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        panic!("unexpected write before successful EOF")
    }

    fn flush(&mut self) -> io::Result<()> {
        panic!("unexpected flush before successful EOF")
    }
}
