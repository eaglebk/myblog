// ?hidden:start
use std::fs::{self, OpenOptions};
use std::io::{self, Write, Read};
use std::path::Path;
use std::fs::File;

/// Create big.txt if it does not exist yet.
/// 100_0 lines with text and line numbers.
fn ensure_file() -> io::Result<()> {
    if Path::new("big.txt").exists() {
        return Ok(());
    }
    println!("Creating big.txt...");
    let mut f = OpenOptions::new().create(true).write(true).open("big.txt")?;
    for i in 0..100_0 {
        writeln!(f, "Line number {i:06} — sample file content for BufReader")?;
    }
    println!("File created!");
    Ok(())
}
// ?hidden:end
fn main() -> io::Result<()> {
    ensure_file()?; // create file

    let start = std::time::Instant::now();
    let mut file = File::open("big.txt")?;
    let mut buffer = [0; 1];
    let mut line = String::new();

    while file.read(&mut buffer)? > 0 {
        let ch = buffer[0] as char;
        if ch == '\n' {
            line.clear();
        } else {
            line.push(ch);
        }
    }
    let end = std::time::Instant::now();
    println!("Elapsed time: {:?}", end - start);

    Ok(())
}

// ! 1. **Unbuffered byte-by-byte reading**
// !
// ! ❌ Very slow {{< badge >}} ~123 ms {{< /badge >}}
// !
// ! Every read operation hits the OS directly.
// ! Good for understanding how it works, not for production code.

// ---
// ?hidden:start
use std::fs::{self, OpenOptions};
use std::io::{self, Write, BufRead, BufReader};
use std::path::Path;
use std::fs::File;

/// Create big.txt if it does not exist yet.
/// 100_0 lines with text and line numbers.
fn ensure_file() -> io::Result<()> {
    if Path::new("big.txt").exists() {
        return Ok(());
    }
    println!("Creating big.txt...");
    let mut f = OpenOptions::new().create(true).write(true).open("big.txt")?;
    for i in 0..100_0 {
        writeln!(f, "Line number {i:06}")?;
    }
    println!("File created!");
    Ok(())
}
// ?hidden:end
fn main() -> io::Result<()> {
    ensure_file()?; // create file
    let start = std::time::Instant::now();
    let mut lines_count = 0;

    let file = File::open("big.txt")?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        lines_count += 1;
    }

    let end = std::time::Instant::now();
    println!("Elapsed time: {:?}", end - start);

    Ok(())
}

// ! 2. **BufReader + .lines()**
// !
// ! ⚡ Much faster {{< badge >}} ~500µs {{< /badge >}}
// !
// ! This is the standard approach — clean and fast.

// ---
// ?hidden:start
use std::fs::{self, OpenOptions};
use std::io::{self, Write, BufRead, BufReader};
use std::path::Path;
use std::fs::File;

/// Create big.txt if it does not exist yet.
/// 100_0 lines with text and line numbers.
fn ensure_file() -> io::Result<()> {
    if Path::new("big.txt").exists() {
        return Ok(());
    }
    println!("Creating big.txt...");
    let mut f = OpenOptions::new().create(true).write(true).open("big.txt")?;
    for i in 0..100_0 {
        writeln!(f, "Line number {i:06}")?;
    }
    println!("File created!");
    Ok(())
}
// ?hidden:end
fn main() -> io::Result<()> {
    ensure_file()?; // create file

    let start = std::time::Instant::now();
    let mut lines_count = 0;
    let file = File::open("big.txt")?;
    let mut reader = BufReader::new(file);
    let mut line = String::new();

    while reader.read_line(&mut line)? > 0 {
        lines_count += 1;
        line.clear(); // clears the string without reallocating
    }

    let end = std::time::Instant::now();
    println!("Elapsed time: {:?}", end - start);

    Ok(())
}

// ! 3. *BufReader + reusing the String buffer*
// !
// ! ⚡ Even faster {{< badge >}} ~360µs {{< /badge >}}
// ! `read_line` writes directly into the existing string.
// ! Avoids extra heap allocations for better efficiency.

// ---
// ?hidden:start
use std::fs::{self, OpenOptions};
use std::io::{self, Write, Read};
use std::path::Path;
use std::fs::File;

/// Create big.txt if it does not exist yet.
/// 100_0 lines with text and line numbers.
fn ensure_file() -> io::Result<()> {
    if Path::new("big.txt").exists() {
        return Ok(());
    }
    println!("Creating big.txt...");
    let mut f = OpenOptions::new().create(true).write(true).open("big.txt")?;
    for i in 0..100_0 {
        writeln!(f, "Line number {i:06}")?;
    }
    println!("File created!");
    Ok(())
}
// ?hidden:end
fn main() -> io::Result<()> {
    ensure_file()?; // create file
    let start = std::time::Instant::now();

    let mut lines_count = 0;
    let mut file = File::open("big.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    for line in contents.lines() {
        lines_count += 1;
    }

    let end = std::time::Instant::now();
    println!("Elapsed time: {:?}", end - start);

    Ok(())
}

// ! *4. Another option*
// !
// ! ⚡ {{< badge >}} ~270µs {{< /badge >}}
// ! Reads the entire file at once and splits it into lines.
// !
// ! Your timings may vary depending on hardware.
// !
// ! Trade-off: allocates memory equal to the full file size.
