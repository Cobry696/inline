use std::{env, vec};

enum Platform {
    Flask
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut isFile: bool = false;
    let mut platform: Platform;
    let mut file_paths: Vec<&String> = vec![];
    let mut isSrc: bool = false;
    let mut from_tsf: bool = false;
    let mut tsf_in_fp: &String = &String::new();

    if args.len() < 2 {
        println!("Usage: {} <arguments>", args[0])
    }
    else if args[1] == "-h" {
        println!("HELP");
    }
    
    for arg in &args[1..] {
        if arg == "--flask" {
            platform = Platform::Flask;
        }
        else if arg == "--files" {
            isFile = true;
        }
        else if arg == "--src"{
            isSrc = true;
        }
        else if arg == "-i" {
            from_tsf = true;
        }
        else if from_tsf {
            tsf_in_fp = arg;
        }
        else if isFile {
            file_paths.push(arg);
        }
        
    }
    println!("{:?}", file_paths)

    // get pages/views

    // formulate structure

    // cull unnesecary branches

    // write smart test case for each branch

    // returns the cases and other info as a special .tsf file
    // .tsf will include an intermediate test case language that rust can compile

    // or a source file with just the cases
}
