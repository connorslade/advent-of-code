use anyhow::Result;
use clap::Parser;

use args::{Args, Commands};
use common::Solution;
mod args;
mod commands;

fn main() -> Result<()> {
    let args = Args::parse();

    match &args.command {
        Commands::Run(cmd) => commands::run::run(cmd)?,
        Commands::RunAll(cmd) => commands::run_all::run(cmd)?,
        Commands::List(cmd) => commands::list::list(cmd)?,
    }

    Ok(())
}

fn get_year(year: u16) -> &'static [Solution] {
    match year {
        2021 => aoc_2021::SOLUTIONS,
        2022 => aoc_2022::SOLUTIONS,
        2023 => aoc_2023::SOLUTIONS,
        2024 => aoc_2024::SOLUTIONS,
        2025 => aoc_2025::SOLUTIONS,
        2026 => aoc_2026::SOLUTIONS,
        _ => &[],
    }
}

// cargo test -p aoc_2026 day_01::part_a -- --nocapture
