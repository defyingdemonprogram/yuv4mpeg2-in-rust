mod sim;
mod render;
mod preview;
mod avi;
mod config;

use std::io;
use std::io::Write;

fn print_help(output: &mut impl Write, program: &str) -> io::Result<()> {
    writeln!(output, "Usage: {} <SUBCOMMAND> [OPTIONS]", program)?;
    writeln!(output, "SUBCOMMANDS:")?;
    writeln!(output, "    render    render the final video and audio files")?;
    writeln!(output, "    preview   preview the video and audio")?;
    writeln!(output, "    help      print this help message to stdout and exit with 0 code")?;
    writeln!(output, "    avi       render the final video with audio in .avi container")?;
    Ok(())
}

fn main() {
    let mut args = std::env::args();
    let program = args.next().expect("Expected program name");   // skip program
    if let Some(subcommand) = args.next() {
        match subcommand.as_str() {
            "render" => render::main().unwrap(),
            "preview" => preview::main(),
            "avi" => avi::main().unwrap(),
            "help" => print_help(&mut std::io::stdout(), &program).unwrap(),
            _     => {
                eprintln!("ERROR: unknown subcommand: {}", subcommand);
                print_help(&mut std::io::stderr(), &program).unwrap();
                std::process::exit(1);
            }
        }
    } else {
        eprintln!("ERROR: subcommand expected");
        print_help(&mut std::io::stderr(), &program).unwrap();
        std::process::exit(1);
    }
}
