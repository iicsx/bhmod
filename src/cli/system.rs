use std::io;
use std::path::Path;
use std::process::{Command, Output};

pub fn command(cmd: &str, args: Vec<&str>) -> Result<Output, ()> {
    let arg_string = cmd.to_string() + " " + &args.join(" ");

    let output = if cfg!(target_os = "windows") {
        Command::new("cmd")
            .args(["/C", &arg_string])
            .output()
            .expect("failed to execute process")
    } else {
        Command::new("sh")
            .arg("-c")
            .arg(&arg_string)
            .output()
            .expect("failed to execute process")
    };

    Ok(output)
}

pub fn get_ffdec_exec() -> Option<String> {
    let names = vec!["ffdec-cli.exe", "ffdec.bat", "ffdec.sh", "ffdec"]; // 2 windows commands, osx, linux

    let mut output: Option<String> = None;
    let mut i = 0;
    while output == None && i < names.len() {
        let base_command = match cfg!(target_os = "windows") {
            true => "where",
            false => "which",
        };

        let out = command(base_command, vec![names[i]]);

        if out.is_err() {
            continue;
        }

        let out = out.unwrap();

        if out.stderr.len() == 0 {
            output = Some(names[i].to_string());
        }

        i += 1;
    }

    if output.is_none() && cfg!(target_os = "windows") {
        output = match try_find_windows_ffdec() {
            Ok(path) => Some(path),
            Err(_) => return None,
        }
    }

    output
}

pub fn try_find_windows_ffdec() -> io::Result<String> {
    // why are we even calling this function if we are not on windows...
    if !cfg!(target_os = "windows") {
        return Err(io::ErrorKind::InvalidInput.into());
    }

    let default_installation_path = Path::new("C:\\Program Files (x86)\\FFDec\\ffdec-cli.exe");
    if default_installation_path.exists() {
        return Ok(String::from(default_installation_path.to_str().unwrap()));
    }

    Err(io::ErrorKind::NotFound.into())
}

pub fn find_bh_dir() -> io::Result<String> {
    let res = match cfg!(target_os = "windows") {
        true => command(
            "dir",
            vec!["\"C:\\Program Files (x86)\\Brawlhalla\"", "/s/b", "/ad"],
        ),
        false => command(
            "find",
            vec!["$HOME", "-name", "\"Brawlhalla\"", "-printf", "%P\n"],
        ),
    };

    if res.is_err() {
        return Err(io::ErrorKind::NotFound.into());
    }

    Ok(String::from_utf8(res.unwrap().stdout).unwrap())
}

pub fn is_bh_dir(path: &str) -> bool {
    let files_to_find = vec![
        "bones",
        "languages",
        "images",
        "icons",
        "anims",
        "fontData",
        "audio",
        "sprites",
        "mapArt",
    ];

    for file in files_to_find {
        let full_path = Path::new(path).join(file);

        if !full_path.exists() {
            return false;
        }
    }

    true
}
