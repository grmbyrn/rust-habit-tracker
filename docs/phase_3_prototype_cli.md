# Phase 3 — Prototype CLI Interface

**Project:** Command-Line Habit Tracker  
**Date:** 2025-08-12  
**Owner:** [Your Name]

---

## 1. Objectives

- Implement basic CLI command parsing using the `clap` crate
- Support commands: `habit add`, `habit done`, `habit list`, and `habit streak`
- Dispatch commands to placeholder handlers that print received arguments
- Establish initial project module and file structure
- Verify commands are correctly recognized and parsed

---

## 2. Implementation Details

- Added dependency on `clap` in `Cargo.toml`
- Created `src/cli.rs` for CLI argument definitions and parsing
- Updated `src/main.rs` to call CLI parser and route commands
- Each command prints a simple message confirming input received

---

## 3. Example Usage

```bash
$ cargo run -- habit add "Drink Water"
Received 'add' command with habit name: Drink Water

$ cargo run -- habit done "Drink Water"
Received 'done' command with habit name: Drink Water

$ cargo run -- habit list
Received 'list' command

$ cargo run -- habit streak "Drink Water"
Received 'streak' command for habit name: Drink Water
```

---

## 4. Next Steps

- Implement persistence layer to save and load habits (Phase 4)
- Replace placeholder handlers with actual logic
