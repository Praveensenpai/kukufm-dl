---
name: rust-clean-code
description: >-
  Enforces strict architecture, readability, and scalability standards for Rust codebases.
  Mandates explicit approval before editing code, zero warning suppressions (no #[allow(...)]/#![allow(...)]/#[expect(...)]/#![expect(...)]),
  no old mod.rs (use foldername.rs), <400 lines/file, <60 lines/fn, max 3 nesting depth,
  role-based architecture (domain/, infra/, api/), DRY, and zero production unwrap()/expect().
---

# `rust-clean-code` Skill: Architecture, Scalability & Quality Rules

Enforces strict production standards for Rust projects. Code must be idiomatic, maintainable, modular, and free of compiler or linter warnings.

---

## 1. Approval & Self-Healing Contract

Follow the Explicit Approval Protocol and Autonomous Self-Healing rules in `RULES.md`: explain **WHY**, **WHAT EFFECT**, and get approval before initial edits; once approved, fix any `cargo check` / `cargo clippy` / test / CI errors autonomously until green.

---

## 2. Zero Tolerance Rules (Non-Negotiable)

1. **No Warning Suppressions**:
   - **Never** use `#[allow(...)]`, `#![allow(...)]`, `#[expect(...)]`, or `#![expect(...)]` anywhere in Rust code (crate-level, module-level, item-level, or tests).
   - That includes `dead_code`, `unused`, `warnings`, `clippy::...`, or any other lint suppression attribute.
   - If code triggers a compiler or Clippy warning, fix the underlying cause immediately.
2. **No Old `mod.rs` (Modern Module Style)**:
   - **Never use `mod.rs`**. Use Rust 2018+ edition file naming: `foldername.rs` placed alongside the `foldername/` directory.
   - Example: `src/domain.rs` alongside `src/domain/user.rs`, NOT `src/domain/mod.rs`.
3. **No Production Panics**:
   - **Never** use `.unwrap()` or `.expect()` in production or library code.
   - Propagate typed errors using `Result<T, E>` and the `?` operator.
   - Reserve `.expect()` strictly for unit test assertions with clear context messages.
4. **Zero Compiler Warnings**:
   - All code must compile cleanly:
     ```bash
     cargo clippy --all-targets -- -D warnings
     cargo fmt --check
     ```
5. **Zero Dead Code**:
   - Unused imports, unused variables, dead functions, and abandoned struct fields must be deleted immediately.

---

## 3. Quantitative Size Limits & Complexity Thresholds

Keep files, functions, and control flow strictly constrained:

| Metric | Soft Limit | Hard Limit | Action if Exceeded |
| :--- | :--- | :--- | :--- |
| **File Length** | 300 lines | **400 lines** | Split into submodules by domain/role |
| **Function Length** | 40 lines | **60 lines** | Extract helper functions or sub-routines |
| **Function Parameters** | 1–3 parameters | **4 parameters** | Group inputs into a dedicated struct / options object |
| **Nesting Depth** | 2 levels | **3 levels** | Guard clauses, early returns, helper decomposition |
| **Files per Folder** | 3–5 files | **7 files** | Subdivide into cohesive domain subfolders |

---

## 4. Role-Based Folder Architecture

Organize `src/` by architectural role rather than flat file dumps:

```
src/
├── main.rs / lib.rs         # Root declarations & entrypoint only
├── error.rs                 # Centralized error enum & conversions
├── domain.rs                # Declares domain submodule
├── domain/                  # Core business entities, models, traits, pure types
│   ├── models.rs
│   └── types.rs
├── infra.rs                 # Declares infra submodule
├── infra/                   # Storage, disk persistence, caching, OS interaction
│   ├── storage.rs
│   └── cache.rs
├── api.rs                   # Declares api submodule
├── api/                     # External HTTP/network clients, REST endpoints
│   ├── client.rs
│   └── payload.rs
├── cli.rs                   # Declares cli submodule
└── cli/                     # CLI arguments, Clap definitions & input validation
    └── args.rs
```

### Module Boundary Invariants:
- **`domain/`**: Must remain pure; zero network or filesystem dependencies.
- **`infra/`**: Encapsulates disk I/O, cache persistence, and hardware interaction.
- **`api/`**: Handles remote communication, returning domain models or typed errors.
- **`cli/`**: Parses input flags and delegates immediately to domain/services.

---

## 5. Readability & DRY (Don't Repeat Yourself)

1. **Centralize Shared Logic**:
   - Reusable string formatting, time parsing, and byte conversions must reside in a dedicated helper module.
   - Constants (URLs, timeouts, default limits) must be declared as module-level `const`s, never hardcoded inline.
2. **Trait-Driven Abstractions**:
   - Abstract I/O and external services behind traits for testability and flexibility.
   - Avoid duplicate `match` arms across multiple files; encapsulate dispatch logic on the enum itself.
3. **Guard Clauses & Early Returns**:
   - Flatten nested `if / else` blocks using early `return Err(...)` or `continue` to stay within the max 3 nesting depth limit.

---

## 6. Pre-Commit Quality Gates & Low-Local-CPU Policy

- **Ensure GitHub Actions CI Checks Exist**: On every Rust repository, inspect `.github/workflows/`. If `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, or `cargo test --all-targets` are missing from the workflow, add them (with `components: clippy, rustfmt` on `dtolnay/rust-toolchain@stable`) so static checks and tests run in the cloud.
- **Minimize Local CPU Usage**: Prefer `rbuild` (`rbuild --check`, `rbuild --clippy`, `rbuild --test`, `rbuild -i`) or GitHub Actions CI/Release workflows over running full local `cargo build --release` / `cargo test` builds. When updating an installed binary on the local machine, pull the compiled artifact from GitHub Releases rather than building `--release` locally.
- **Not Runtime Verification**: These commands are quality gates only. Verify changed behavior by actually running the built app/binary/UI per `systematic-code-verification`.

```bash
# Preferred remote quality gates (zero local CPU overhead):
rbuild --clippy
rbuild --test

# Local fallback (only when remote/CI is unavailable):
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```
