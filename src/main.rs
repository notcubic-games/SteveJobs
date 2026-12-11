use std::fs;
use std::io;
use std::io::Write;
use std::time;
use std::thread;
use std::error::Error;

fn main() -> Result<(),Box<dyn Error>> {
    let script: String = fs::read_to_string("script.ligma")?;
    let commands: Vec<&str> = script.split_whitespace().collect();
    let cus_out: Vec<char> = fs::read_to_string("customOutputs.balls")?.chars().collect();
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
            "Died" => {
                print!("{}", data);
                io::stdout().flush().unwrap();
            }, // output
            "Of" => inc += 1, // comment
            "Ligma" => {
                if data % 2 != 0 {
                    inc += 1;
                }
            }, // skip next line if odd
            "Balls" => data = data.pow(2), // square (data)
            "Who" => {
                runinstance(commands.get(inc + 1).expect("MissingPathArgument")).expect("ErrorInSecondaryScript");
                inc += 1;
            }, // run another script to completion before contiuing. The next command is passed as the file path for the secondary script, and skipped to avoid errors. the secondary script pulls from the same inputs.balls file, starting from the first input. This command cannot be used in secondary scripts.
            "Hell" => {
                let time = time::Duration::from_secs(data.try_into().unwrap());
                thread::sleep(time);
            }, // create a delay of x seconds, where x is data's current value.
            "The" => data = 0, // reset data to 0
            "Is" => {
                print!("{}", cus_out[data]);
                io::stdout().flush().unwrap();
            }, // output character at point data from customOutputs.balls
            _ => {
                println!("\nStupid programmer didn't make functional code");
        }
            }
        inc += 1;
    }
    println!("\nScript complete.");
    let mut throwaway = String::new();
    let _ = io::stdin().read_line(&mut throwaway);
    return Ok(())
}

fn runinstance(script_path: &str) -> Result<(),Box<dyn Error>> {
    let script0: String = fs::read_to_string(script_path)?;
    let commands0: Vec<&str> = script0.split_whitespace().collect();
    let cus_out0: Vec<char> = fs::read_to_string("customOutputs.balls")?.chars().collect();
    let mut inc0: usize = 0;
    let mut file_inc0: usize = 0;
    let mut data0: usize = 0;
    loop {
        if inc0 >= commands0.len() {
            break
        }
        let current: &str = commands0.get(inc0).expect("LineError");
        
        match current {
            "I'm" => {
                let inputs: String = fs::read_to_string("input.balls")?;
                if let Some(input) = inputs.chars().nth(file_inc0) {
                    data0 = input.to_digit(16).expect("Invalid datapoint in input.balls") as usize;
                    file_inc0 += 1;
                } else {
                    break
                }
            }, // set data to next input from file
            "So" => data0 += 1, // increase data
            "Sad" => data0 -= 1, // decrease data
            "SteveJobs" => inc0 = data0, // jump to line (data)
            "Died" => {
                print!("{}", data0);
                io::stdout().flush().unwrap();
            }, // output
            "Of" => inc0 += 1, // comment
            "Ligma" => {
                if data0 % 2 != 0 {
                    inc0 += 1;
                }
            }, // skip next line if odd
            "Balls" => data0 = data0.pow(2), // square (data)
            "Hell" => {
                let time = time::Duration::from_secs(data0.try_into().unwrap());
                thread::sleep(time);
            }, // create a delay of x seconds, where x is data's current value.
            "The" => data0 = 0, // reset data to 0
            "Is" => {
                print!("{}", cus_out0[data0]);
                io::stdout().flush().unwrap();
            }, // output character at point data from customOutputs.balls
            _ => {
                println!("\nStupid programmer didn't make functional code");
        }
            }
        inc0 += 1;
    }
    return Ok(())
}