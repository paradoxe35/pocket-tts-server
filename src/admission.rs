//! Who generates now and who waits: at most `limit` generations run, the others wait in a
//! bounded FIFO queue. The limit starts at `MAX_PARALLEL` and adapts: it goes down when the
//! running generations fall towards real time (the CPU is saturated, by us or by the host), and
//! back up when they are fast again. No generation starts while free memory is under the guard.
//! Running generations are never stopped.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::oneshot;

/// Below this real-time factor, a stream risks stalling: stop adding work.
const SLOW_RTF: f64 = 1.3;
/// Above this one, there is room for one more generation.
const FAST_RTF: f64 = 2.0;

pub struct Admission {
    state: Mutex<State>,
    max_parallel: usize,
    max_queue: usize,
    memory_guard_mb: u64,
    free_memory: Box<dyn Fn() -> Option<u64> + Send + Sync>,
}

struct State {
    active: usize,
    limit: usize,
    waiters: VecDeque<oneshot::Sender<()>>,
    /// Smoothed real-time factor of finished generations.
    rtf: Option<f64>,
    /// Smoothed duration of a generation, for `Retry-After`.
    job_seconds: f64,
    last_change: Instant,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Rejected {
    QueueFull,
    Timeout,
}

pub struct Permit {
    admission: Arc<Admission>,
}

impl Drop for Permit {
    fn drop(&mut self) {
        let mut state = self.admission.lock();
        state.active -= 1;
        self.admission.dispatch(&mut state);
    }
}

impl Admission {
    pub fn new(max_parallel: usize, max_queue: usize, memory_guard_mb: u64) -> Arc<Self> {
        Self::with_memory_probe(
            max_parallel,
            max_queue,
            memory_guard_mb,
            Box::new(crate::resources::available_memory_mb),
        )
    }

