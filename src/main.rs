use clap::Parser;

/// alpha CLI: П-42 breakout engine and market collectors.
#[derive(Debug, Parser)]
#[command(name = "alpha", version = option_env!("ALPHA_COMMIT").unwrap_or("unknown"))]
struct Cli {
    #[command(subcommand)]
    cmd: TopCommand,
}

// parsed once at start: the `breakout xgrid` variant carries every flag of the sweep (TK-1112 part D added the null's), so it is the large one
#[allow(clippy::large_enum_variant)]
#[derive(Debug, clap::Subcommand)]
enum TopCommand {
    /// Коллекторы рынка по WebSocket (G-022): приём, запись, health.
    #[cfg(target_os = "linux")]
    Collect {
        #[command(subcommand)]
        cmd: alpha::collector::cli::CollectCommand,
    },
    /// П-42: пробой часового уровня на минутках Binance (convert / run / hand).
    Breakout {
        #[command(subcommand)]
        cmd: alpha::breakout::cli::BreakoutCommand,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        #[cfg(target_os = "linux")]
        TopCommand::Collect { cmd } => alpha::collector::cli::dispatch(cmd),
        TopCommand::Breakout { cmd } => alpha::breakout::cli::dispatch(cmd),
    }
}
