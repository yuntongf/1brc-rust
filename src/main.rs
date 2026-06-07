use brc::run;
use std::time::Instant;

const INPUT_FILE_PATH: &str = "./data/measurements_10m.txt";
const OUTPUT_FILE_PATH: &str = "./data/out.txt";

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut input_path = INPUT_FILE_PATH;
    if args.len() > 1 {
        input_path = &args[1];
    }
    let start = Instant::now();
    run(input_path, OUTPUT_FILE_PATH);
    let elapsed = start.elapsed();
    println!("Total Elapsed: {:.2?}", elapsed);
}
