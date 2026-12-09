// Step 1: Declaring external C functions via unsafe extern "C"
unsafe extern "C" {
    fn abs(input: i32) -> i32;
}

fn main() {
    // Calling abs() from the system C library (libc)
    let negative_number = -42;
    let absolute_val = unsafe { abs(negative_number) };

    println!("C abs({negative_number}) returned: {absolute_val}");
}

// ! **1. Calling C Functions with unsafe extern "C"**
// ! - An `unsafe extern "C"` block declares external function signatures using the C ABI.
// ! - Calling any FFI function requires `unsafe` because rustc cannot verify the C library's safety contract.

// ---

// ?hidden:start
use std::ffi::CStr;
use std::os::raw::c_char;
// ?hidden:end

// Step 2: Safely reading null-terminated C strings with CStr
fn main() {
    // C strings end with a null byte ('\0')
    let c_string_bytes = b"Hello from C!\0";

    let c_str = unsafe {
        CStr::from_ptr(c_string_bytes.as_ptr() as *const c_char)
    };

    if let Ok(rust_str) = c_str.to_str() {
        println!("Converted to Rust &str: '{rust_str}'");
    }
}

// ! **2. Converting Strings Across the C Boundary**
// ! - C strings are null-terminated (`\0`), whereas Rust strings store an explicit byte length.
// ! - `CStr` and `CString` in `std::ffi` bridge string data safely between Rust and C.
