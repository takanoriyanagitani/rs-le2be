use std::io;
use std::process::ExitCode;

use rs_le2be::ChunkSize;

fn io_envkey2val(key: &'static str) -> impl FnOnce() -> Result<String, io::Error> {
    move || std::env::var(key).or_else(|_| Ok(String::default()))
}

fn string2csize(s: String) -> Result<ChunkSize, io::Error> {
    str::parse(&s)
}

fn io_bind<F, G, T, U, E>(impure: F, pure: G) -> impl FnOnce() -> Result<U, E>
where
    F: FnOnce() -> Result<T, E>,
    G: Fn(T) -> Result<U, E>,
{
    move || {
        let t: T = impure()?;
        pure(t)
    }
}

fn io_chunk_size() -> impl FnOnce() -> Result<ChunkSize, io::Error> {
    io_bind(io_envkey2val("ENV_CHUNK_SIZE"), string2csize)
}

fn io_main() -> impl FnOnce() -> Result<(), io::Error> {
    || {
        let ch: ChunkSize = io_chunk_size()()?;
        ch.stdin2chunks2be2stdout()
    }
}

fn sub() -> Result<(), io::Error> {
    io_main()()
}

fn main() -> ExitCode {
    sub().map(|_| ExitCode::SUCCESS).unwrap_or_else(|e| {
        eprintln!("{e}");

        let scsz: String = io_envkey2val("ENV_CHUNK_SIZE")().unwrap_or_default();

        eprintln!("ENV_CHUNK_SIZE: {scsz}");

        eprintln!("Chunk size available:");

        eprintln!("2: word, Word, WORD");
        eprintln!("4: dword, Dword, DWORD");
        eprintln!("8: qword, Qword, QWORD");
        eprintln!("16: dqword, Dqword, DQWORD");

        ExitCode::FAILURE
    })
}
