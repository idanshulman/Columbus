use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

use crate::pal::{IconProvider, PlatformProvider, RawImage, ThumbnailProvider};

type Job = Box<dyn FnOnce() + Send + 'static>;

struct Worker {
    _id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || {
            loop {
                let message = receiver.lock().unwrap().recv();

                match message {
                    Ok(job) => {
                        job();
                    }
                    Err(_) => {
                        // Channel closed, worker should exit
                        break;
                    }
                }
            }
        });

        Worker {
            _id: id,
            thread: Some(thread),
        }
    }
}

pub struct FsManager {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
    provider: Arc<PlatformProvider>,
}

impl FsManager {
    pub fn new(size: usize) -> FsManager {
        assert!(size > 0);

        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));

        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        let provider = Arc::new(PlatformProvider::new());

        FsManager {
            workers,
            sender: Some(sender),
            provider,
        }
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        if let Some(sender) = &self.sender {
            sender.send(job).unwrap();
        }
    }

    pub fn request_icon<F>(&self, path: PathBuf, on_complete: F)
    where
        F: FnOnce(Option<RawImage>) + Send + 'static,
    {
        let provider = Arc::clone(&self.provider);
        self.execute(move || {
            let icon = provider.get_icon(&path);
            on_complete(icon);
        });
    }

    pub fn request_thumbnail<F>(&self, path: PathBuf, size: u32, on_complete: F)
    where
        F: FnOnce(Option<RawImage>) + Send + 'static,
    {
        let provider = Arc::clone(&self.provider);
        self.execute(move || {
            let thumbnail = provider.get_thumbnail(&path, size);
            on_complete(thumbnail);
        });
    }

    pub fn provider(&self) -> Arc<PlatformProvider> {
        Arc::clone(&self.provider)
    }
}

impl Drop for FsManager {
    fn drop(&mut self) {
        drop(self.sender.take());

        for worker in &mut self.workers {
            if let Some(thread) = worker.thread.take() {
                thread.join().unwrap();
            }
        }
    }
}
