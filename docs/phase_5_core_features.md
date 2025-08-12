# Phase 5 — Core Features Implementation

**Project:** Command-Line Habit Tracker  
**Date:** 2025-08-12  
**Owner:** Graeme Byrne

---

## 1. Objectives

- Implement full business logic for core commands: `add`, `done`, `list`, `streak`
- Integrate with persistence layer for data loading and saving
- Validate inputs and handle error cases gracefully
- Replace placeholder handlers with real command implementations

---

## 2. Command Implementations

### 2.1 `habit add <name>`

- Check if habit with the same name already exists; return error if duplicate
- Create new `Habit` struct with unique UUID and empty completions
- Save updated habit list to file
- Output success message

### 2.2 `habit done <name>`

- Find habit by name; return error if not found
- Add current date (using `chrono`) to completions if not already marked
- Save updated habit list to file
- Output confirmation message

### 2.3 `habit list`

- Load habit list from file
- Display habit names and relevant info (e.g., number of completions)

### 2.4 `habit streak <name>`

- Find habit by name; return error if not found
- Calculate current streak based on consecutive completion dates
- Display streak length to user

---

## 3. Input Validation & Error Handling

- Handle missing command arguments with clear messages
- Reject duplicate habit additions
- Inform user if habit not found for `done` or `streak` commands
- Ensure data integrity when saving and loading

---

## 4. Integration Points

- CLI command handlers call core logic functions
- Persistence functions invoked to load/save data before/after mutations

---

## 5. Next Steps

- Phase 6: Testing & Validation
- Add unit and integration tests covering command logic and persistence
