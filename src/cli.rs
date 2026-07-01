use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(author, version, about = "Mini Stack Virtual Machine")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Asm {
        input: String,
        output: String,
    },

    Run {
        input: String,

        #[arg(long)]
        trace: bool,
    },

    Dis {
        input: String,
    },
}
