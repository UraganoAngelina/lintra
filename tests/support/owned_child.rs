//! A process the test owns: however the test ends, a panic included, the
//! process is terminated if still running and reaped (T-UR-159).
use std::{
    process::{Child, Output},
    time::{Duration, Instant},
};
pub struct Owned(pub Option<Child>);
impl Drop for Owned {
    fn drop(&mut self) {
        if let Some(child) = &mut self.0
            && !matches!(child.try_wait(), Ok(Some(_)))
        {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
impl Owned {
    /// The process has to end by itself within `limit`. Its pipes are drained
    /// only then: for a child that writes little.
    pub fn wait(mut self, limit: Duration) -> Output {
        let end = Instant::now() + limit;
        while self.0.as_mut().unwrap().try_wait().unwrap().is_none() {
            assert!(Instant::now() < end, "the CLI did not end within {limit:?}");
            std::thread::sleep(Duration::from_millis(10));
        }
        self.0.take().unwrap().wait_with_output().unwrap()
    }
}
