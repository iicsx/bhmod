use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "bhmod")]
#[command(author, version, about = "TODO", long_about = None)]
pub struct Cli {
    // /// Output in JSON format (for programmatic use)
    // #[arg(short, long, global = true)]
    // pub json: bool,
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Generates a color scheme from the specified SVG directory
    ColorGen {
        /// SVG directory path
        #[arg(short = 's', long = "svg-dir")]
        svg_dir: String,
    },

    /// Swaps colors in the specified SVG directory based on provided color scheme files
    ColorSwap {
        /// Old color scheme
        #[arg(short = 'o', long = "scheme-old")]
        scheme_old: String,

        /// New color scheme
        #[arg(short = 'n', long = "schem-new")]
        scheme_new: String,

        /// SVG directory path
        #[arg(short = 's', long = "svg-dir")]
        svg_dir: String,
    },

    /// Replaces SVG sprites in the provided SWF file
    SvgReplace {
        /// SVG directory path
        #[arg(short = 's', long = "svg-dir")]
        svg_dir: String,

        /// SWF file path
        #[arg(short = 'f', long = "file")]
        file: String,
    },

    /// Copies the specified SWF file into the Brawlhalla installation directory
    Copyfile {
        /// SWF file path
        #[arg(short = 'f', long = "file")]
        file: String,

        /// Brawlhalla installation directory
        #[arg(short = 'b', long = "brawlhalla-dir")]
        brawlhalla_dir: Option<String>,
    },
}

pub fn get_args() -> Cli {
    Cli::parse()
}
