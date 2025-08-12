# Phase 6 — Testing & Validation

**Project:** Command-Line Habit Tracker  
**Date:** 2025-08-12  
**Owner:** Graeme Byrne

---

## 1. Objectives

- Ensure core features work as intended through automated testing
- Cover typical use cases, edge cases, and error scenarios
- Validate integration between CLI, business logic, and persistence

---

## 2. Testing Strategy

### 2.1 Unit Tests

- Test individual functions such as:
  - Adding a habit (checking duplicates)
  - Marking a habit done on a date
  - Calculating streaks under various scenarios
  - Serialization and deserialization of habits

### 2.2 Integration Tests

- Simulate CLI commands end-to-end using `assert_cmd` or similar crates
- Test file I/O by loading/saving habits during tests (use temp directories)
- Verify error messages and edge case handling

---

## 3. Example Test Cases

| Feature            | Test Case Description                                         |
| ------------------ | ------------------------------------------------------------- |
| Add Habit          | Add new habit, reject duplicate names                         |
| Mark Done          | Mark completion for today, reject unknown habit               |
| List Habits        | List habits with correct details                              |
| Streak Calculation | Streaks calculated correctly for consecutive and skipped days |

---

## 4. Tools & Frameworks

- Built-in Rust test framework (`cargo test`)
- `assert_cmd` for CLI command testing
- `tempfile` for safe temporary file management in tests

---

## 5. Next Steps

- Implement tests based on this plan
- Review test results and fix issues as needed
- Proceed to Phase 7: Documentation & Packaging
