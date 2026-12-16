// Шаг 1: Управление линтером и встраиванием (#[allow], #[inline])

// Отключаем предупреждение о неиспользуемой структуре
#[allow(dead_code)]
struct UnusedConfig {
    debug_level: u32,
}

// Подсказка компилятору встроить тело функции в точку вызова
#[inline(always)]
fn fast_add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let result = fast_add(10, 20);
    println!("Результат сложения: {result}");
}

// ! **1. Атрибуты линтера и инлайнинга**
// ! - `#[allow(...)]` точечно отключает выбранное предупреждение компилятора.
// ! - `#[inline]` и `#[inline(always)]` управляют встраиванием тела функции в точку вызова.

// ---

// Шаг 2: Сравнение обычной раскладки Rust и C-ABI (#[repr(C)])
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

    println!("Обычная структура #[repr(Rust)]: {rust_size} байт (поля переставлены)");
    println!("Структура #[repr(C)] для FFI:    {c_size} байт (порядок полей как в C)");

    let pkt = CPacket { tag: 1, payload: 42, flags: 0 };
    println!("Поля пакета: tag={}, payload={}, flags={}", pkt.tag, pkt.payload, pkt.flags);
}

// ! **2. Раскладка памяти #[repr(C)]**
// ! - В `RustPacket` компилятор переставляет поля (`u32`, затем два `u8`), укладывая структуру в 8 байт.
// ! - В `CPacket` атрибут `#[repr(C)]` сохраняет исходный порядок полей и выравнивание по правилам C ABI (12 байт), что необходимо для FFI.
