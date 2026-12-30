#![no_main]

//! The scanner of the output (subphase 8.7, ADR 0058): read in parts of any
//! size, it has to find the same OSCs of the shell integration as vte,
//! which reads them for the screen.

use libfuzzer_sys::fuzz_target;
use meiga_core::term::{Agreement, agrees_with_vte};
use meiga_fuzz::{Input, run};

fuzz_target!(|data: &[u8]| {
    run(data, |data| {
        let mut input = Input(data);
        // The first byte says how many sizes of parts follow, of a byte
        // each; the rest is the output.
        let count = input.byte().map_or(0, |count| usize::from(count % 8));
        let sizes: Vec<usize> = input
            .bytes(count)
            .iter()
            .copied()
            .map(usize::from)
            .collect();
        if let Agreement::Differs { scanner, vte } = agrees_with_vte(input.rest(), &sizes) {
            panic!("the scanner found {scanner:?}, and vte {vte:?}");
        }
    });
});
