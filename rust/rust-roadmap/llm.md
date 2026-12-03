# Карта статей по Rust: от переменных и Ownership до Tokio и файлов

> Пошаговый маршрут по всем статьям о Rust в EagleBlog: синтаксис, владение и лайфтаймы, трейты, работа с файлами, BufReader, асинхронность и крейты.

- **URL:** https://eagle2000.space/rust/rust-roadmap/
- **Date:** 2026-12-03
- **Categories:** rust
- **Tags:** rust, roadmap, ownership, traits, async, files

---
Когда заметок по Rust в блоге перевалило за четыре десятка, искать нужный разбор по хронологической ленте стало неудобно. Я собрал здесь все опубликованные статьи в том порядке, в котором логично проходить язык — от базовых переменных до работы с диском, потоками и асинхронностью.

Почти в каждом материале есть запускаемые слайды в Rust Playground и небольшой квиз, чтобы сразу проверить, что запомнилось.

## 1. Базовый синтаксис и система типов

Если вы только открываете Rust после Python, Go или Kotlin, здесь лежат основы, без которых компилятор будет постоянно спорить:

- [Введение в Rust: базовый синтаксис](../1711654095257-rust-basic/)
- [Переменные, объявление и `mut`](../rust-var/) и [иммутабельность по умолчанию](../rust-var-mut/)
- [Затенение переменных (Shadowing)](../rust-shadowing/) и [области видимости](../rust-scope/)
- [Константы `const` и `static`](../rust-const/)
- [Кортежи (Tuples)](../rust-tuples/), [перечисления (Enums)](../rust-enums/) и [структуры](../rust-struct/)
- [Условные конструкции](../rust-conditionals/), [циклы `loop`, `while`, `for`](../rust-loops/), [основы `match`](../1710576801381-rust-basic-match/) и [`let-else`](../rust-flow-control/)
- [Система типов](../rust-type-system/), [псевдонимы типов (`type alias`)](../rust-type-alias/) и [представление типов в памяти (Type Layout)](../rust-type-layout/)

## 2. Владение, память и времена жизни

Тот самый барьер, на котором обычно буксуют новички. Эти статьи лучше читать подряд:

- [Владение (Ownership)](../rust-ownership/) и [заимствование (Borrowing)](../rust-borrowing/)
- [Времена жизни (Lifetimes): Elision, HRTB и вариантность](../rust-lifetimes-deep-dive/)
- [RAII, `Box<T>` и `Deref` Coercion](../rust-raii-box-deref/)
- [`Rc<T>` и циклические ссылки (`Weak<T>`)](../rust-rc/) и [потокобезопасный `Arc<T>`](../rust-arc/)
- [Внутренняя мутабельность: `Cell` и `RefCell`](../rust-interior-mutability/)

## 3. Трейты, замыкания и коллекции

Как писать гибкий код без наследования и лишних аллокаций:

- [Трейты и статический полиморфизм](../rust-traits/)
- [Трейт-объекты (`dyn Trait`) и динамический полиморфизм](../rust-dyn-traits/)
- [Продвинутые трейты: ассоциированные типы и супертрейты](../rust-advanced-traits/)
- [Замыкания (Closures)](../rust-closures/) и [паттерн Строитель (Builder)](../rust-builder/)
- [Тонкости Pattern Matching: деструктуризация и guards](../rust-pattern-matching-deep-dive/)
- [Итераторы без лишних аллокаций](../rust-iterators-deep-dive/) и [метод `collect`](../rust-collect/)
- [Как устроен `Vec`](../rust-vec/), [`HashMap`](../rust-hashmap/) и [обзор `std::collections`: `BTreeMap`, `VecDeque`, `BinaryHeap`](../rust-collections-overview/)

## 4. Файлы, ввод-вывод и обработка ошибок

Практика работы с диском, терминалом и диагностикой:

- [Обработка ошибок: паника, `Option`, `Result`](../rust-errors-handling/) и [диагностика `rustc --explain`](../rust-err/)
- [Режимы открытия файлов (`File::options()`), дескрипторы и `Path` / `PathBuf`](../rust-files-tempfile-and-docs/)
- [Буферизованный ввод-вывод: `BufReader`](../rust-bufreader/) и [быстрый ввод-вывод, `BufRead` и ошибки](../rust-io-bufread-and-errors/)
- [Чтение ввода с `stdin`](../rust-stdio/) и [форматирование в `println!`](../rust-str-interpolation/)
- [Директивы и атрибуты компилятора](../rust-directives/)

## 5. Асинхронность, производительность и практика

- [Rust async и Tokio: как устроены `Future`](../rust-future/)
- [Грабли дня: `202 Accepted` и таймаут клиента на 9 секунде](../http-202-async-email-timeout/)
- [SIMD на практике и при чём тут GTA](../rust-simd-and-gta/)
- Крейты дня: [Rayon (параллелизм в одну строку)](../crate-of-the-day-rayon/) и [Strum (перебор и конвертация `enum`)](../crate-of-the-day-strum/)
- Железо и утилиты: [мигаем светодиодом на ESP32](../esp32-rust-blink/) и [CLI-поиск по файлам на Rust](../rust-cli-sh/)
- [Подборка внешних книг и ресурсов по Rust](../1711655832398-links/)

