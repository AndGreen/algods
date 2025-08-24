use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "algods")]
#[command(about = "CLI демо для алгоритмов и структур данных", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Пример: распечатать приветствие
    Hello {},
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Hello {} => {
            println!("algods CLI: hello");
        }
    }
}
