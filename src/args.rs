#![allow(unused_variables)]
use clap::{Parser, Subcommand};
use std::{
    fs::{self, File},
    path::Path,
};

use crate::{chunk::Chunk, chunk_type::ChunkType, png::Png};

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Subcommands,
}

#[derive(Subcommand)]
pub enum Subcommands {
    Encode {
        filepath: String,
        chunktype: String,
        message: String,
        outputfile: String,
    },
    Decode {
        filepath: String,
        chunktype: String,
    },
    Remove {
        filepath: String,
        chunktype: String,
    },
    Print {
        filepath: String,
    },
}

fn decode(filepath: String, chunktype: String) -> Result<String, &'static str> {
    let file_path = Path::new(&filepath);
    if !file_path.exists() {
        return Err("file path doesn't exist");
    }

    let content: Vec<u8> = fs::read(file_path).expect("failed to read file content");
    let content = content.as_slice();
    let png = Png::try_from(content).expect("failed to create a png struct from file content");

    let chunk_exists = Png::chunk_by_type(&png, &chunktype);

    match chunk_exists {
        Some(c) => Ok(Chunk::data_as_string(c).expect("couldn't transform struct chunk to string")),
        None => Err("No chunk found"),
    }
}

fn encode(
    filepath: String,
    chunktype: String,
    message: String,
    outputfile: String,
) -> Result<(), &'static str> {
    let path = Path::new(&filepath);
    if !path.exists() {
        File::create(path).expect("failed to create file");
    }

    if path.metadata().unwrap().len() == 0 {
        let chunk_type: [u8; 4] = chunktype
            .into_bytes()
            .try_into()
            .expect("failed conversion");
        let chunks = vec![Chunk::new(
            ChunkType::try_from(chunk_type).expect("failed to create chunk type"),
            message.into_bytes(),
        )];
        let png = Png::from_chunks(chunks);
        let bytes = png.as_bytes();
        Ok(fs::write(path, bytes).expect("failed to write into file"))
    } else {
        let content: Vec<u8> = fs::read(path).expect("failed to read file content");
        let content = content.as_slice();
        let mut png = Png::try_from(content).expect("failed to create struct png");

        let chunk_type: [u8; 4] = chunktype
            .into_bytes()
            .try_into()
            .expect("failed conversion");

        let chunk = Chunk::new(
            ChunkType::try_from(chunk_type).expect("failed to create chunk type"),
            message.into_bytes(),
        );

        png.append_chunk(chunk);

        File::create(path).expect("failed to reset file");
        Ok(fs::write(path, png.as_bytes()).expect("failed to write into file"))
    }
}

fn remove(filepath: String, chunktype: String) -> Result<Chunk, &'static str> {
    let path = Path::new(&filepath);

    if !path.exists() {
        return Err("file not found");
    }

    let content: Vec<u8> = fs::read(path).expect("failed to read file content");
    let content = content.as_slice();
    let mut png = Png::try_from(content).expect("failed to create a png struct from file content");

    let chunk_exists = Png::chunk_by_type(&png, &chunktype);

    match chunk_exists {
        Some(c) => {
            let removed = png
                .remove_first_chunk(&chunktype)
                .expect("failed to remove chunk");
            fs::write(path, png.as_bytes()).expect("failed to write updated PNG");
            Ok(removed)
        }
        None => Err("No chunk found"),
    }
}

pub fn cli_init() {
    let cli = Cli::parse();
    match cli.command {
        Subcommands::Decode {
            filepath,
            chunktype,
        } => {
            let decoding = decode(filepath, chunktype).unwrap();
            println!("Decoded chunk data: {decoding}")
        }
        Subcommands::Encode {
            filepath,
            chunktype,
            message,
            outputfile,
        } => {
            encode(filepath, chunktype, message, outputfile).expect("failed to encode");
            println!("Chunk successfully encoded")
        }
        Subcommands::Print { filepath } => {
            let path = Path::new(&filepath);
            let bytes = fs::read(path).expect("failed to read file");
            let png = Png::try_from(bytes.as_slice()).expect("failed to convert bytes into Png");

            println!("{}", png);
        }
        Subcommands::Remove {
            filepath,
            chunktype,
        } => {
            let removed = remove(filepath, chunktype).expect("failed to remove chunk");
            println!("successfully removed the chunk: {}", removed);
        }
    }
}

