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

## Roadmap

- [x] Repo + workspace setup
- [ ] Variables, mutability, types
- [ ] Ownership & borrowing
- [ ] Structs, enums, pattern matching
- [ ] Error handling (`Result`, `?`)
- [ ] Collections & iterators
- [ ] Traits & generics
- [ ] A CLI tool
- [ ] Rust + Python (PyO3)
- [ ] Rust for AI: tensors / inference
