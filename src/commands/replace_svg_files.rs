use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

pub fn run(file: &str, svg_dir: &str, ffdec_exec: &str) -> io::Result<()> {
    let here = std::env::current_dir().unwrap();
    let file_path = Path::new(&here).join(file);
    if !file_path.exists() {
        return Err(io::ErrorKind::NotFound.into());
    }

    let infile = file;
    let outfile = file;

    let files = get_files_in_dir(svg_dir)?;
    for svg_file in files {
        let file_name = match Path::new(&svg_file).file_name() {
            Some(f) => f,
            None => return Err(io::ErrorKind::NotFound.into()),
        };
        let id = file_name.to_str().unwrap().replace(".svg", "");

        let cmd = match Path::new(ffdec_exec).exists() {
            true => format!(
                "{} -replace {} {} {} {}",
                &ffdec_exec, infile, outfile, id, svg_file
            ),
            // `ffdec_exec` may refer to a path to the executable on windows which needs to be quoted.
            false => format!(
                "\"{}\" -replace {} {} {} {}",
                &ffdec_exec, infile, outfile, id, svg_file
            ),
        };

        let output = if cfg!(target_os = "windows") {
            Command::new("cmd")
                .args(["/C", &cmd])
                .output()
                .expect("failed to execute process")
        } else {
            Command::new("sh")
                .arg("-c")
                .arg(&cmd)
                .output()
                .expect("failed to execute process")
        };

        if output.stderr.len() > 0 {
            crate::cli::printer::print_warning(&format!(
                "There were errors replacing ID {} in {}. Please verify file integrity.\nError:\n",
                id, file
            ));
            println!("{:?}", output.stderr);
            println!("");
        }
    }

    Ok(())
}

fn get_files_in_dir(path: &str) -> Result<Vec<String>, io::ErrorKind> {
    let mut files = Vec::new();

    let entries = match fs::read_dir(path) {
        Ok(e) => e,
        Err(_) => return Err(io::ErrorKind::NotFound.into()),
    };

    for entry in entries {
        if let Ok(entry) = entry {
            if let Ok(path) = entry.path().into_os_string().into_string() {
                files.push(path);
            }
        }
    }

    Ok(files)
}
