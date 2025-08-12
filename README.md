# Command-Line Habit Tracker

A Rust-based CLI application for tracking daily habits, streaks, and progress over time. Designed to be lightweight, distraction-free, and portable across major operating systems.

---

## Status

🚧 In active development — currently in Phase 1 (Requirements & Planning).

---

## Features (MVP)

- Add new habits by name
- Mark a habit as completed for today
- List all habits with recent completion history (last 7 days)
- View streak count for each habit
- **Delete a habit by name**
- Data is stored in a human-readable JSON file in your home directory

---

## Getting Started

### Prerequisites

- Rust and Cargo installed ([https://rustup.rs](https://rustup.rs))
- Compatible with Linux, macOS, and Windows

### Installation

Clone the repository and build the project:

```bash
git clone https://github.com/your-username/habit_tracker.git
cd habit_tracker
cargo build --release
```

Run the app with Cargo:

```bash
cargo run -- <COMMAND> [ARGS]
```

---

## Usage

```sh
habit add "Drink Water"
habit done "Drink Water"
habit list
habit streak "Drink Water"
habit delete "Drink Water"
```

### Commands

| Command                 | Description                                   | Example                              |
| ----------------------- | --------------------------------------------- | ------------------------------------ |
| `habit add "<name>"`    | Add a new habit                               | `habit add "Meditate 10 minutes"`    |
| `habit done "<name>"`   | Mark habit completed for today                | `habit done "Meditate 10 minutes"`   |
| `habit list`            | Show all habits with last 7 days’ completions | `habit list`                         |
| `habit streak "<name>"` | Show streak count for one habit               | `habit streak "Meditate 10 minutes"` |

---

## Project Structure

- `src/main.rs` — CLI entry point and command parsing
- `src/habit.rs` — Core habit data structures and logic (planned)
- `src/storage.rs` — Persistence layer for reading/writing JSON data (planned)
- `docs/` — Phase documentation and design notes

---

## Contributing

Contributions and suggestions are welcome! Please open issues or pull requests on GitHub.

---

## License

[MIT License](LICENSE)

---

## Acknowledgments

Inspired by the desire to build practical CLI tools in Rust and to deepen understanding of systems programming and data persistence.

---

## Documentation

For detailed requirements, design decisions, and the engineering process, see the [docs/](docs/) folder:

- [Phase 1 — Requirements & Planning](docs/phase_1_requirements.md)
- [Phase 2 — Design](docs/phase_2_design.md)
- ...and more phases as development progresses.
