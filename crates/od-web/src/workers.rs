//! The threads that ask the database. Each stays for other pages, so that it can keep a
//! session with what follows from Odoo's registry (`od_invoice::warm`). The one that was
//! used last is taken first: it is the one that has it.

use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex, PoisonError};

use od_invoice::warm;
use tokio::sync::oneshot;

type Job = Box<dyn FnOnce() + Send>;

/// Those that have nothing to do.
#[derive(Clone, Default)]
pub struct Workers(Arc<Mutex<Vec<Sender<Job>>>>);

impl Workers {
    /// Do `work` on one of them, and give `turn` back when it is free again. Nobody
    /// answers when the work panics: the thread is gone with what it kept.
    pub fn run<T: Send + 'static>(
        &self,
        turn: impl Send + 'static,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> std::io::Result<oneshot::Receiver<T>> {
        let (say, said) = oneshot::channel();
        let (idle, last) = (self.clone(), self.push_out());
        let worker = match last {
            Some(worker) => worker,
            None => hired()?,
        };
        let own = worker.clone();
        let job = move || {
            let done = work();
            idle.0
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(own);
            drop(turn);
            // Whoever asked may be gone.
            let _ = say.send(done);
        };
        // One that waits is there: only a panic ends it, and then it is not among them.
        let _ = worker.send(Box::new(job));
        Ok(said)
    }

    fn push_out(&self) -> Option<Sender<Job>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).pop()
    }
}

fn hired() -> std::io::Result<Sender<Job>> {
    let (worker, jobs) = channel::<Job>();
    let thread = std::thread::Builder::new().name("odoo".into());
    thread.stack_size(warm::STACK).spawn(move || {
        warm::stays();
        for job in jobs {
            job();
        }
    })?;
    Ok(worker)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_last_one_is_taken_first_and_one_that_panics_is_gone() {
        let workers = Workers::default();
        let who = || std::thread::current().id();
        let first = workers.run((), who).unwrap().await.unwrap();
        assert_eq!(workers.run((), who).unwrap().await.unwrap(), first);
        // While it works another one does.
        let (go, wait) = channel::<()>();
        let busy = workers.run((), move || {
            wait.recv().unwrap();
            who()
        });
        let second = workers.run((), who).unwrap().await.unwrap();
        assert_ne!(second, first);
        go.send(()).unwrap();
        assert_eq!(busy.unwrap().await.unwrap(), first);
        assert_eq!(workers.run((), who).unwrap().await.unwrap(), first);
        // Its turn is given back all the same.
        let turn = Arc::new(());
        let held = Arc::clone(&turn);
        let lost = workers.run(held, || panic!("in the middle")).unwrap();
        assert!(lost.await.is_err());
        let next = workers.run((), who).unwrap().await.unwrap();
        assert_eq!(next, second);
        for _ in 0..100 {
            if Arc::strong_count(&turn) == 1 {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("the turn is still held");
    }
}
