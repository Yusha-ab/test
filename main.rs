use std::fs;
use std::path::Path;
use std::io;

fn main() -> io::Result<()> {
    let paths = fs::read_dir(".")?;

    for path_result in paths {
        let path = match path_result {
            Ok(path) => path.path(),
            Err(e) => {
                eprintln!("Error reading directory entry: {}", e);
                continue;
            }
        };

        if path.is_file() {
            if let Some(extension) = path.extension() {
                if let Some(extension_str) = extension.to_str() {
                    let dir_path = Path::new(extension_str);
                    if !dir_path.exists() {
                        if let Err(e) = fs::create_dir(dir_path) {
                            eprintln!("Error creating directory '{}': {}", extension_str, e);
                            continue;
                        }
                    }

                    if let Some(file_name) = path.file_name() {
                        let new_path = dir_path.join(file_name);
                        if let Err(e) = fs::rename(&path, &new_path) {
                            eprintln!("Error moving file {:?}: {}", path, e);
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
