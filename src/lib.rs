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

const DEFAULT_CHUNK_SIZE: usize = 1usize << 18;

fn get_chunks(mmap: &Mmap, chunk_sz: usize) -> Vec<(usize, usize)> {
    let mut chunks = Vec::with_capacity(mmap.len() / chunk_sz);
    let mut start = 0;
    let iter = mmap.chunks_exact(chunk_sz);
    let remainder = iter.remainder();
    for (i, chunk) in iter.enumerate() {
        if i > 0 {
            let cr = chunk.iter().position(|&ch| ch == b'\n').unwrap();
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
    let sep = memchr(b';', &data[*offset + 1..]).unwrap();
    let country = unsafe { str::from_utf8_unchecked(&data[*offset..*offset + 1 + sep]) };
    *offset += 1 + sep + 1;

    // Parse temperature
    let mut temp = 0 as i64;
    let mut sign = 1 as i64;
    while data[*offset] != b'\n' {
        if data[*offset] == b'.' {
            *offset += 1;
            continue;
        }

        if data[*offset] == b'-' {
            sign = -1;
        } else {
            let digit = data[*offset] - b'0';
            temp = temp * 10 + digit as i64;
        }
        *offset += 1;
    }
    *offset += 1;
    temp *= sign;

    map.record(country, Tenths(temp));
}

pub fn run(input_file_path: &str, output_file_path: &str) {
    let instant = Instant::now();

    let path = Path::new(input_file_path);
    let file = File::open(path).unwrap();
    let mmap = unsafe { MmapOptions::new().map(&file) }.unwrap();

    let chunks = get_chunks(&mmap, DEFAULT_CHUNK_SIZE);
    let mmap_arc = Arc::new(mmap);
    let (tx, rx) = mpsc::channel();

    let cpus = std::thread::available_parallelism().unwrap().get();
    let tp = Pool::new(cpus);

    println!("Elapsed before pool: {:.2?}", instant.elapsed());

    for chunk in chunks {
        let ttx = tx.clone();
        let thread_mmap_arc = mmap_arc.clone();
        tp.add_job(Box::new(move || {
            let mut map = CountryStatMap::new();
            let (start, end) = chunk;
            let data = &thread_mmap_arc[start..=end];

            let mut offset = 0;
            while data[offset..].len() > 0 {
                parse_line(&mut map, data, &mut offset);
            }

            ttx.send(map).unwrap();
        }));
    }
    drop(tx);

    let partials: Vec<CountryStatMap> = rx.iter().collect();
    println!(
        "Elapsed after parse (workers done): {:.2?}",
        instant.elapsed()
    );

    let mut agg_map = CountryStatMap::new();
    for m in partials {
        agg_map |= m;
    }
    println!("Elapsed after merge: {:.2?}", instant.elapsed());

    let mut entries: Vec<_> = agg_map.map.iter().collect();
    entries.sort_by_key(|(k, _)| *k);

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
        write!(writer, "{}={}", country, stats).unwrap();
    }
    write!(writer, "}}").unwrap();

    writer.flush().unwrap();
}
