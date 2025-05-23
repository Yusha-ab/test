# File Organizer

A Rust script to organize files into folders based on their type (Audio, Video, Documents, Photos, Compressed, Programs, Other).

## Prerequisites

Rust and Cargo need to be installed. You can find installation instructions at [https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install).

## Compilation

1.  Navigate to the `file_organizer` project directory in your terminal.
2.  Compile the script using Cargo:
    ```bash
    cargo build --release
    ```
3.  The executable will be located at `target/release/file_organizer`.

## Usage

To organize files in a specific directory:
```bash
./target/release/file_organizer /path/to/your/directory
```
(On Windows, it might be `.\target\release\file_organizer.exe \path\to\your\directory`)

To organize files in the current directory:
```bash
./target/release/file_organizer
```
(On Windows, it might be `.\target\release\file_organizer.exe`)

The script will create subfolders like 'Audio', 'Video', 'Documents', etc., within the target directory and move files into them.
Files with unrecognized extensions or no extensions will be moved to a folder named 'Other'.

After processing, the script will display a summary of how many files were successfully moved and how many failed.

## File Types

The script categorizes files into the following main types:
-   Audio (mp3, wav, aac, flac, ogg)
-   Video (mp4, mkv, avi, mov, wmv)
-   Documents (doc, docx, pdf, txt, odt, ppt, pptx, xls, xlsx)
-   Photos (jpg, jpeg, png, gif, bmp, tiff, svg)
-   Compressed (zip, tar, gz, rar, 7z)
-   Programs (exe, sh, bat, jar, py, rb, js)
-   Other (any other extension or files without an extension)
