use crate::models::habit_list::HabitList;

pub fn run_streak(name: String, habit_list: &HabitList) {
    use chrono::{Duration, Local};
    let today = Local::now().date_naive();

    if let Some(habit) = habit_list
        .habits
        .iter()
        .find(|h| h.name.eq_ignore_ascii_case(&name))
    {
        let mut streak = 0;
        for i in 0.. {
            let day = today - Duration::days(i);
            if habit.completions.contains(&day) {
                streak += 1;
            } else {
                break;
            }
        }
        println!("Current streak for '{}': {} day(s)", name, streak);
    } else {
        eprintln!("No habit named '{}' found.", name);
    }
}
