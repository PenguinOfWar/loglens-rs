use std::env;
use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::io::prelude::*;
use std::path::Path;

#[derive(Debug)]
pub enum Errors {
    InvalidFilePath,
}

impl fmt::Display for Errors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Errors::InvalidFilePath => write!(f, "invalid file path"),
        }
    }
}

impl std::error::Error for Errors {}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    let path_arg = args.get(1);

    let file_path: String = if let Some(path) = path_arg {
        path.parse::<String>()?
    } else {
        return Err(Box::new(Errors::InvalidFilePath));
    };

    let path = Path::new(&file_path);
    let display = path.display();

    // Open the path in read-only mode, returns `io::Result<File>`
    let file = match File::open(&path) {
        Err(why) => panic!("couldn't open {}: {}", display, why),
        Ok(file) => file,
    };

    let file_size_bytes: u64 = file.metadata()?.len();

    // return an error if we can't read the file size
    // or the size is 0 (empty file)
    if file_size_bytes == 0 {
        return Err(Box::new(Errors::InvalidFilePath));
    }

    let file_size_mib = file_size_bytes as f64 / 1024.0 / 1024.0;

    let reader = BufReader::new(file);

    let mut line_count = 0;

    for _ in reader.lines() {
        line_count += 1;
    }

    println!("Line count: {line_count}");
    println!("File size: {file_size_bytes} bytes");
    println!("File size: {file_size_mib:.2} MiB");

    Ok(())
}
