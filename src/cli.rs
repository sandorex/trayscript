use std::path::PathBuf;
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
}

#[derive(Args, Debug, Clone)]
pub struct CmdSimple {
    // #[arg(trailing_var_arg = true, allow_hyphen_values = true, required = true)]
    // pub action_list: Vec<String>,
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
