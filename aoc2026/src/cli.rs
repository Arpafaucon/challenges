use clap::Parser;

#[derive(Debug, Parser)]
#[command()]
pub struct Args {
    #[arg(long)]
    pub path: String,
    #[arg(long, default_value_t = 1)]
    pub part: u8,
}


