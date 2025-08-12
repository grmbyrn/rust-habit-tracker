mod commands;
mod models;
mod utils;

use clap::{Parser, Subcommand};
use models::habit::Habit;
use models::habit_list::HabitList;
use utils::storage::{load_data, save_data};

#[derive(Parser)]
#[command(name = "habit")]
#[command(about = "Simple CLI Habit Tracker", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add { name: String },
    Done { name: String },
    List,
    Streak { name: String },
}

fn main() {
    let cli = Cli::parse();

    // Load habits from storage
    let mut habit_list: HabitList = load_data().unwrap_or_default();

    match cli.command {
        Commands::Add { name } => commands::add::run_add(name, &mut habit_list),
        Commands::Done { name } => {
            use chrono::Local;
            let today = Local::now().date_naive();

            if let Some(habit) = habit_list
                .habits
                .iter_mut()
                .find(|h| h.name.eq_ignore_ascii_case(&name))
            {
                if habit.completions.contains(&today) {
                    println!("'{}' is already marked as done for today.", name);
                } else {
                    habit.completions.push(today);
                    if let Err(e) = save_data(&habit_list) {
                        eprintln!("Failed to save habits: {}", e);
                    } else {
                        println!("Marked '{}' as done for today!", name);
                    }
                }
            } else {
                eprintln!("No habit named '{}' found.", name);
            }
        }
        Commands::List => {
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
        Commands::Streak { name } => {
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
    }
}
