# Rust Book — ejercicios

Mi realización de los ejercicios y proyectos de
[The Rust Programming Language (Brown University Edition)](https://rust-book.cs.brown.edu/),
para un mejor entendimiento de Rust.

Cada capítulo vive en su propia carpeta, con las crates tal como las nombra el libro.

## Progreso

| # | Capítulo | Carpeta | Estado |
|---|---|---|---|
| 01 | Getting Started | [ch01_getting_started](ch01_getting_started/) | ✅ |
| 02 | Programming a Guessing Game | [ch02_programming_a_guessing_game](ch02_programming_a_guessing_game/) | ✅ |
| 03 | Common Programming Concepts | [ch03_common_programming_concepts](ch03_common_programming_concepts/) | 🔄 |
| 04 | Understanding Ownership | `ch04_ownership` | ⬜ |
| 05 | Using Structs to Structure Related Data | `ch05_structs` | ⬜ |
| 06 | Enums and Pattern Matching | `ch06_enums` | ⬜ |
| 07 | Packages, Crates, and Modules | `ch07_modules` | ⬜ |
| 08 | Common Collections | `ch08_collections` | ⬜ |
| 09 | Error Handling | `ch09_error_handling` | ⬜ |
| 10 | Generic Types, Traits, and Lifetimes | `ch10_generics_traits_lifetimes` | ⬜ |
| 11 | Writing Automated Tests | `ch11_testing` | ⬜ |
| 12 | An I/O Project: Building a Command Line Program | `ch12_minigrep` | ⬜ |
| 13 | Functional Features: Iterators and Closures | `ch13_iterators_closures` | ⬜ |
| 14 | More about Cargo and Crates.io | `ch14_cargo` | ⬜ |
| 15 | Smart Pointers | `ch15_smart_pointers` | ⬜ |
| 16 | Fearless Concurrency | `ch16_concurrency` | ⬜ |
| 17 | Fundamentals of Asynchronous Programming | `ch17_async_await` | ⬜ |
| 18 | Object Oriented Programming Features | `ch18_oop` | ⬜ |
| 19 | Patterns and Matching | `ch19_patterns` | ⬜ |
| 20 | Advanced Features | `ch20_advanced_features` | ⬜ |
| 21 | Final Project: Building a Multithreaded Web Server | `ch21_web_server` | ⬜ |

## Cómo correrlo

Cada carpeta de capítulo contiene crates independientes de Cargo:

```bash
cd ch02_guessing_game/guessing_game
cargo run
```
