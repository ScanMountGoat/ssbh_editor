use std::thread::JoinHandle;

/// A wrapper for a background thread that can be checked for completion without blocking.
pub struct Task<T>(Option<JoinHandle<T>>);

impl<T> Task<T> {
    pub fn new(handle: JoinHandle<T>) -> Self {
        Self(Some(handle))
    }

    pub fn poll(&mut self) -> Option<T> {
        match self.0.take() {
            Some(handle) => {
                if handle.is_finished() {
                    Some(handle.join().unwrap())
                } else {
                    self.0 = Some(handle);
                    None
                }
            }
            // TODO: Should this be changed to store T and stay in the finished state?
            // TODO: expect users to just use the completed value instead and ignore the task?
            None => None,
        }
    }
}
