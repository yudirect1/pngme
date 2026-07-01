mod args;
mod bits;
mod chunk;
mod chunk_type;

mod png;

pub type Error = Box<dyn std::error::Error>;
pub type Result<T> = std::result::Result<T, Error>;

fn main() -> Result<()> {
    args::cli_init();
    Ok(())
}