// expected behaviors of the subcommands:
// - `Decode` retrieves a `Chunk` and prints it as a String
// - `Encode` checks if a file exists. If not, it creates an empty file. Then it constructs a new `Png` if file is empty, adds a `Chunk` into the file if file isn't empty.
// - `Print` prints the entire file as String
// - `Remove` checks if input `chunktype` has a `Chunk` in the file. If yes, it removes the `Chunk` and prints it.

#[cfg(test)]
mod args {
    use crate::args::{decode, encode, remove};
    use crate::{chunk::Chunk, chunk_type::ChunkType, png::Png};
    use std::str::FromStr;
    use std::{fs, fs::File, path::Path};

    fn create_test_png() -> Vec<u8> {
        let chunk = Chunk::new(
            ChunkType::from_str("RuSt").unwrap(),
            b"test message".to_vec(),
        );
        let png = Png::from_chunks(vec![chunk]);
        png.as_bytes()
    }

    fn create_test_png_with_chunks(chunks: Vec<Chunk>) -> Vec<u8> {
        let png = Png::from_chunks(chunks);
        png.as_bytes()
    }

    #[test]
    fn test_decode_retrieves_chunk_as_string() {
        let temp_dir = std::env::temp_dir();
        let filepath = temp_dir.join("test_decode.png");
        let bytes = create_test_png(); // Helper that creates a valid PNG with a "RuSt" chunk
        fs::write(&filepath, &bytes).expect("failed to write test file");

        let result = decode(filepath.to_string_lossy().to_string(), "RuSt".to_string());
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "test message");

        fs::remove_file(&filepath).ok();
    }

    #[test]
    fn test_encode_creates_new_png_in_empty_file() {
        let temp_dir = std::env::temp_dir();
        let filepath = temp_dir.join("test_encode_empty.png");

        File::create(&filepath).expect("failed to create empty file");

        encode(
            filepath.to_string_lossy().to_string(),
            "TeSt".to_string(),
            "hello world".to_string(),
            "output.png".to_string(),
        )
        .expect("encode failed");

        let content = fs::read(&filepath).expect("failed to read file");
        assert!(content.len() > 8); // At least header
        let png = Png::try_from(content.as_slice());
        assert!(png.is_ok());

        fs::remove_file(&filepath).ok();
    }

    #[test]
    fn test_encode_appends_chunk_to_existing_png() {
        let temp_dir = std::env::temp_dir();
        let filepath = temp_dir.join("test_encode_append.png");

        let bytes = create_test_png();
        fs::write(&filepath, &bytes).expect("failed to write test file");

        encode(
            filepath.to_string_lossy().to_string(),
            "TeSt".to_string(),
            "new chunk data".to_string(),
            "output.png".to_string(),
        )
        .expect("encode failed");

        let content = fs::read(&filepath).expect("failed to read file");
        let png = Png::try_from(content.as_slice()).expect("failed to parse PNG");
        assert_eq!(png.chunks().len(), 2);

        fs::remove_file(&filepath).ok();
    }

    #[test]
    fn test_print_outputs_png_as_string() {
        let temp_dir = std::env::temp_dir();
        let filepath = temp_dir.join("test_print.png");
        let bytes = create_test_png();
        fs::write(&filepath, &bytes).expect("failed to write test file");

        let path = Path::new(&filepath);
        let bytes = fs::read(path).expect("failed to read file");
        let png = Png::try_from(bytes.as_slice()).expect("failed to convert bytes into Png");

        let output = format!("{}", png);
        assert!(output.contains("Header:"));
        assert!(output.contains("Type: RuSt"));

        fs::remove_file(&filepath).ok();
    }

    #[test]
    fn test_remove_deletes_existing_chunk() {
        let temp_dir = std::env::temp_dir();
        let filepath = temp_dir.join("test_remove.png");

        let chunk1 = Chunk::new(ChunkType::from_str("RuSt").unwrap(), b"first".to_vec());
        let chunk2 = Chunk::new(ChunkType::from_str("MiDl").unwrap(), b"second".to_vec());
        let bytes = create_test_png_with_chunks(vec![chunk1, chunk2]);
        fs::write(&filepath, &bytes).expect("failed to write test file");

        let result = remove(filepath.to_string_lossy().to_string(), "RuSt".to_string());
        assert!(result.is_ok());
        assert_eq!(Chunk::data_as_string(&result.unwrap()).unwrap(), "first");

        let content = fs::read(&filepath).expect("failed to read file");
        let png = Png::try_from(content.as_slice()).expect("failed to parse PNG");
        assert_eq!(png.chunks().len(), 1);

        fs::remove_file(&filepath).ok();
    }
}
