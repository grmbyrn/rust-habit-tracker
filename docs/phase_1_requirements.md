# Phase 1 — Requirements & Planning

**Project:** Command-Line Habit Tracker (MVP)  
**Date:** 2025-08-12  
**Owner:** Graeme Byrne

---

## 1. Purpose

The purpose of this application is to provide a lightweight, terminal-based habit tracking tool that allows users to log daily habit completions, view progress over time, and maintain streaks. This app is targeted at individuals who prefer a distraction-free CLI workflow and want to avoid complex GUI applications.

**Business Value:**

- Improves personal productivity tracking
- Portable — works on any OS with minimal setup
- Teaches Rust concepts: CLI design, data persistence, date handling, structured error management

---

## 2. Scope

### In Scope (MVP)

- Add new habits with a human-readable name
- Mark a habit as completed for today’s date
- List all habits with recent completion history (last 7 days)
- View streak count for each habit
- **Delete a habit by name**
- Persistent storage of data between runs (JSON file)
- Works entirely offline

### Out of Scope (for MVP)

- Reminders or notifications
- Cloud sync or multi-device support
- Detailed analytics beyond streaks and weekly history
- Configurable categories/tags
- Editing habits (will be considered for v1.1)

---

## 3. User Stories

1. **Add Habit**  
   _As a user, I want to add a habit so I can start tracking it._  
   **Acceptance Criteria:**

   - Command: `habit add "Drink 2 liters of water"`
   - Returns: `Habit "Drink 2 liters of water" added.`
   - Habit is persisted to storage immediately

2. **Mark Habit Done**  
   _As a user, I want to mark a habit as completed for today so I can track my streak._  
   **Acceptance Criteria:**

   - Command: `habit done "Drink 2 liters of water"`
   - Returns: `Marked "Drink 2 liters of water" as done for 2025-08-12.`
   - If already marked, return: `Habit already marked as done for today.`

3. **List Habits**  
   _As a user, I want to list all habits with recent completion status so I can see my progress._  
   **Acceptance Criteria:**

   - Command: `habit list`
   - Output includes habit name, weekly completion marks (✅ or ⬜), and current streak count

4. **View Streak for Habit**  
   _As a user, I want to view the streak for a specific habit so I can measure consistency._  
   **Acceptance Criteria:**
   - Command: `habit streak "Drink 2 liters of water"`
   - Returns: `Current streak: 5 days`

5. **Delete Habit**  
   _As a user, I want to delete a habit so I can remove habits I no longer want to track._  
   **Acceptance Criteria:**

   - Command: `habit delete "Drink 2 liters of water"`
   - Returns: `Habit "Drink 2 liters of water" deleted.`
   - If habit does not exist, return: `No habit named "Drink 2 liters of water" found.`

---

## 4. CLI Command Reference (MVP)

| Command                   | Description                                   | Example                              |
| ------------------------- | --------------------------------------------- | ------------------------------------ |
| `habit add "<name>"`      | Add a new habit                               | `habit add "Meditate 10 minutes"`    |
| `habit done "<name>"`     | Mark habit completed for today                | `habit done "Meditate 10 minutes"`   |
| `habit list`              | Show all habits with last 7 days’ completions | `habit list`                         |
| `habit streak "<name>"`   | Show streak count for one habit               | `habit streak "Meditate 10 minutes"` |
| `habit delete "<name>"`   | Delete a habit by name                        | `habit delete "Meditate 10 minutes"` |

---

## 5. Acceptance Criteria for MVP

- Data is stored persistently in a `habits.json` file in the user’s home directory
- All CLI commands run without panics and provide clear error messages
- Commands can be run in any order without causing inconsistent state
- Listing shows habits in alphabetical order
- Works on Linux, macOS, and Windows

---

## 6. Constraints & Assumptions

- **Storage format**: JSON, human-readable, editable with a text editor
- **Dependencies**:
  - `clap` for CLI parsing
  - `serde` / `serde_json` for serialization
  - `chrono` for date handling
  - `dirs` for locating home directory
- **Execution environment**: User must have Rust installed (no binary distribution in MVP)
- **Time zone handling**: All dates are local to user’s system clock

---

## 7. Risks

- User could manually edit the JSON file and corrupt it — must handle gracefully
- Time zone changes (travel, daylight savings) could affect streak calculations
- Habits with identical names could cause conflicts — MVP will disallow duplicates
