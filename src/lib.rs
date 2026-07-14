use crate::map::CountryStatMap;
use crate::pool::Pool;
use crate::tenths::Tenths;
use memchr::memchr;
use memmap2::{Mmap, MmapOptions};
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Instant;

mod map;
mod pool;
mod tenths;

const DEFAULT_CHUNK_SIZE: usize = 1usize << 25;

fn get_chunks(mmap: &Mmap, chunk_sz: usize) -> Vec<(usize, usize)> {
    let mut chunks = Vec::with_capacity(mmap.len() / chunk_sz);
    let mut start = 0;
    let iter = mmap.chunks_exact(chunk_sz);
    let remainder = iter.remainder();
    for (i, chunk) in iter.enumerate() {
        if i > 0 {
            let cr = memchr(b'\n', chunk).unwrap();
            let end = i * chunk_sz + cr;
            chunks.push((start, end));
            start = end + 1;
        }
    }
    if remainder.len() > 0 {
        chunks.push((start, mmap.len() - 1)); // handle remainder
    }
    chunks
}

fn parse_line(map: &mut CountryStatMap, data: &[u8], offset: &mut usize) {
    // Parse country
    let mut sep = *offset + 1;
    while data[sep] != b';' {
        sep += 1;
    }
    let country = &data[*offset..sep];
    *offset = sep + 1;

    // Parse temperature
    let mut temp = 0 as i64;

    // Parse number
    while data[*offset] != b'\n' {
        temp = temp * 10 + (data[*offset] as i64 - b'0' as i64);
        *offset += 1;
    }
    *offset += 1;

    // adjust for the negative sign
    let neg: bool = temp < -20_000 || temp < -2_000;
    temp += (temp < -20_000) as i64 * 30_000;
    temp += (temp < -2_000) as i64 * 3_000;

    // adjust for the decimal point that we added
    temp -= (b'.' as i64 - b'0' as i64) * 10;
    let decimal = temp % 10;
    temp /= 100;
    temp = temp * 10 + decimal;

    map.record(country, Tenths((neg as i64 * -10 + 5) / 5 * temp));
}

pub fn run(input_file_path: &str, output_file_path: &str) {
    let instant = Instant::now();

    let path = Path::new(input_file_path);
    let file = File::open(path).unwrap();
    let mmap = unsafe { MmapOptions::new().map(&file) }.unwrap();

    let chunks = get_chunks(&mmap, DEFAULT_CHUNK_SIZE);
    let mmap_arc = Arc::new(mmap);
    let (tx, rx) = mpsc::channel();

    println!("Elapsed before pool: {:.2?}", instant.elapsed());

    let mut jobs: Vec<Box<dyn Fn() + Send>> = Vec::new();
    for chunk in chunks {
        let ttx = tx.clone();
        let thread_mmap_arc = mmap_arc.clone();
        let job = move || {
            let mut map = CountryStatMap::new();
            let (start, end) = chunk;
            let data = &thread_mmap_arc[start..=end];

            let mut offset = 0;
            while data[offset..].len() > 0 {
                parse_line(&mut map, data, &mut offset);
            }
            ttx.send(map).unwrap();
        };
        jobs.push(Box::new(job));
    }
    let cpus = std::thread::available_parallelism().unwrap().get();
    let _tp = Pool::start(cpus, jobs);
    drop(tx);

    let mut agg_map = CountryStatMap::new();
    for m in rx.iter() {
        agg_map |= m;
    }
    println!("Elapsed after map and reduce: {:.2?}", instant.elapsed());

    let mut entries: Vec<_> = agg_map.map.iter().collect();
    entries.sort_by_key(|(k, _)| *k);

    println!("Elapsed after sort: {:.2?}", instant.elapsed());

    let out_file = File::options()
        .write(true)
        .create(true)
        .truncate(true)
        .open(output_file_path)
        .unwrap();
    let mut writer = io::BufWriter::new(out_file);

    write!(writer, "{{").unwrap();
    for (i, (country, stats)) in entries.iter().enumerate() {
        if i > 0 {
            write!(writer, ", ").unwrap();
        }
        let country_str = unsafe { str::from_utf8_unchecked(*country) };
        write!(writer, "{}={}", country_str, stats).unwrap();
    }
    write!(writer, "}}").unwrap();

    writer.flush().unwrap();
}
