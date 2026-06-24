use clap::Parser;
use clap_stdin::FileOrStdin;
use tokio::{fs::read_to_string, io::AsyncReadExt};

// pub mod ast;
pub mod pipeline;
pub mod structs;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
	#[arg(short, long)]
	file: Vec<FileOrStdin>,
	#[arg(short, long)]
	exec: Vec<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
	let args = Args::parse();

	println!("{args:#?}\n");

	for file in &args.file {
		let mut br = tokio::io::BufReader::new(file.into_async_reader().await?);
		let mut src = String::new();
		br.read_to_string(&mut src).await?;
		println!("{src}");
	}

	for exec in &args.exec {
		println!("executing: {exec:?}");
	}

	Ok(())
}

pub trait Source {}

impl<R> Source for std::io::BufReader<R> {}

impl<R> Source for tokio::io::BufReader<R> {}

impl Source for &str {}

pub struct Repl {
	buf: String,
}

impl Source for Repl {}
