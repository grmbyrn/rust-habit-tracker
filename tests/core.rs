use assert_cmd::Command;
use predicates::prelude::*;
use predicates::str;
use tempfile::TempDir;

fn run_with_temp_home<F: FnOnce(&TempDir)>(test: F) {
    let temp_dir = TempDir::new().unwrap();
    test(&temp_dir);
}

#[test]
fn test_add_and_list_habit() {
    run_with_temp_home(|temp_dir| {
        let mut cmd = Command::cargo_bin("habit_tracker").unwrap();
        cmd.env("HOME", temp_dir.path());
        cmd.arg("add").arg("TestHabit").assert().success();

        let mut cmd = Command::cargo_bin("habit_tracker").unwrap();
        cmd.env("HOME", temp_dir.path());
        cmd.arg("list").assert().stdout(str::contains("TestHabit"));
    });
}

#[test]
fn test_done_and_streak() {
    run_with_temp_home(|temp_dir| {
        let mut cmd = Command::cargo_bin("habit_tracker").unwrap();
        cmd.env("HOME", temp_dir.path());
        cmd.arg("add").arg("StreakHabit").assert().success();

        let mut cmd = Command::cargo_bin("habit_tracker").unwrap();
        cmd.env("HOME", temp_dir.path());
        cmd.arg("done").arg("StreakHabit").assert().success();

        let mut cmd = Command::cargo_bin("habit_tracker").unwrap();
        cmd.env("HOME", temp_dir.path());
        cmd.arg("streak")
            .arg("StreakHabit")
            .assert()
            .stdout(str::contains("1"));
    });
}

#[test]
fn test_delete_habit() {
    run_with_temp_home(|temp_dir| {
        let mut cmd = Command::cargo_bin("habit_tracker").unwrap();
        cmd.env("HOME", temp_dir.path());
        cmd.arg("add").arg("DeleteMe").assert().success();

        let mut cmd = Command::cargo_bin("habit_tracker").unwrap();
        cmd.env("HOME", temp_dir.path());
        cmd.arg("delete")
            .arg("DeleteMe")
            .assert()
            .stdout(str::contains("deleted"));

        let mut cmd = Command::cargo_bin("habit_tracker").unwrap();
        cmd.env("HOME", temp_dir.path());
        cmd.arg("list")
            .assert()
            .stdout(str::contains("DeleteMe").not());
    });
}
