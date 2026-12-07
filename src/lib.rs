use std::io;

use io::BufRead;

use io::BufWriter;
use io::Write;

pub fn word2be(le: [u8; 2]) -> [u8; 2] {
    u16::from_le_bytes(le).to_be_bytes()
}

pub fn dword2be(le: [u8; 4]) -> [u8; 4] {
    u32::from_le_bytes(le).to_be_bytes()
}

pub fn qword2be(le: [u8; 8]) -> [u8; 8] {
    u64::from_le_bytes(le).to_be_bytes()
}

pub fn dqword2be(le: [u8; 16]) -> [u8; 16] {
    u128::from_le_bytes(le).to_be_bytes()
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct ChunkSize(u8);

impl std::str::FromStr for ChunkSize {
    type Err = io::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "word" | "Word" | "WORD" | "2" => Ok(Self::WORD),
            "dword" | "Dword" | "DWORD" | "4" => Ok(Self::DWORD),
            "qword" | "Qword" | "QWORD" | "8" => Ok(Self::QWORD),
            "dqword" | "Dqword" | "DQWORD" | "16" => Ok(Self::DQWORD),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("invalid chunk size: {s}"),
            )),
        }
    }
}

impl ChunkSize {
    pub const WORD: Self = Self(2);
    pub const DWORD: Self = Self(4);
    pub const QWORD: Self = Self(8);
    pub const DQWORD: Self = Self(16);
}

pub fn rdr2chunks<R, const N: usize>(mut rdr: R) -> impl Iterator<Item = Result<[u8; N], io::Error>>
where
    R: BufRead,
{
    let mut buf: [u8; N] = [0; N];
    std::iter::from_fn(move || {
        let rslt = rdr.read_exact(&mut buf);
        let Err(e) = rslt else {
            return Some(Ok(buf));
        };

        let kind = e.kind();
        match kind {
            io::ErrorKind::UnexpectedEof => None,
            _ => Some(Err(e)),
        }
    })
}

pub fn rdr2words2be<R>(rdr: R) -> impl Iterator<Item = Result<[u8; 2], io::Error>>
where
    R: BufRead,
{
    rdr2chunks(rdr).map(|rslt| rslt.map(word2be))
}

pub fn rdr2dwords2be<R>(rdr: R) -> impl Iterator<Item = Result<[u8; 4], io::Error>>
where
    R: BufRead,
{
    rdr2chunks(rdr).map(|rslt| rslt.map(dword2be))
}

pub fn rdr2qwords2be<R>(rdr: R) -> impl Iterator<Item = Result<[u8; 8], io::Error>>
where
    R: BufRead,
{
    rdr2chunks(rdr).map(|rslt| rslt.map(qword2be))
}

pub fn rdr2dqwords2be<R>(rdr: R) -> impl Iterator<Item = Result<[u8; 16], io::Error>>
where
    R: BufRead,
{
    rdr2chunks(rdr).map(|rslt| rslt.map(dqword2be))
}

pub fn chunks2wtr<I, W, const N: usize>(chunks: I, mut wtr: W) -> Result<(), io::Error>
where
    I: Iterator<Item = Result<[u8; N], io::Error>>,
    W: Write,
{
    for rslt in chunks {
        let c: [u8; N] = rslt?;
        wtr.write_all(&c)?;
    }
    wtr.flush()
}

impl ChunkSize {
    pub fn rdr2chunks2be2wtr<R, W>(self, rdr: R, wtr: W) -> Result<(), io::Error>
    where
        R: BufRead,
        W: Write,
    {
        match self {
            Self::WORD => chunks2wtr(rdr2words2be(rdr), wtr),
            Self::DWORD => chunks2wtr(rdr2dwords2be(rdr), wtr),
            Self::QWORD => chunks2wtr(rdr2qwords2be(rdr), wtr),
            Self::DQWORD => chunks2wtr(rdr2dqwords2be(rdr), wtr),
            _ => Err(io::Error::other("invalid chunk size specified")),
        }
    }
}

impl ChunkSize {
    pub fn stdin2chunks2be2stdout(self) -> Result<(), io::Error> {
        let o = io::stdout();
        let mut ol = o.lock();
        self.rdr2chunks2be2wtr(io::stdin().lock(), BufWriter::new(&mut ol))?;
        ol.flush()
    }
}
