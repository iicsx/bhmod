use std::io;
use std::process::Command;

pub fn run(file: &str, bh_dir: &str) -> io::Result<()> {
    let output = if cfg!(target_os = "windows") {
        let cmd = format!("copy {} {} /Y", file, bh_dir);
        Command::new("cmd")
            .args(["/C", &cmd])
            .output()
            .expect("failed to execute process")
    } else {
        let cmd = format!("cp {} {}", file, bh_dir);
        Command::new("sh")
            .arg("-c")
            .arg(&cmd)
            .output()
            .expect("failed to execute process")
    };

    if output.stderr.is_empty() {
        return Err(io::ErrorKind::BrokenPipe.into());
    }

    Ok(())
}
