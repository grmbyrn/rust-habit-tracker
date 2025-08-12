mod commands;
mod models;
mod utils;

use clap::{Parser, Subcommand};
use models::habit_list::HabitList;
use utils::storage::load_data;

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
    Delete { name: String },
}

fn main() {
    let cli = Cli::parse();

    // Load habits from storage
    let mut habit_list: HabitList = load_data().unwrap_or_default();

    match cli.command {
        Commands::Add { name } => commands::add::run_add(name, &mut habit_list),
        Commands::Done { name } => commands::done::run_done(name, &mut habit_list),
        Commands::List => commands::list::run_list(&habit_list),
        Commands::Streak { name } => commands::streak::run_streak(name, &habit_list),
        Commands::Delete { name } => commands::delete::run_delete(name, &mut habit_list),
    }
}
