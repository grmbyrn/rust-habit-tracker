# Command-Line Habit Tracker

A Rust-based CLI application for tracking daily habits, streaks, and progress over time. Designed to be lightweight, distraction-free, and portable across major operating systems.

---

## Status

✅ MVP complete — core features, persistence, and automated tests implemented.

---

## Features

- Add new habits by name
- Mark a habit as completed for today
- List all habits with recent completion history (last 7 days)
- View streak count for each habit
- **Delete a habit by name**
- Data is stored in a human-readable JSON file in your home directory (`~/habits.json`)
- Fully tested with automated unit and integration tests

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
cargo run -- add "Drink Water"
cargo run -- done "Drink Water"
cargo run -- list
cargo run -- streak "Drink Water"
cargo run -- delete "Drink Water"
```

### Commands

| Command                   | Description                                   | Example                              |
|---------------------------|-----------------------------------------------|--------------------------------------|
| `habit add "<name>"`      | Add a new habit                               | `habit add "Meditate 10 minutes"`    |
| `habit done "<name>"`     | Mark habit completed for today                | `habit done "Meditate 10 minutes"`   |
| `habit list`              | Show all habits with last 7 days’ completions | `habit list`                         |
| `habit streak "<name>"`   | Show streak count for one habit               | `habit streak "Meditate 10 minutes"` |
| `habit delete "<name>"`   | Delete a habit by name                        | `habit delete "Meditate 10 minutes"` |

---

## Project Structure

- `src/main.rs` — CLI entry point and command parsing
- `src/commands/` — Command handlers for each CLI command
- `src/models/` — Core habit data structures and logic
- `src/utils/storage.rs` — Persistence layer for reading/writing JSON data
- `tests/` — Automated integration tests
- `docs/` — Phase documentation and design notes

---

## Testing

Run all automated tests (unit and integration):

```bash
cargo test
```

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
- [Phase 4 — Persistence Layer](docs/phase_4_persistence_layer.md)
- [Phase 5 — Core Features Implementation](docs/phase_5_core_features.md)
- [Phase 6 — Testing & Validation](docs/phase_6_testing.md)
