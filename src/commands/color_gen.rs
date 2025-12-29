use regex::Regex;
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

pub fn run(svg_dir: &str) -> io::Result<String> {
    let dir_path = Path::new(svg_dir);
    let mut colors = BTreeSet::new();

    let hex_regex = Regex::new(r"#[0-9a-fA-F]{6}").unwrap();

    for entry in fs::read_dir(dir_path)? {
        let entry = entry?;
        let path = entry.path();

        if path.extension().map_or(false, |ext| ext == "svg") {
            let content = fs::read_to_string(&path)?;
            for cap in hex_regex.captures_iter(&content) {
                colors.insert(cap[0].to_string());
            }
        }
    }

    let here = env::current_dir().unwrap();
    let file_name = "scheme_old.txt";
    let _ = write_to_file(colors, file_name);
    let path = Path::new(&here).join(file_name);
    if !path.exists() {
        return Err(io::ErrorKind::NotFound.into());
    }

    let path_str = path.to_str().unwrap();

    Ok(String::from(path_str))
}

fn write_to_file(
    content: BTreeSet<String>,
    output_file: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut file = fs::File::create(output_file)?;
    for color in content {
        writeln!(file, "{}", color)?;
    }

    Ok(())
}
