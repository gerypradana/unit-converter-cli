mod history;
mod units;

use clap::{Parser, Subcommand};
use std::process::ExitCode;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Konversi nilai antara dua satuan dalam kategori yang sama
    Convert {
        /// Satuan asal
        #[arg(long)]
        from: String,
        /// Satuan tujuan
        #[arg(long)]
        to: String,
        /// Nilai yang akan dikonversi
        #[arg(long, allow_negative_numbers = true)]
        value: f64,
    },
    /// Tampilkan semua satuan yang didukung
    List,
    /// Tampilkan riwayat dari conversion.json di direktori saat ini
    History,
}

fn run(command: Command) -> Result<(), String> {
    match command {
        Command::Convert { from, to, value } => {
            let result = units::convert(&from, &to, value)?;
            history::save(&result)?;
            println!("{result}");
        }
        Command::List => {
            println!("Satuan yang didukung:\n");
            for (i, unit) in units::UNITS.iter().enumerate() {
                println!("{}. {unit}", i + 1);
            }
        }
        Command::History => {
            let entries = history::load()?;
            println!("Riwayat Konversi:\n");
            if entries.is_empty() {
                println!("Belum ada konversi.");
            }
            for (i, entry) in entries.iter().enumerate() {
                println!("{}. {entry}", i + 1);
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("Error: [ERROR] {message}");
            ExitCode::FAILURE
        }
    }
}
