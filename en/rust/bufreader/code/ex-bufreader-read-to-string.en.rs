// ?hidden:start
use std::fs::{File, OpenOptions};
use std::io::{self, BufReader, Read, Write};
use std::path::Path;

fn ensure_file() -> io::Result<()> {
    if !Path::new("hello.txt").exists() {
        let mut f = OpenOptions::new().create(true).write(true).open("hello.txt")?;
        writeln!(f, "Getting started with BufReader!")?;
    }
    Ok(())
}
// ?hidden:end
fn main() -> io::Result<()> {
    // Ensure the file exists (create it if needed)
    ensure_file()?;

    // Open the file
    let file = File::open("hello.txt")?;

    // Wrap it in BufReader
    let mut reader = BufReader::new(file);

    // Read contents into a String
    let mut contents = String::new();
    reader.read_to_string(&mut contents)?;

    println!("File contents: {}", contents);

    Ok(())
}

// ! **Let's break it down:**
// ! 1. `ensure_file` checks if `hello.txt` exists.
// !    If not, it creates the file and writes "Getting started with BufReader!".
// ! 2. In `main`, we open the file and wrap it in `BufReader`.
// !    Buffered reading makes I/O much more efficient.
// ! 3. Using `read_to_string`, we read the entire contents into a `String`.
// ! 4. Finally, we print the result to the console.
// !
// ! This is the simplest example: reading the whole file at once.
// ! Still, the core idea is clear — `BufReader` acts as a wrapper
// ! around a file to make I/O operations faster.

// ---

use std::fs::{File, OpenOptions};
use std::io::{self, BufReader, BufRead, Write};
use std::path::Path;

fn ensure_file() -> io::Result<()> {
    if !Path::new("app.log").exists() {
        let mut f = OpenOptions::new().create(true).write(true).open("app.log")?;
        writeln!(f, "[2025-08-27 10:00:01] INFO  — Application started")?;
        writeln!(f, "[2025-08-27 10:00:03] WARN  — Connection unstable")?;
        writeln!(f, "[2025-08-27 10:00:05] ERROR — Failed to read config")?;
        writeln!(f, "[2025-08-27 10:00:07] INFO  — Service restarted")?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    ensure_file()?;

    let file = File::open("app.log")?;
    let reader = BufReader::new(file);

    let mut line_count = 0;
    let mut error_count = 0;

    for line in reader.lines() {
        let line = line?;
        line_count += 1;
        if line.contains("ERROR") {
            error_count += 1;
        }
        println!(">> {}", line);
    }

    println!("\nThe log has {} lines. {} of them contain errors.", line_count, error_count);

    Ok(())
}

// ! **Let's see what happens here:**
// ! _We read a log file using `BufReader`:_
// ! 1. `ensure_file` simulates creating an application log file. If `app.log` does not exist, it creates one with timestamps, log levels (`INFO`, `WARN`, `ERROR`), and messages.
// ! 2. In `main`, we open the file and wrap it in `BufReader` for efficient reading.
// ! 3. Using `reader.lines()`, we iterate line by line:
// !    - count the total number of lines
// !    - look for `"ERROR"` and increment a separate error counter
// !    - print each line with a `>>` prefix
// ! 4. After the loop, we print summary stats: total lines and error count.
// !
// ! This pattern is super practical: `BufReader` lets you process even huge log files line by line
// ! without loading the entire file into memory.