    pub fn with_memory_probe(
        max_parallel: usize,
        max_queue: usize,
        memory_guard_mb: u64,
        free_memory: Box<dyn Fn() -> Option<u64> + Send + Sync>,
    ) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(State {
                active: 0,
                limit: max_parallel.max(1),
                waiters: VecDeque::new(),
                rtf: None,
                job_seconds: 5.0,
                last_change: Instant::now(),
            }),
            max_parallel: max_parallel.max(1),
            max_queue,
            memory_guard_mb,
            free_memory,
        })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn memory_ok(&self) -> bool {
        self.memory_guard_mb == 0
            || (self.free_memory)().is_none_or(|free| free >= self.memory_guard_mb)
    }

    /// Starts waiters while there is room, oldest first.
    fn dispatch(&self, state: &mut State) {
        while state.active < state.limit && !state.waiters.is_empty() {
            if !self.memory_ok() {
                return;
            }
            let waiter = state.waiters.pop_front().unwrap();
            // A waiter that gave up (timeout, client gone) has dropped its receiver.
            if waiter.send(()).is_ok() {
                state.active += 1;
            }
        }
    }

    pub async fn acquire(self: &Arc<Self>, timeout: Duration) -> Result<Permit, Rejected> {
        let receiver = {
            let mut state = self.lock();
            state.waiters.retain(|w| !w.is_closed());
            if state.active < state.limit && state.waiters.is_empty() && self.memory_ok() {
                state.active += 1;
                return Ok(Permit {
                    admission: self.clone(),
                });
            }
            if state.waiters.len() >= self.max_queue {
                return Err(Rejected::QueueFull);
            }
            let (sender, receiver) = oneshot::channel();
            state.waiters.push_back(sender);
            receiver
        };
        let mut receiver = receiver;
        match tokio::time::timeout(timeout, &mut receiver).await {
            Ok(Ok(())) => Ok(Permit {
                admission: self.clone(),
            }),
            _ => {
                receiver.close();
                // Granted just as the wait ended: the slot is ours, so take it.
                if receiver.try_recv().is_ok() {
                    return Ok(Permit {
                        admission: self.clone(),
                    });
                }
                self.lock().waiters.retain(|w| !w.is_closed());
                Err(Rejected::Timeout)
            }
        }
    }

    /// Records how fast a finished generation ran, and adapts the limit to it.
    pub fn observe(&self, rtf: f64, seconds: f64) {
        if !rtf.is_finite() || seconds < 0.3 {
            return;
        }
        let mut state = self.lock();
        state.job_seconds = 0.8 * state.job_seconds + 0.2 * seconds;
        let smoothed = state.rtf.map_or(rtf, |r| 0.7 * r + 0.3 * rtf);
        state.rtf = Some(smoothed);
        if state.last_change.elapsed() < Duration::from_secs(2) {
            return;
        }
        if smoothed < SLOW_RTF && state.limit > 1 {
            state.limit -= 1;
            state.last_change = Instant::now();
            log::warn!(
                "generations run at {smoothed:.2}x real time: running at most {} at once",
                state.limit
            );
        } else if smoothed > FAST_RTF && state.limit < self.max_parallel {
            state.limit += 1;
            state.last_change = Instant::now();
            log::info!(
                "generations are fast again ({smoothed:.2}x): running up to {} at once",
                state.limit
            );
            self.dispatch(&mut state);
        }
    }

    /// Lowers the ceiling, as the startup self-benchmark does on a slow machine.
    pub fn cap(&self, max_parallel: usize) {
        let mut state = self.lock();
        state.limit = state.limit.min(max_parallel.max(1));
    }

    /// Called periodically: lets waiters in once memory is back.
    pub fn tick(&self) {
        let mut state = self.lock();
        state.waiters.retain(|w| !w.is_closed());
        self.dispatch(&mut state);
    }

    pub fn snapshot(&self) -> Snapshot {
        let state = self.lock();
        Snapshot {
            active: state.active,
            queued: state.waiters.iter().filter(|w| !w.is_closed()).count(),
            limit: state.limit,
            max_parallel: self.max_parallel,
            max_queue: self.max_queue,
            rtf: state.rtf,
        }
    }

    /// Seconds a client could wait before retrying.
    pub fn retry_after(&self) -> u64 {
        let state = self.lock();
        let rounds = (state.waiters.len() as f64 / state.limit as f64)
            .ceil()
            .max(1.0);
        (rounds * state.job_seconds).ceil().clamp(1.0, 60.0) as u64
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Snapshot {
    pub active: usize,
    pub queued: usize,
    pub limit: usize,
    pub max_parallel: usize,
    pub max_queue: usize,
    pub rtf: Option<f64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn admission(parallel: usize, queue: usize) -> Arc<Admission> {
        Admission::with_memory_probe(parallel, queue, 0, Box::new(|| None))
    }

    #[tokio::test]
    async fn runs_up_to_the_limit_then_queues_in_order() {
        let a = admission(2, 10);
        let p1 = a.acquire(Duration::from_secs(1)).await.unwrap();
        let _p2 = a.acquire(Duration::from_secs(1)).await.unwrap();
        assert_eq!(a.snapshot().active, 2);
        let order = Arc::new(Mutex::new(Vec::new()));
        let mut handles = Vec::new();
        for i in 0..3 {
            let a = a.clone();
            let order = order.clone();
            handles.push(tokio::spawn(async move {
                let permit = a.acquire(Duration::from_secs(5)).await.unwrap();
                order.lock().unwrap().push(i);
                tokio::time::sleep(Duration::from_millis(20)).await;
                drop(permit);
            }));
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(a.snapshot().queued, 3);
        drop(p1);
        for h in handles {
            h.await.unwrap();
        }
        assert_eq!(*order.lock().unwrap(), vec![0, 1, 2]);
    }

    #[tokio::test]
    async fn a_full_queue_rejects_at_once() {
        let a = admission(1, 1);
        let _running = a.acquire(Duration::from_secs(1)).await.unwrap();
        let waiting = {
            let a = a.clone();
            tokio::spawn(async move { a.acquire(Duration::from_millis(300)).await.map(|_| ()) })
        };
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert_eq!(
            a.acquire(Duration::from_secs(1)).await.err(),
            Some(Rejected::QueueFull)
        );
        assert_eq!(waiting.await.unwrap(), Err(Rejected::Timeout));
        assert_eq!(a.snapshot().queued, 0);
        assert!(a.retry_after() >= 1);
    }

    #[tokio::test]
    async fn waiters_that_leave_do_not_hold_a_slot() {
        let a = admission(1, 5);
        let running = a.acquire(Duration::from_secs(1)).await.unwrap();
        let gone = {
            let a = a.clone();
            tokio::spawn(async move { a.acquire(Duration::from_secs(10)).await.map(|_| ()) })
        };
        tokio::time::sleep(Duration::from_millis(20)).await;
        gone.abort();
        tokio::time::sleep(Duration::from_millis(20)).await;
        drop(running);
        assert_eq!(a.snapshot().active, 0);
        let _again = a.acquire(Duration::from_millis(100)).await.unwrap();
    }

    #[tokio::test]
    async fn the_memory_guard_holds_new_work() {
        let free = Arc::new(AtomicU64::new(10));
        let probe = free.clone();
        let a = Admission::with_memory_probe(
            2,
            5,
            100,
            Box::new(move || Some(probe.load(Ordering::Relaxed))),
        );
        let waiting = {
            let a = a.clone();
            tokio::spawn(async move { a.acquire(Duration::from_secs(5)).await.map(|_| ()) })
        };
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(a.snapshot().active, 0);
        free.store(1000, Ordering::Relaxed);
        a.tick();
        assert!(waiting.await.unwrap().is_ok());
    }

    #[test]
    fn slow_generations_lower_the_limit_and_fast_ones_raise_it() {
        let a = admission(4, 5);
        a.lock().last_change = Instant::now() - Duration::from_secs(10);
        a.observe(1.0, 5.0);
        assert_eq!(a.snapshot().limit, 3);
        a.observe(1.0, 5.0);
        assert_eq!(a.snapshot().limit, 3, "changes are spaced out");
        a.lock().last_change = Instant::now() - Duration::from_secs(10);
        for _ in 0..10 {
            a.observe(5.0, 5.0);
        }
        a.lock().last_change = Instant::now() - Duration::from_secs(10);
        a.observe(5.0, 5.0);
        assert_eq!(a.snapshot().limit, 4);
        a.cap(2);
        assert_eq!(a.snapshot().limit, 2);
    }
}
