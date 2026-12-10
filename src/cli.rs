use clap::{Args, Parser, Subcommand};

// TODO allow aliases like "cosmic" which would load ~/.config/trayscript/cosmic.ron
#[derive(Parser, Debug, Clone)]
#[command(author, version, about)]
pub struct Cli {
    /// Prints example config and runs it for demo purposes
    #[clap(long, exclusive = true)]
    pub example: bool,

    /// Prints compile-time documentation for the config types
    #[clap(long, exclusive = true)]
    pub docs: bool,

    /// Config file path
    #[arg(required_unless_present_any = ["example", "docs"])]
    pub config: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_cli() {
        use clap::CommandFactory;
        Cli::command().debug_assert()
    }
}
