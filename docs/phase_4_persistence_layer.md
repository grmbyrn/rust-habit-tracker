# Phase 4 — Persistence Layer

**Project:** Command-Line Habit Tracker  
**Date:** 2025-08-12  
**Owner:** Graeme Byrne

---

## 1. Objectives

- Implement data persistence by saving and loading habits to/from a JSON file
- Define Rust data structures for habits and completions consistent with design
- Use `serde` and `serde_json` for serialization and deserialization
- Handle errors such as missing files or corrupted data gracefully
- Provide functions to read and write the full habit list from disk

---

## 2. Data Storage Location

- Store data file as `habits.json` in the user’s home directory
- Use the `dirs` crate to reliably get the home directory path
- Ensure the app creates the file if it does not exist on first run

---

## 3. Data Structures

- `Habit` struct:

  - `id: Uuid` — unique habit identifier
  - `name: String` — habit name
  - `completions: Vec<NaiveDate>` — dates the habit was completed

- `HabitList` type alias or wrapper to hold a vector of `Habit` structs

---

## 4. Serialization & Deserialization

- Use `#[derive(Serialize, Deserialize)]` on data structs for automatic JSON support
- Use `serde_json::to_writer` and `serde_json::from_reader` for file operations

---

## 5. Error Handling Strategy

- Return `Result` types from persistence functions
- Gracefully handle missing file by initializing an empty habit list
- Detect and report JSON parsing errors clearly
- Wrap IO errors with helpful messages

---

## 6. Functions to Implement

- `fn load_habits() -> Result<Vec<Habit>, AppError>` — loads from file or returns empty vector if none
- `fn save_habits(habits: &[Habit]) -> Result<(), AppError>` — saves current habits to file
- Additional helpers as needed for path management and file creation

---

## 7. Next Steps

- Integrate persistence functions with CLI command handlers (Phase 5)
- Add tests for persistence layer (Phase 6)
