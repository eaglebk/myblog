// Step 1: Configuring file descriptors via File::options()

use std::fs::File;
use std::io::Write;
use anyhow::Result;

pub fn append_telemetry_log(file_path: &str, entry: &str) -> Result<()> {
    // Calling File::options() is an application of the Builder pattern for file flags:
    let mut log_file = File::options()
        .create(true) // Create the file if it does not exist yet
        .append(true) // Append bytes strictly to the end without overwriting
        .open(file_path)?;

    writeln!(log_file, "[LOG]: {entry}")?;
    Ok(())
}

fn main() {
    let result = append_telemetry_log("system_events.log", "Auth service started successfully");
    match result {
        Ok(()) => println!("Entry successfully appended to the log file"),
        Err(err) => println!("File access error: {err}"),
    }
}

// ! **1. The Builder pattern in File::options()**
// ! - I covered the Builder pattern in detail in [The Builder Pattern in Rust](../rust-builder/).
// ! - The standard library uses this pattern in `File::options()` to clearly configure OS file-opening modes (`read`, `write`, `append`, `create_new`).

// ---

// Step 2: Flexible path types with impl AsRef<Path> and Path vs PathBuf

use std::fs;
use std::path::{Path, PathBuf};

// Using `impl AsRef<Path>` lets the function accept &str, String, Path, and PathBuf without explicit cloning:
pub fn inspect_file_size(path: impl AsRef<Path>) -> std::io::Result<u64> {
    let path_ref: &Path = path.as_ref(); // Borrow an immutable path slice (unsized Path)
    let metadata = fs::metadata(path_ref)?;
    Ok(metadata.len())
}

fn main() {
    // PathBuf is an owned, mutable path on the heap (analogous to String).
    let mut owned_path = PathBuf::from(".");
    owned_path.push("config.json");
    let _ = fs::write(&owned_path, r#"{"env": "prod"}"#);

    // &str is a standard string slice.
    let str_path = "system_events.log";
    let _ = fs::write(str_path, "service started\n");

    // Both variables of different types work with the same function via impl AsRef<Path>:
    match inspect_file_size(&owned_path) {
        Ok(size) => println!("Size of {:?} (PathBuf): {size} bytes", owned_path),
        Err(err) => println!("Read error {:?}: {err}", owned_path),
    }
    match inspect_file_size(str_path) {
        Ok(size) => println!("Size of {:?} (&str): {size} bytes", str_path),
        Err(err) => println!("Read error {:?}: {err}", str_path),
    }
}

// ! **2. Path, PathBuf, and the `impl AsRef<Path>` trait**
// ! - `Path` is a borrowed dynamically sized path slice (DST, analogous to `&str`).
// ! - `PathBuf` is an owned, mutable path on the heap (analogous to `String`).
// ! - `impl AsRef<Path>` lets your API accept `&str`, `String`, `&Path`, and `PathBuf` without extra conversions.
