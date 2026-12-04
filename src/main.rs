//! Word Chain - Main entry point

use anyhow::Result;
use clap::Parser;
use word_chain::{app::App, AppConfig};

#[derive(Parser, Debug)]
#[command(name = "word-chain", version, about = "A console word chain game")]
struct Args {
    /// Game mode: classic, timed, challenge
    #[arg(short, long, default_value = "classic")]
    mode: String,

    /// Path to custom word list
    #[arg(short, long)]
    word_list: Option<String>,

    /// Disable colors
    #[arg(long)]
    no_color: bool,

    /// Colorblind mode: protanopia, deuteranopia, tritanopia
    #[arg(long)]
    colorblind: Option<String>,

    /// High contrast mode
    #[arg(long)]
    high_contrast: bool,

    /// Show help
    #[arg(short, long)]
    help: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.help {
        println!("Word Chain - A console word chain game");
        println!("\nUsage: word-chain [OPTIONS]");
        println!("\nOptions:");
        println!(
            "  -m, --mode <MODE>        Game mode (classic, timed, challenge) [default: classic]"
        );
        println!("  -w, --word-list <PATH>   Path to custom word list");
        println!("      --no-color           Disable colored output");
        println!(
            "      --colorblind <TYPE>  Colorblind mode (protanopia, deuteranopia, tritanopia)"
        );
        println!("      --high-contrast      Enable high contrast mode");
        println!("  -h, --help               Show this help");
        return Ok(());
    }

    let config = AppConfig::new(args.mode, args.word_list);
    let mut app = App::new(config)?;
    app.run()?;
    Ok(())
}
