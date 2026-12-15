//! A lock that one process of the session of the user holds at a time, by
//! its name: since subphase 7.2, the window of meiga that restores the saved
//! session, and the only one that saves it (ADR 0050). Another meiga that
//! starts meanwhile, with the same `session.toml`, finds it taken.
//!
//! It is a named mutex of Windows, in the namespace of the session of the
//! user (`Local\`), which the thread that takes it owns: Windows releases it
//! if the process ends without releasing it, as an abandoned mutex, which the
//! next one takes.

use std::ptr;

use windows_sys::Win32::Foundation::{
    CloseHandle, HANDLE, WAIT_ABANDONED, WAIT_FAILED, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject};

use crate::{Error, wide};

/// A lock that this thread holds, until it is dropped. It belongs to the
/// thread that took it, which has to drop it.
#[derive(Debug)]
pub struct Lock(HANDLE);

impl Lock {
    /// Takes the lock `name`, which can have no backslash, if no other
    /// thread holds it: `None` if one does. One that a thread or a process
    /// left without releasing it is taken.
    pub fn take(name: &str) -> Result<Option<Self>, Error> {
        let name = wide(&format!(r"Local\{name}"));
        // SAFETY: the name is null-terminated and outlives the call; without
        // security attributes, the handle is not inherited. A mutex that
        // exists already is opened, and this thread does not own it yet.
        let handle = unsafe { CreateMutexW(ptr::null(), 0, name.as_ptr()) };
        if handle.is_null() {
            return Err(Error::last("CreateMutexW"));
        }
        // SAFETY: `handle` is the mutex that was just opened; a timeout of 0
        // does not wait.
        let taken = match unsafe { WaitForSingleObject(handle, 0) } {
            WAIT_OBJECT_0 | WAIT_ABANDONED => return Ok(Some(Self(handle))),
            // Another thread holds it.
            WAIT_TIMEOUT => Ok(None),
            WAIT_FAILED => Err(Error::last("WaitForSingleObject")),
            other => Err(Error::new(
                "WaitForSingleObject",
                std::io::Error::other(format!("unexpected result {other:#x}")),
            )),
        };
        // SAFETY: `handle` is valid, and closed once; this thread does not
        // own the mutex, which stays with the thread that holds it.
        unsafe { CloseHandle(handle) };
        taken
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        // SAFETY: this thread owns the mutex, which it took, and the handle
        // is valid until it is closed here, once.
        unsafe {
            ReleaseMutex(self.0);
            CloseHandle(self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::thread;

    use super::*;

    /// A name that no other test, and no other process, uses.
    fn name(what: &str) -> String {
        format!("meiga-test-lock-{what}-{}", std::process::id())
    }

    /// Whether another thread can take the lock `name` now.
    fn free_elsewhere(name: &str) -> bool {
        let name = name.to_owned();
        thread::spawn(move || Lock::take(&name).unwrap().is_some())
            .join()
            .unwrap()
    }

    #[test]
    fn only_one_thread_holds_a_lock_at_a_time() {
        let name = name("one");
        let lock = Lock::take(&name).unwrap().expect("the lock is free");
        assert!(!free_elsewhere(&name), "another thread took a held lock");
        drop(lock);
        assert!(free_elsewhere(&name), "the lock stayed taken");
        // Another name is another lock.
        let _held = Lock::take(&name).unwrap().unwrap();
        assert!(free_elsewhere(&self::name("other")));
    }

    #[test]
    fn a_lock_that_its_thread_left_without_releasing_it_is_taken() {
        let name = name("left");
        let (sender, receiver) = mpsc::channel();
        let owner = {
            let name = name.clone();
            thread::spawn(move || {
                let lock = Lock::take(&name).unwrap().expect("the lock is free");
                // The thread ends without releasing it: Windows abandons it.
                std::mem::forget(lock);
                sender.send(()).unwrap();
            })
        };
        receiver.recv().unwrap();
        owner.join().unwrap();
        assert!(free_elsewhere(&name), "an abandoned lock stayed taken");
    }
}
