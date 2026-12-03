//! `dida365` command-line entry point.

use clap::Parser;
use dida365_cli::cli::Cli;
use dida365_cli::commands;
use dida365_cli::context::RuntimeContext;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let mut context = RuntimeContext::load(&cli)?;
    commands::run(cli.command, &mut context).await
}
