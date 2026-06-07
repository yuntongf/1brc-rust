use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct Pool {
    workers: Vec<std::thread::JoinHandle<()>>,
    jobs_arc: Arc<Mutex<Vec<Box<dyn Fn() + Send>>>>,
    stop_arc: Arc<AtomicBool>,
    cond_arc: Arc<Condvar>,
}

impl Pool {
    pub fn new(n: usize) -> Self {
        let jobs: Vec<Box<dyn Fn() + Send>> = Vec::new();
        let jobs_mtx = Mutex::new(jobs);
        let jobs_arc = Arc::new(jobs_mtx);
        let mut workers = Vec::new();
        let stop_arc = Arc::new(AtomicBool::new(false));
        let cond_arc = Arc::new(Condvar::new());

        for _ in 0..n {
            let thread_jobs_arc = jobs_arc.clone();
            let thread_stop_arc = stop_arc.clone();
            let thread_cond_arc = cond_arc.clone();
            let worker = move || {
                loop {
                    if thread_stop_arc.load(Ordering::Acquire) {
                        break;
                    }
                    let job = {
                        let jobs = thread_jobs_arc.lock().unwrap();
                        let mut jobs = thread_cond_arc
                            .wait_while(jobs, |jobs| {
                                jobs.is_empty() && !thread_stop_arc.load(Ordering::Acquire)
                            })
                            .unwrap();
                        match jobs.pop() {
                            Some(j) => j,
                            None => break,
                        }
                    };
                    job();
                }
            };
            workers.push(std::thread::spawn(worker))
        }
        Self {
            workers,
            jobs_arc,
            stop_arc,
            cond_arc,
        }
    }

    pub fn add_job(&self, f: Box<dyn Fn() + Send>) {
        let mut jobs = self.jobs_arc.lock().unwrap();
        jobs.push(f);
        self.cond_arc.notify_one();
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        self.stop_arc.store(true, Ordering::Release);
        self.cond_arc.notify_all();
        for worker in self.workers.drain(..) {
            worker.join().unwrap();
        }
    }
}
