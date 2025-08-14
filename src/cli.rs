use clap::Parser;

#[derive(Parser)]
#[command(version, about)]
pub struct Args {
    pub file: String,
}
