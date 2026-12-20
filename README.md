# 🦀 Rust Learning Journey

My path to learning Rust as an AI engineer: from the basics to building fast, safe tools for AI work.

**Background:** Python (main), Java, C, C++  
**Goal:** use Rust for performance-critical AI tooling (fast data processing, inference servers, Python extensions with PyO3).

## How this repo works

- `00` is the setup; each lesson after that lives in its own numbered folder (`01_...`, `02_...`).
- Everything is one Cargo **workspace**, so you run any lesson from the root:

```bash
cargo run -p hello_rust
```

## Progress

| #  | Lesson | What I learned | Status |
|----|--------|----------------|--------|
| 00 | [hello_rust](00_hello_rust) | Project setup: `cargo new`, Cargo workspace | ✅ |
| 01 | [parcel_label](01_parcel_label) | Why Rust, rustc → exe, terminal, rustup & editions, Cargo loop, reading errors | ✅ |
| 02 | [front_desk](02_front_desk) | Variables & shadowing, number types & overflow, money in cents, `if` / `match` | 🚧 |

## Course I'm following

📺 [Rust Full Course: CXB Parcels project](https://www.youtube.com/watch?v=7eInvwz7m7U)

## Roadmap

- [x] Setup: repo + workspace
- [x] 01 · Getting Started
- [ ] 02 · Rust Basics: variables, numbers, if/match, loops, functions, input
- [ ] 03 · Ownership: stack/heap, moves, borrowing, String vs &str
- [ ] 04 · Structs & Enums
- [ ] 05 · Error Handling: Option, Result, `?`
- [ ] 06 · Collections & Iterators
- [ ] 07 · Modules, Crates & Workspaces
- [ ] 08 · Generics, Traits & Lifetimes
- [ ] 09 · Files, CLIs & Testing
- [ ] 10 · Smart Pointers & Concurrency
- [ ] 11 · Async Rust: Tokio, Axum
- [ ] 12 · Unsafe, FFI & Macros
- [ ] 13 · Performance & Shipping: WebAssembly, calling Rust from Python
