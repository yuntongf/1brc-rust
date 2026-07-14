use crate::map::CountryStatMap;
use crate::pool::Pool;
use crate::tenths::Tenths;
use memchr::memchr;
use memmap2::{Mmap, MmapOptions};
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;
use std::str;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Instant;

mod map;
mod pool;
mod tenths;

const MAX_CHUNK_SIZE: usize = 1usize << 25;
const MIN_CHUNK_SIZE: usize = 1usize << 20;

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

// #[inline(never)]
fn parse_line<'a>(data: &'a [u8], offset: &mut usize) -> (&'a [u8], Tenths) {
    let ptr = data.as_ptr();
    let mut pos = *offset;

    // Parse country
    let sep = memchr(b';', &data[pos..]).unwrap();
    let country = &data[pos..pos + sep];
    pos += sep + 1;

    let negative = unsafe { *ptr.add(pos) } == b'-';
    pos += negative as usize;

    let tens = unsafe { *ptr.add(pos) } - b'0';

    let temp = if unsafe { *ptr.add(pos + 1) } == b'.' {
        // d.d\n
        let tenths = tens as i64 * 10 + (unsafe { *ptr.add(pos + 2) } - b'0') as i64;
        pos += 4;
        tenths
    } else {
        // dd.d\n
        let tenths = tens as i64 * 100
            + (unsafe { *ptr.add(pos + 1) } - b'0') as i64 * 10
            + (unsafe { *ptr.add(pos + 3) } - b'0') as i64;
        pos += 5;
        tenths
    };

    let temp = if negative { -temp } else { temp };

    *offset = pos;

    (country, Tenths(temp))
}

pub fn run(input_file_path: &str, output_file_path: &str) {
    let instant = Instant::now();

    let path = Path::new(input_file_path);
    let file = File::open(path).unwrap();
    let mmap = unsafe { MmapOptions::new().map(&file) }.unwrap();

    let cpus = std::thread::available_parallelism().unwrap().get();
    let chunk_sz = (mmap.len() / cpus).clamp(MIN_CHUNK_SIZE, MAX_CHUNK_SIZE);
    let chunks = get_chunks(&mmap, chunk_sz);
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
            while offset < data.len() {
                let (country, temp) = parse_line(data, &mut offset);
                map.record(country, temp);
            }
            ttx.send(map).unwrap();
        };
        jobs.push(Box::new(job));
        // job();
    }
    let _tp = Pool::start(cpus, jobs);
    drop(tx);

    let mut agg_map = CountryStatMap::new();
    for m in rx.iter() {
        agg_map |= m;
    }
    println!("Elapsed after map and reduce: {:.2?}", instant.elapsed());

    let mut entries: Vec<_> = agg_map.map.iter().collect();
    entries.sort_by(|(_, v1), (_, v2)| v1.name.cmp(&v2.name));

    println!("Elapsed after sort: {:.2?}", instant.elapsed());

    let out_file = File::options()
        .write(true)
        .create(true)
        .truncate(true)
        .open(output_file_path)
        .unwrap();
    let mut writer = io::BufWriter::new(out_file);

    write!(writer, "{{").unwrap();
    for (i, (_, stats)) in entries.into_iter().enumerate() {
        if i > 0 {
            write!(writer, ", ").unwrap();
        }
        write!(writer, "{}", stats).unwrap();
    }
    write!(writer, "}}").unwrap();

    writer.flush().unwrap();
}
