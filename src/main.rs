use std::{env, fs, io, path::{Path, PathBuf}, process::ExitCode};

fn discover(root: &Path, mac: bool) -> io::Result<Vec<PathBuf>> {
    let mut ports = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if (mac && name.starts_with("cu.usbserial")) ||
           (!mac && name.starts_with("ttyUSB")) {
            ports.push(entry.path());
        }
    }
    ports.sort();
    Ok(ports)
}
fn main() -> ExitCode {
    if env::args().nth(1).as_deref() != Some("ports") {
        eprintln!("Usage: vx8dr ports (enumeration only; no serial I/O)");
        return ExitCode::from(2);
    }
    if !cfg!(any(target_os = "macos", target_os = "linux")) {
        eprintln!("Unsupported host");
        return ExitCode::FAILURE;
    }
    match discover(Path::new("/dev"), cfg!(target_os = "macos")) {
        Ok(ports) => {
            if ports.is_empty() { eprintln!("No matching serial device found; check cable and driver."); }
            for p in ports { println!("{}", p.display()); }
            ExitCode::SUCCESS
        }
        Err(e) => { eprintln!("Enumeration failed: {e}"); ExitCode::FAILURE }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters_and_sorts_ports() {
        let root = env::temp_dir().join(format!("vx8dr-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        for n in ["ttyUSB1", "ttyUSB0", "ttyS0", "cu.usbserial-A", "tty.usbserial-A"] {
            fs::write(root.join(n), []).unwrap();
        }
        assert_eq!(discover(&root,false).unwrap(), vec![root.join("ttyUSB0"),root.join("ttyUSB1")]);
        assert_eq!(discover(&root,true).unwrap(), vec![root.join("cu.usbserial-A")]);
        fs::remove_dir_all(root).unwrap();
    }
}
