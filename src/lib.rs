use crate::map::CountryStatMap;
use crate::tenths::Tenths;
use std::fs::File;
use std::io::{self, BufRead, Write};
use std::path::Path;

mod map;
mod tenths;

pub fn run(input_file_path: &str, output_file_path: &str) {
    let mut map = CountryStatMap::new();

    let path = Path::new(input_file_path);
    let file = File::open(path).unwrap();
    let mut reader = io::BufReader::new(&file);

    let mut buff = String::new();
    while reader.read_line(&mut buff).unwrap() > 0 {
        let seperator = buff.find(';').unwrap();
        let country = &buff[..seperator];
        let temp = Tenths::from_string(&buff[(seperator + 1)..(buff.len() - 1)]);
        map.record(country, temp);

        buff.clear();
    }

    let out_file = File::options()
        .write(true)
        .create(true)
        .truncate(true)
        .open(output_file_path)
        .unwrap();
    let mut writer = io::BufWriter::new(out_file);

    write!(writer, "{}", map).unwrap();
    writer.flush().unwrap();
}
