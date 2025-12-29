use std::fs;
use std::io;
use std::path::Path;

pub fn run(map_from: &str, map_to: &str, dir: &str) -> io::Result<u32> {
    if !Path::new(map_from).is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("'{}' is not a file", map_from),
        ));
    }

    if !Path::new(map_to).is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("'{}' is not a file", map_to),
        ));
    }

    if !Path::new(dir).is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("'{}' is not a directory", dir),
        ));
    }

    let from_lines: Vec<String> = fs::read_to_string(map_from)?
        .lines()
        .map(String::from)
        .collect();

    let to_lines: Vec<String> = fs::read_to_string(map_to)?
        .lines()
        .map(String::from)
        .collect();

    let replacements: Vec<(&str, &str)> = from_lines
        .iter()
        .zip(to_lines.iter())
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();

    let mut count = 0;

    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().and_then(|s| s.to_str()) == Some("svg") {
            let mut contents = fs::read_to_string(&path)?;
            for (from, to) in &replacements {
                contents = contents.replace(from, to);
            }
            fs::write(&path, contents)?;
            count += 1;
        }
    }

    Ok(count)
}
