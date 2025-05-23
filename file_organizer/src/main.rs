use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::path::PathBuf; // For constructing paths
use std::process;

fn get_folder_for_extension(extension: &str) -> &str {
    match extension {
        "mp3" | "wav" | "aac" | "flac" | "ogg" => "Audio",
        "mp4" | "mkv" | "avi" | "mov" | "wmv" => "Video",
        "doc" | "docx" | "pdf" | "txt" | "odt" | "ppt" | "pptx" | "xls" | "xlsx" => "Documents",
        "exe" | "sh" | "bat" | "jar" | "py" | "rb" | "js" => "Programs",
        "zip" | "tar" | "gz" | "rar" | "7z" => "Compressed",
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "tiff" | "svg" => "Photos",
        _ => "Other",
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    let target_dir_path_str;
    if args.len() > 1 {
        target_dir_path_str = args[1].clone();
    } else {
        let current_dir_path_buf = env::current_dir()?;
        target_dir_path_str = current_dir_path_buf.to_string_lossy().into_owned();
        println!(
            "No directory specified, using current directory: {}",
            target_dir_path_str
        );
    }

    let target_path = Path::new(&target_dir_path_str);

    if !target_path.is_dir() {
        eprintln!(
            "Error: '{}' is not a valid directory.",
            target_dir_path_str
        );
        process::exit(1);
    }

    println!("Processing files in directory: {}", target_path.display());

    for entry_result in fs::read_dir(target_path)? {
        let entry = match entry_result {
            Ok(entry) => entry,
            Err(e) => {
                eprintln!("Warning: Failed to read directory entry: {}", e);
                continue; 
            }
        };

        let entry_path: PathBuf = entry.path();

        let file_type = match entry.file_type() {
            Ok(ft) => ft,
            Err(e) => {
                eprintln!(
                    "Warning: Failed to get file type for '{}': {}",
                    entry_path.display(),
                    e
                );
                continue; 
            }
        };

        if !file_type.is_file() {
            continue;
        }

        let file_name_os_str = match entry_path.file_name() {
            Some(name) => name,
            None => {
                eprintln!(
                    "Warning: Could not get file name for '{}', skipping.",
                    entry_path.display()
                );
                continue;
            }
        };

        let file_name_str = match file_name_os_str.to_str() {
            Some(name) => name,
            None => {
                eprintln!(
                    "Warning: File name component of path '{}' is not valid UTF-8, skipping.",
                    entry_path.display()
                );
                continue;
            }
        };

        let extension_str = entry_path
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("");

        let folder_name_str = get_folder_for_extension(extension_str);
        
        let category_folder_path = target_path.join(folder_name_str);
        let destination_path = category_folder_path.join(file_name_str);

        // Create category folder if it doesn't exist
        if !category_folder_path.exists() {
            match fs::create_dir_all(&category_folder_path) {
                Ok(_) => {
                    println!("Created folder: '{}'", category_folder_path.display());
                }
                Err(e) => {
                    eprintln!(
                        "Warning: Could not create folder '{}': {}. Skipping file '{}'.",
                        category_folder_path.display(),
                        e,
                        entry_path.display()
                    );
                    continue; // Skip this file if folder creation fails
                }
            }
        }

        // Move the file
        match fs::rename(&entry_path, &destination_path) {
            Ok(_) => {
                println!(
                    "Moved '{}' to '{}'",
                    entry_path.display(),
                    destination_path.display()
                );
            }
            Err(e) => {
                eprintln!(
                    "Warning: Could not move file '{}' to '{}': {}.",
                    entry_path.display(),
                    destination_path.display(),
                    e
                );
            }
        }
    }

    Ok(())
}
