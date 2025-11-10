// src/args.rs
use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Path to the model config YAML file
    #[arg(long, short = 'm')]
    pub model: String,

    /// Path to the Jinja2 prompt template file
    #[arg(long, short = 'p')]
    pub prompt: String,

    /// Optional: pass input via stdin (e.g., git diff)
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub extra_args: Vec<String>,
}