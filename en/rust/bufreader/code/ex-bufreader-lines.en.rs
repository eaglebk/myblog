use std::fs::{File, OpenOptions};
use std::io::{self, BufReader, BufRead, Write};

// Create a sample file
fn ensure_file() -> io::Result<()> {
    if !std::path::Path::new("data.txt").exists() {
        let mut f = OpenOptions::new().create(true).write(true).open("data.txt")?;
        writeln!(f, "First line")?;
        writeln!(f, "Second line")?;
        writeln!(f, "Third line")?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    ensure_file()?;

    let file = File::open("data.txt")?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        println!("{}", line?);
    }

    Ok(())
}

// ! **Let's break it down:**
// ! 1. `BufReader` reads the file in large chunks and stores them in its internal buffer.
// ! 2. The `BufRead` trait provides methods that work on that in-memory buffer instead of hitting the file descriptor directly.
// ! 3. `.lines()` scans the buffer for `\n` newlines and yields complete lines.
// !
// ! With only `Read`, finding line endings would require calling `.read()` repeatedly → meaning many more syscalls and extra copies.
