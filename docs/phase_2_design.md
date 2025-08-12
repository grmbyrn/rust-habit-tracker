# Phase 2 — High-Level Design

**Project:** Command-Line Habit Tracker  
**Date:** 2025-08-12  
**Owner:** Graeme Byrne

---

## 1. Overview

This phase defines the architecture and design decisions for implementing the habit tracker CLI app. It sets the foundation for how the app’s components interact and how data flows through the system.

---

## 2. Architecture

The app will follow a simple layered architecture:

```

User CLI commands
↓
Command Parser (clap)
↓
Command Handlers (business logic)
↓
Persistence Layer (JSON file I/O)

```

- CLI input parsed by `clap` crate
- Business logic encapsulated in command handler modules
- Data read/write handled by a dedicated persistence module

---

## 3. Core Modules and Responsibilities

| Module        | Responsibility                                         | File example         |
| ------------- | ------------------------------------------------------ | -------------------- |
| `cli`         | Parse command line arguments and dispatch commands     | `src/cli.rs`         |
| `commands`    | Implement command handlers for add, done, list, streak | `src/commands/*.rs`  |
| `models`      | Data structures for Habit, Completion, etc.            | `src/models.rs`      |
| `persistence` | Load and save habit data to JSON file                  | `src/persistence.rs` |
| `utils`       | Helper functions (date handling, validation, etc.)     | `src/utils.rs`       |
| `main`        | Entry point, initialize CLI and call command handlers  | `src/main.rs`        |

---

## 4. Data Structures

### Habit

- `id: UUID` (unique identifier)
- `name: String` (habit name)
- `completions: Vec<Date>` (dates when the habit was marked done)

### Example (Rust struct):

```rust
struct Habit {
    id: Uuid,
    name: String,
    completions: Vec<NaiveDate>,
}
```

---

## 5. CLI Command Mapping

| CLI Command           | Function Called               | Module               |
| --------------------- | ----------------------------- | -------------------- |
| `habit add <name>`    | `commands::add_habit(name)`   | `commands/add.rs`    |
| `habit done <name>`   | `commands::mark_done(name)`   | `commands/done.rs`   |
| `habit list`          | `commands::list_habits()`     | `commands/list.rs`   |
| `habit streak <name>` | `commands::show_streak(name)` | `commands/streak.rs` |

---

## 6. Data Persistence

- Data stored in JSON file `habits.json` in user home directory
- Use `serde` and `serde_json` crates for serialization/deserialization
- File I/O handled with error checking (file not found, parse errors)
- Data loaded at program start and saved after each command that mutates state

---

## 7. Dependencies & Libraries

| Crate        | Purpose                         |
| ------------ | ------------------------------- |
| `clap`       | CLI argument parsing            |
| `serde`      | Serialization / Deserialization |
| `serde_json` | JSON file reading/writing       |
| `chrono`     | Date/time handling              |
| `uuid`       | Unique ID generation for habits |
| `dirs`       | Locate user home directory      |

---

## 8. Error Handling Strategy

- Use `Result` types throughout
- Provide clear error messages on CLI for:

  - Invalid commands or missing arguments
  - Duplicate habit names on add
  - Habit not found on done/streak commands
  - File read/write errors with suggestions to fix

---

## 9. User Interaction Flow (Simplified)

1. User types command
2. `clap` parses command and args
3. Corresponding handler function validates input
4. Load habits data from file (if needed)
5. Execute command logic (add habit, mark done, etc.)
6. Save updated data back to file (if mutated)
7. Print success/error message to user

---

## 10. Next Steps

- Draft Phase 3: CLI Prototype to implement basic command parsing and skeleton handlers
- Start minimal coding after design doc approval
