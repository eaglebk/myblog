// Шаг 1: Конфигурация дескрипторов файлов через File::options()

use std::fs::File;
use std::io::Write;
use anyhow::Result;

pub fn append_telemetry_log(file_path: &str, entry: &str) -> Result<()> {
    // Вызов File::options() является применением паттерна Builder для файловых флагов:
    let mut log_file = File::options()
        .create(true) // Создать файл, если он еще не существует
        .append(true) // Писать байты строго в конец файла без перезаписи
        .open(file_path)?;

    writeln!(log_file, "[LOG]: {entry}")?;
    Ok(())
}

fn main() {
    let result = append_telemetry_log("system_events.log", "Сервис авторизации успешно запущен");
    match result {
        Ok(()) => println!("Запись успешно дозаписана в файл лога"),
        Err(err) => println!("Ошибка доступа к файлу: {err}"),
    }
}

// ! **1. Паттерн Builder в File::options()**
// ! - Подробно паттерн Builder мы разбирали в статье [Паттерн Builder в Rust](../rust-builder/).
// ! - Стандартная библиотека использует этот паттерн в `File::options()` для наглядной настройки системных режимов открытия файлов (`read`, `write`, `append`, `create_new`).

// ---

// Шаг 2: Гибкие типы путей с impl AsRef<Path> и разница Path vs PathBuf

use std::fs;
use std::path::{Path, PathBuf};

// Использование `impl AsRef<Path>` позволяет функции принимать &str, String, Path, PathBuf без явного клонирования:
pub fn inspect_file_size(path: impl AsRef<Path>) -> std::io::Result<u64> {
    let path_ref: &Path = path.as_ref(); // Получаем иммутабельный срез пути (unsized Path)
    let metadata = fs::metadata(path_ref)?;
    Ok(metadata.len())
}

fn main() {
    // PathBuf - владеющий изменяемый путь в куче (аналог String).
    let mut owned_path = PathBuf::from(".");
    owned_path.push("config.json");
    let _ = fs::write(&owned_path, r#"{"env": "prod"}"#);

    // &str - обычная строковая ссылка.
    let str_path = "system_events.log";
    let _ = fs::write(str_path, "service started\n");

    // Обе переменные разных типов передаются в одну функцию благодаря impl AsRef<Path>:
    match inspect_file_size(&owned_path) {
        Ok(size) => println!("Размер {:?} (PathBuf): {size} байт", owned_path),
        Err(err) => println!("Ошибка чтения {:?}: {err}", owned_path),
    }
    match inspect_file_size(str_path) {
        Ok(size) => println!("Размер {:?} (&str): {size} байт", str_path),
        Err(err) => println!("Ошибка чтения {:?}: {err}", str_path),
    }
}

// ! **2. Path, PathBuf и трейт `impl AsRef<Path>`**
// ! - `Path` - заимствованный срез пути динамического размера (DST, аналог `&str`).
// ! - `PathBuf` - владеющий изменяемый путь в куче (аналог `String`).
// ! - `impl AsRef<Path>` позволяет принимать `&str`, `String`, `&Path` и `PathBuf` без лишних конвертаций.
