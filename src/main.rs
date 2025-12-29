mod cli;
mod commands;

use cli::parser::Commands;
use cli::printer::{Color, print_color, print_error};
use cli::system;

use crate::cli::printer::print_success;

// ----------------------------------------------------------------------------------- //

fn main() -> std::io::Result<()> {
    let exec = system::get_ffdec_exec();
    if exec.is_none() {
        print_error(
            "=> Could not find Free Flash Decompiler. Please install it before proceeding.",
        );
        std::process::exit(1)
    }

    let exec = exec.unwrap();

    print_color(
        Color::Green,
        &format!("| Successfully found FFDEC as '{}'", exec),
    );

    let args = cli::parser::get_args();
    match args.command {
        Commands::ColorGen { svg_dir } => {
            let path_str = commands::color_gen::run(&svg_dir)?;

            print_success(&format!(
                "| Successfully generated color scheme file at {}",
                path_str
            ))
        }
        Commands::Copyfile {
            file,
            mut brawlhalla_dir,
        } => {
            if brawlhalla_dir.is_none() {
                let bhdir = system::find_bh_dir();

                if bhdir.is_err() {
                    print_error(
                        "=> Could not find Brawlhalla installation, please specify with --brawlhalla-dir or the shorthand -b",
                    );
                    std::process::exit(1);
                }

                brawlhalla_dir = Some(bhdir.unwrap());
            }

            let brawlhalla_dir = brawlhalla_dir.unwrap();

            if !system::is_bh_dir(&brawlhalla_dir) {
                print_error(&format!(
                    "=> Specified directory at {} does not appear to be a valid Brawlhalla directory.",
                    brawlhalla_dir
                ));
                std::process::exit(1);
            }

            print_success(&format!(
                "| Successfully found Brawlhalla installation at {}",
                brawlhalla_dir
            ));

            commands::copy_file::run(&file, &brawlhalla_dir)?;
        }
        Commands::SvgReplace { svg_dir, file } => {
            commands::replace_svg_files::run(&file, &svg_dir, &exec)?;
        }
        Commands::ColorSwap {
            svg_dir,
            scheme_old,
            scheme_new,
        } => {
            let count = commands::color_swap::run(&scheme_old, &scheme_new, &svg_dir)?;

            print_success(&format!("| Successfully edited {} files.", count));
        }
    };

    Ok(())
}
