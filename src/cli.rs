use std::path::PathBuf;
use clap::{Args, Parser, Subcommand};

#[derive(Parser, Debug, Clone)]
#[command(author, version, about)]
pub struct Cli {
    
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
