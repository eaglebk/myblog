// Step 1: Linter control and inlining (#[allow], #[inline])

// Disable the unused-struct warning on this specific item
#[allow(dead_code)]
struct UnusedConfig {
    debug_level: u32,
}

// Hint the compiler to inline this function body at call sites
#[inline(always)]
fn fast_add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let result = fast_add(10, 20);
    println!("Addition result: {result}");
}

// ! **1. Lint and inline attributes**
// ! - `#[allow(...)]` disables a specific compiler warning on the annotated item.
// ! - `#[inline]` and `#[inline(always)]` control function body inlining at call sites.

// ---

// Step 2: Comparing default Rust layout vs C-ABI (#[repr(C)])
#[allow(dead_code)]
struct RustPacket {
    tag: u8,
    payload: u32,
    flags: u8,
}

#[repr(C)]
struct CPacket {
    tag: u8,
    payload: u32,
    flags: u8,
}

fn main() {
    let rust_size = std::mem::size_of::<RustPacket>();
    let c_size = std::mem::size_of::<CPacket>();

    println!("Default #[repr(Rust)] layout: {rust_size} bytes (fields reordered)");
    println!("FFI-safe #[repr(C)] layout:   {c_size} bytes (C field order preserved)");

    let pkt = CPacket { tag: 1, payload: 42, flags: 0 };
    println!("Packet fields: tag={}, payload={}, flags={}", pkt.tag, pkt.payload, pkt.flags);
}

// ! **2. C-ABI memory layout with #[repr(C)]**
// ! - In `RustPacket`, `rustc` reorders fields (`u32`, then two `u8`s) to fit into 8 bytes.
// ! - In `CPacket`, `#[repr(C)]` preserves the declared field order and C alignment padding (12 bytes) for FFI compatibility.
