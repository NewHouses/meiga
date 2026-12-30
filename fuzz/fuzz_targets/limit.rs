#![no_main]

//! The limit of an OSC (subphase 8.7, ADR 0058): with any limit, and read
//! in parts of any size, what the parser reads is what a model that reads
//! the output byte by byte gives; vte reads it in those parts as at once;
//! and it reads no OSC longer than the limit.

use libfuzzer_sys::fuzz_target;
use meiga_core::term::check_limit;
use meiga_fuzz::{Input, run};

fuzz_target!(|data: &[u8]| {
    run(data, |data| {
        let mut input = Input(data);
        // The first byte is the limit, from 1 to 64 bytes, so that the OSCs
        // go over it; the second says how many sizes of parts follow, of a
        // byte each; the rest is the output.
        let max = input.byte().map_or(1, |max| usize::from(max % 64) + 1);
        let count = input.byte().map_or(0, |count| usize::from(count % 8));
        let sizes: Vec<usize> = input
            .bytes(count)
            .iter()
            .copied()
            .map(usize::from)
            .collect();
        if let Err(error) = check_limit(input.rest(), &sizes, max) {
            panic!("{error}");
        }
    });
});
