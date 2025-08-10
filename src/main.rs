use std::fs;
use std::io::{self, Write};
use std::path::Path;
use chrono::Local;

fn is_safe_path(filename: &str) -> bool {
    let path = Path::new(filename);
    !filename.contains("..") && path.is_relative()
}

fn get_timestamp() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

fn log_action(action: &str, filename: &str) {
    let log_dir = "./logs";
    if fs::create_dir_all(log_dir).is_err() {
        eprintln!("Failed to create log directory.");
        return;
    }
    let log_path = format!("{}/logfile.txt", log_dir);
    if let Ok(mut file) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path) {
        
        let log_entry = format!("[{}] {}: {}\n", get_timestamp(), action, filename);
        if file.write_all(log_entry.as_bytes()).is_err() {
            eprintln!("Failed to write to log file.");
        }
    }
}

fn backup_file(filename: &str) {
    if !is_safe_path(filename) {
        eprintln!("Invalid file path.");
        return;
    }

    let backup_name = format!("{}.bak", filename);

    match fs::copy(filename, &backup_name) {
        Ok(_) => {
            println!("Your backup created: {}", backup_name);
            log_action("Performed backup", filename);
        },
        Err(e) => eprintln!("Failed to backup file: {}", e),
    }
}

fn restore_file(filename: &str) {
    if !is_safe_path(filename) {
        eprintln!("Invalid file path.");
        return;
    }

    let backup_name = format!("{}.bak", filename);

    match fs::copy(&backup_name, filename) {
        Ok(_) => {
            println!("File restored from: {}", backup_name);
            log_action("Performed restore", filename);
        },
        Err(e) => eprintln!("Failed to restore file: {}", e),
    }
}

fn delete_file(filename: &str) {
    if !is_safe_path(filename) {
        eprintln!("Invalid file path.");
        return;
    }

    println!("Are you sure you want to delete {}? Type YES to confirm:", filename);

    let mut confirm = String::new();
    if io::stdin().read_line(&mut confirm).is_err() {
        eprintln!("Failed to read input.");
        return;
    }

    if confirm.trim() == "YES" {
        match fs::remove_file(filename) {
            Ok(_) => {
                println!("File deleted.");
                log_action("Performed delete", filename);
            },
            Err(e) => eprintln!("Failed to delete file: {}", e),
        }
    } else {
        println!("Delete cancelled.");
    }
}

fn main() {
    let mut filename = String::new();
    let mut command = String::new();

    println!("Please enter your file name:");
    if io::stdin().read_line(&mut filename).is_err() {
        eprintln!("Failed to read filename.");
        return;
    }
    let filename = filename.trim();
    if filename.is_empty() || filename.len() > 255 {
        eprintln!("Filename is invalid or too long.");
        return;
    }

    println!("Please enter your command (backup, restore, delete):");
    if io::stdin().read_line(&mut command).is_err() {
        eprintln!("Failed to read command.");
        return;
    }
    let command = command.trim();

    match command {
        "backup" => backup_file(filename),
        "restore" => restore_file(filename),
        "delete" => delete_file(filename),
        _ => println!("Unknown command"),
    }
}
