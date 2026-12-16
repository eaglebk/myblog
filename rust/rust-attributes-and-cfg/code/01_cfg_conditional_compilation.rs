// Шаг 1: Условная компиляция функций с помощью атрибута #[cfg]

// Компилируется только на Linux
#[cfg(target_os = "linux")]
fn get_os_family() -> &'static str {
    "Linux"
}

// Компилируется только на macOS
#[cfg(target_os = "macos")]
fn get_os_family() -> &'static str {
    "macOS"
}

// Компилируется только на Windows
#[cfg(target_os = "windows")]
fn get_os_family() -> &'static str {
    "Windows"
}

// Вариант для всех остальных платформ
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn get_os_family() -> &'static str {
    "Другая ОС"
}

fn main() {
    println!("Текущая ОС: {}", get_os_family());
}

// ! **1. Условная компиляция #[cfg]**
// ! - Атрибут `#[cfg(...)]` исключает неподходящие блоки кода ещё до проверки типов.
// ! - Поддерживает логические комбинаторы `any(...)`, `all(...)` и `not(...)`.

// ---

// Шаг 2: Ветвление внутри функции через макрос cfg!(...)
fn main() {
    // Макрос cfg! вычисляется на этапе компиляции в true или false
    if cfg!(target_pointer_width = "64") {
        println!("Сборка под 64-битную архитектуру");
    } else {
        println!("Сборка под 32-битную архитектуру");
    }

    if cfg!(debug_assertions) {
        println!("Профиль сборки: Debug");
    } else {
        println!("Профиль сборки: Release");
    }
}

// ! **2. Макрос cfg!(...)**
// ! - Макрос `cfg!(...)` раскрывается в `true` или `false`, при этом обе ветки `if` проходят проверку типов.
// ! - Удобен для коротких проверок внутри одной функции без дублирования сигнатуры.
