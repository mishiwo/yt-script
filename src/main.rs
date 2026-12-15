use std::io::{self,Write};
use std::process::Command;
// use std::collections::HashMap;
// use std::fs:File;

fn main() {
    print!("Enter a link: ");
    io::stdout().flush().unwrap();

    // let mut paths = HashMaps::new();
    // let mut path = String::from("~\\Downloads");

    // if cfg!(target_os = "windows") {
    //     path = "C:\\Users\\Juan\\Downloads".to_string();
    // }
    // else {
    //     path = "~/Downloads".to_string();
    // }

    // paths.insert("windows".to_string(),"C:\\Users\\Juan\\Downloads".to_string())
    // paths.insert("linux".to_string(),"~/Downloads".to_string())

    let mut phrase: String = String::new();

    io::stdin().read_line(&mut phrase).unwrap();
    
    let phrase = phrase.trim();

    let output = Command::new("yt-dlp")
        .arg(&phrase)
        .current_dir(".")
        .status()
        .unwrap();

    println!("Done!!! {}", output);

    println!("Press enter to quit...");

    let mut confirmation = String::new();

    io::stdin().read_line(&mut confirmation).unwrap();
}
