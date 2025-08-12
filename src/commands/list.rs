use crate::models::habit_list::HabitList;

pub fn run_list(habit_list: &HabitList) {
    use chrono::{Duration, Local};
    if habit_list.habits.is_empty() {
        println!("No habits found.");
        return;
    }
    // Sort habits alphabetically
    let mut habits = habit_list.habits.clone();
    habits.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    for habit in habits {
        print!("{}: ", habit.name);
        // Show last 7 days
        let today = Local::now().date_naive();
        for i in (0..7).rev() {
            let day = today - Duration::days(i);
            if habit.completions.contains(&day) {
                print!("✅ ");
            } else {
                print!("❌ ");
            }
        }
        // Calculate streak
        let mut streak = 0;
        for i in 0.. {
            let day = today - Duration::days(i);
            if habit.completions.contains(&day) {
                streak += 1;
            } else {
                break;
            }
        }
        println!("| Streak: {}", streak);
    }
}
