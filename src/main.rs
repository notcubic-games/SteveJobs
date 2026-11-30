use std::fs;
use std::io;
use std::error::Error;

fn main() -> Result<(),Box<dyn Error>> {
    let script: String = fs::read_to_string("script.ligma")?;
    let commands: Vec<&str> = script.split_whitespace().collect();
    let mut inc: usize = 0;
    let mut file_inc: usize = 0;
    let mut data: usize = 0;
    loop {
        if inc >= commands.len() {
            break
        }
        let current: &str = commands.get(inc).expect("LineError");
        
        match current {
            "I'm" => {
                let inputs: String = fs::read_to_string("input.balls")?;
                if let Some(input) = inputs.chars().nth(file_inc) {
                    data = input.to_digit(16).expect("Invalid datapoint in input.balls") as usize;
                    file_inc += 1;
                } else {
                    break
                }
            }, // set data to next input from file
            "So" => data += 1, // increase data
            "Sad" => data -= 1, // decrease data
            "SteveJobs" => inc = data, // jump to line (data)
            "Died" => println!("{}", data), // output
            "Of" => inc += 1, // comment
            "Ligma" => {
                if data % 2 != 0 {
                    inc += 1;
                }
            }, // skip next line if odd
            "Balls" => data = data.pow(2), // square (data)
            _ => println!("Stupid programmer didn't make functional code")
            }
        inc += 1;
    }
    println!("Script complete.");
    let mut throwaway = String::new();
    let _ = io::stdin().read_line(&mut throwaway);
    return Ok(())
}