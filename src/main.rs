use std::path::Path;
use std::fs;

fn main() {
    println!("Hello, world!");
    let _ = depth_search(&&&mut Path::new("./target"));
}

fn depth_search(dir: &Path) -> Result<(), String> {
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    files.sort_by_key(|f| f.file_name());

    for f in files {
        if fs::metadata(f.path()).unwrap().is_file() {
            println!("It's a file: {:?}", f.file_name());
        } else {
            let _ = depth_search(&f.path());
        }
    }

    Ok(())
}