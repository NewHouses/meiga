//! What the fuzz targets of meiga share (subphase 8.7, ADR 0058): [`run`],
//! which keeps the input that a target tries for the panic hook, and
//! [`Input`], which takes the values of a target from its input.

use std::cell::Cell;
use std::fs;
use std::path::PathBuf;
use std::sync::Once;

thread_local! {
    /// The input that this thread tries: its start and its length.
    static TRYING: Cell<(*const u8, usize)> = const { Cell::new((std::ptr::null(), 0)) };
}

/// Runs `test` on `data`, the input of libFuzzer. On Windows, the `abort`
/// that ends the process after a panic is a `__fastfail`, which libFuzzer
/// does not catch, so it would not keep the input that broke the target:
/// the panic hook writes it to `crash-<hash>`, in the folder of the
/// artifacts that libFuzzer gets (`-artifact_prefix=`), before the hook of
/// libfuzzer-sys aborts.
pub fn run(data: &[u8], test: impl FnOnce(&[u8])) {
    static HOOK: Once = Once::new();
    HOOK.call_once(install_hook);
    TRYING.with(|trying| trying.set((data.as_ptr(), data.len())));
    test(data);
    TRYING.with(|trying| trying.set((std::ptr::null(), 0)));
}

fn install_hook() {
    let abort = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let (start, len) = TRYING.with(Cell::get);
        if !start.is_null() {
            // SAFETY: `run` set it from the slice that `test` reads, which
            // lives until `test` returns; a panic of `test` runs this hook
            // before that.
            let data = unsafe { std::slice::from_raw_parts(start, len) };
            let path = artifact_prefix().map_or_else(PathBuf::new, PathBuf::from);
            let path = PathBuf::from(format!("{}crash-{:016x}", path.display(), fnv1a(data)));
            match fs::write(&path, data) {
                Ok(()) => eprintln!("meiga-fuzz: the input is in {}", path.display()),
                Err(error) => eprintln!("meiga-fuzz: could not write {}: {error}", path.display()),
            }
        }
        abort(info);
    }));
}

/// The folder of the artifacts, with its last separator, as libFuzzer gets
/// it: `-artifact_prefix=…`.
fn artifact_prefix() -> Option<String> {
    std::env::args().find_map(|arg| arg.strip_prefix("-artifact_prefix=").map(str::to_owned))
}

/// The hash FNV-1a of 64 bits of `data`, for the name of its file.
fn fnv1a(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Takes the values of a target from the front of its input.
pub struct Input<'a>(pub &'a [u8]);

impl<'a> Input<'a> {
    /// The next byte, if there is one.
    pub fn byte(&mut self) -> Option<u8> {
        let (&byte, rest) = self.0.split_first()?;
        self.0 = rest;
        Some(byte)
    }

    /// The next `len` bytes, or the ones that are left.
    pub fn bytes(&mut self, len: usize) -> &'a [u8] {
        let (taken, rest) = self.0.split_at(len.min(self.0.len()));
        self.0 = rest;
        taken
    }

    /// The bytes that are left.
    pub fn rest(&mut self) -> &'a [u8] {
        std::mem::take(&mut self.0)
    }
}
