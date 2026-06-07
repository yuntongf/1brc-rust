use crate::map::CountryStatMap;
use crate::pool::Pool;
use crate::tenths::Tenths;
use memmap2::{Mmap, MmapOptions};
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc;

mod map;
mod pool;
mod tenths;

const DEFAULT_CHUNK_SIZE: usize = 1usize << 10;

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

pub fn run(input_file_path: &str, output_file_path: &str) {
    let path = Path::new(input_file_path);
    let file = File::open(path).unwrap();
    let mmap = unsafe { MmapOptions::new().map(&file) }.unwrap();

    let chunks = get_chunks(&mmap, DEFAULT_CHUNK_SIZE);
    let mmap_arc = Arc::new(mmap);
    let (tx, rx) = mpsc::channel();

    let cpus = std::thread::available_parallelism().unwrap().get();
    let mut tp = Pool::new(cpus);

    for chunk in chunks {
        let ttx = tx.clone();
        let thread_mmap_arc = mmap_arc.clone();
        tp.add_job(Box::new(move || {
            let mut map = CountryStatMap::new();

            let (start, end) = chunk;
            let data = &thread_mmap_arc[start..=end];

            for line in data.split(|&ch| ch == b'\n') {
                if line.len() == 0 {
                    continue;
                }
                let seperator = line.iter().position(|&ch| ch == b';').unwrap();
                let country = str::from_utf8(&line[..seperator]).unwrap();
                let temp_str = str::from_utf8(&line[(seperator + 1)..line.len()]).unwrap();
                let temp = Tenths::from_str(temp_str);
                map.record(&country, temp);
            }

            ttx.send(map).unwrap();
        }));
    }
    drop(tx);

    let mut agg_map = CountryStatMap::new();
    for map in rx.iter() {
        agg_map |= map;
    }

    let out_file = File::options()
        .write(true)
        .create(true)
        .truncate(true)
        .open(output_file_path)
        .unwrap();
    let mut writer = io::BufWriter::new(out_file);

    write!(writer, "{}", agg_map).unwrap();
    writer.flush().unwrap();
}
