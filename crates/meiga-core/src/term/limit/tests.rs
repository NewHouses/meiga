use proptest::prelude::*;

use super::reference::check_limit;
use super::*;

/// What `vte` gets of `parts`, read one after the other with the limit
/// `max`, and what still waits.
fn through(max: usize, parts: &[&[u8]]) -> Vec<u8> {
    let mut intake = Intake::with_max(max);
    let mut all = Vec::new();
    for part in parts {
        all.extend_from_slice(intake.take(part, None).0);
    }
    all.extend_from_slice(intake.waiting());
    all
}

#[test]
fn an_osc_up_to_the_limit_reaches_vte_whole() {
    let output = b"a\x1b]0;123456\x07b\x1b]2;abcdef\x1b\\c";
    assert_eq!(through(8, &[output]), output);
}

#[test]
fn the_bytes_beyond_the_limit_do_not_reach_vte_and_a_bang_goes_before_its_end() {
    assert_eq!(
        through(8, &[b"a\x1b]52;c;YWJjZGVm\x07b"]),
        b"a\x1b]52;c;YWJ!\x07b"
    );
    // Whatever ends it.
    for end in [&b"\x1b\\"[..], b"\x18", b"\x1a", b"\x1b[0m"] {
        let output = [&b"\x1b]0;123456789"[..], end].concat();
        assert_eq!(
            through(8, &[&output]),
            [&b"\x1b]0;123456!"[..], end].concat()
        );
    }
}

#[test]
fn it_follows_an_osc_split_between_reads() {
    let expected = b"\x1b]0;123456!\x07x".to_vec();
    assert_eq!(
        through(8, &[b"\x1b", b"]0;1", b"2345", b"", b"6789", b"abc\x07x"]),
        expected
    );
    // A read that the cut OSC fills whole, and one that starts with its
    // end.
    assert_eq!(through(8, &[b"\x1b]0;123456", b"789", b"\x07x"]), expected);
}

#[test]
fn an_osc_after_bytes_that_do_not_end_the_escape_is_cut_too() {
    for between in [&b"\0"[..], b"\x07", b"\n\r", b"\x7f", b"\x80\xff", b"\x1b"] {
        let output = [&b"\x1b"[..], between, b"]0;123456789\x07"].concat();
        let expected = [&b"\x1b"[..], between, b"]0;123456!\x07"].concat();
        assert_eq!(through(8, &[&output]), expected, "{between:?}");
        // Also split there.
        assert_eq!(
            through(8, &[b"\x1b", between, &output[1 + between.len()..]]),
            expected
        );
    }
}

#[test]
fn only_an_osc_is_cut() {
    // CAN and SUB end the escape; the other sequences, as the text, can be
    // as long as they are.
    let long = "9".repeat(20);
    for output in [
        format!("\x1b\x18]0;{long}\x07"),
        format!("\x1b\x1a]0;{long}\x07"),
        format!("\x1b[{long}m"),
        format!("\x1bP{long}\x1b\\"),
        format!("\x1b_{long}\x1b\\"),
        format!("x]0;{long}\x07"),
        long.clone(),
    ] {
        assert_eq!(
            through(8, &[output.as_bytes()]),
            output.as_bytes(),
            "{output:?}"
        );
    }
}

#[test]
fn an_osc_that_does_not_end_does_not_reach_vte_beyond_the_limit() {
    let mut limit = OscLimit::with_max(8);
    let mut cuts = Vec::new();
    limit.cut(b"\x1b]0;12345", &mut cuts);
    assert_eq!(cuts, []);
    limit.cut(b"6789", &mut cuts);
    assert_eq!(
        cuts,
        [Patch {
            start: 1,
            end: 4,
            with: b""
        }]
    );
    for _ in 0..3 {
        limit.cut(b"abcd", &mut cuts);
        assert_eq!(
            cuts,
            [Patch {
                start: 0,
                end: 4,
                with: b""
            }]
        );
    }
    // Its end: the `!` and what follows reach vte.
    limit.cut(b"\x07\x1b]0;x\x07", &mut cuts);
    assert_eq!(
        cuts,
        [Patch {
            start: 0,
            end: 0,
            with: b"!"
        }]
    );
}

#[test]
fn a_read_longer_than_the_limit_has_each_osc_cut() {
    let output = b"\x1b]0;123456789\x07ab\x1b]0;12\x07\x1b]2;abcdefghij\x1b\\";
    assert_eq!(
        through(8, &[output]),
        b"\x1b]0;123456!\x07ab\x1b]0;12\x07\x1b]2;abcdef!\x1b\\"
    );
}

#[test]
fn where_a_byte_is_in_what_vte_gets() {
    let patches = [
        Patch {
            start: 2,
            end: 5,
            with: b"!",
        },
        Patch {
            start: 9,
            end: 12,
            with: b"",
        },
        // A question, which vte gets twice.
        Patch {
            start: 20,
            end: 20,
            with: PASSED_ON,
        },
    ];
    assert_eq!(kept_at(&patches, 0), 0);
    // The `!` goes before the end of the OSC, at 5.
    assert_eq!(kept_at(&patches, 5), 3);
    assert_eq!(kept_at(&patches, 8), 6);
    assert_eq!(kept_at(&patches, 12), 7);
    assert_eq!(kept_at(&patches, 19), 14);
    assert_eq!(kept_at(&patches, 20), 21);
}

#[test]
fn the_end_of_a_character_that_a_read_leaves_incomplete_waits_for_the_next() {
    let mut intake = Intake::with_max(8);
    assert_eq!(intake.take(b"a\xc3", None).0, b"a");
    // Where the OSC ends moves with it.
    assert_eq!(
        intake.take(b"\xa9\x1b\xc3\x87]0;t\x07", Some(8)),
        (&b"\xc3\xa9\x1b\xc3\x87]0;t\x07"[..], Some(9))
    );
    // Until its last byte.
    assert_eq!(intake.take(b"\xf0\x9f", None).0, b"");
    assert_eq!(intake.take(b"\x98", None).0, b"");
    assert_eq!(intake.take(b"\x80x", None).0, "😀x".as_bytes());
    // One that cannot be a character does not wait.
    assert_eq!(intake.take(b"\xc3", None).0, b"");
    assert_eq!(intake.take(b"A\xff", None).0, b"\xc3A\xff");
    assert_eq!(intake.waiting(), b"");
}

#[test]
fn vte_reads_in_parts_as_at_once() {
    // In vte 0.15, the end of é in the next read dropped the ESC: the OSC
    // went to the screen, and the limit cut it (found in the review).
    let osc = [&b"\xc3\xa9\x1b\xc3\x87]0;"[..], &[b'y'; 20], b"\x07"].concat();
    assert_eq!(check_limit(&osc, &[1, 64], 8), Ok(()));
    // And the space of "á é".
    assert_eq!(check_limit("á é".as_bytes(), &[1, 64], 8), Ok(()));
}

#[test]
fn the_question_of_the_scheme_also_reaches_vte_as_it_passes_it_on() {
    assert_eq!(
        through(8, &[b"a\x1b[?996nb\x1b[?996n\x1b[?996n\x1b[c"]),
        b"a\x1b[?996n\x1b[996nb\x1b[?996n\x1b[996n\x1b[?996n\x1b[996n\x1b[c"
    );
    // Not what is like it.
    for other in [
        &b"\x1b[996n"[..],
        b"\x1b[?997n",
        b"\x1b[?9966n",
        b"\x1b[?996h",
        b"[?996n",
        b"\x1b]?996n\x07",
        b"?",
    ] {
        assert_eq!(through(8, &[other]), other, "{other:?}");
    }
}

#[test]
fn a_question_of_the_scheme_split_between_reads_is_one_too() {
    let output = b"ab\x1b[?996ncd";
    let expected = b"ab\x1b[?996n\x1b[996ncd";
    for first in 0..=output.len() {
        for second in first..=output.len() {
            let parts = [&output[..first], &output[first..second], &output[second..]];
            assert_eq!(through(8, &parts), expected, "{parts:?}");
        }
    }
    let bytes: Vec<&[u8]> = output.chunks(1).collect();
    assert_eq!(through(8, &bytes), expected);
    // One that the next read does not go on with, and another one that the
    // same read starts.
    for (parts, expected) in [
        (
            [&b"\x1b[?99"[..], b"7n\x1b[?996n"],
            &b"\x1b[?997n\x1b[?996n\x1b[996n"[..],
        ),
        ([b"\x1b[?99", b"\x1b[?996n"], b"\x1b[?99\x1b[?996n\x1b[996n"),
        (
            [b"\x1b[?99", b"6n\x1b[?996n"],
            b"\x1b[?996n\x1b[996n\x1b[?996n\x1b[996n",
        ),
    ] {
        assert_eq!(through(8, &parts), expected, "{parts:?}");
    }
}

#[test]
fn a_question_of_the_scheme_after_many_marks_is_found_too() {
    for marks in [OTHER_MARKS - 1, OTHER_MARKS, OTHER_MARKS + 1] {
        let others = "?".repeat(marks);
        let output = format!("\x1b[?996n{others}\x1b[?996n{others}\x1b[?996n");
        let twice = "\x1b[?996n\x1b[996n";
        assert_eq!(
            through(8, &[output.as_bytes()]),
            format!("{twice}{others}{twice}{others}{twice}").as_bytes(),
            "{marks}"
        );
    }
}

#[test]
fn a_question_of_the_scheme_goes_in_its_place_among_the_oscs_that_are_cut() {
    assert_eq!(
        through(
            8,
            &[b"\x1b]0;123456789\x1b[?996n\x1b]0;123456789\x07\x1b[?996n\x1b]0;123456789"]
        ),
        b"\x1b]0;123456!\x1b[?996n\x1b[996n\x1b]0;123456!\x07\x1b[?996n\x1b[996n\x1b]0;123456"
    );
    // And where the OSC of a mark ends moves with it.
    let output = b"\x1b[?996n\x1b]133;B\x07$ ";
    let mut intake = Intake::with_max(8);
    let (input, at) = intake.take(output, Some(14));
    assert_eq!(input, b"\x1b[?996n\x1b[996n\x1b]133;B\x07$ ");
    assert_eq!(at, Some(20));
    assert_eq!(&input[20..], b"\x07$ ");
}

/// Pieces of output: OSCs, their starts, their ends and what does not end
/// the escape, the other sequences, the question of the scheme and its
/// pieces, text, characters of UTF-8 and their pieces, and any byte.
fn part() -> impl Strategy<Value = Vec<u8>> {
    let pieces: &[&[u8]] = &[
        b"\x1b",
        b"\x1b]",
        b"]",
        b"\x1b]0;",
        b"\x1b]52;c;",
        b"\x1b]8;;",
        b"\x07",
        b"\x18",
        b"\x1a",
        b"\x1b\\",
        b"\x1b[",
        b"\x1b[?996n",
        b"\x1b[?99",
        b"6n",
        b"?",
        b"\x1bP",
        b"\x00",
        b"\x7f",
        b"\x80",
        b";",
        b"\r\n",
        // á, 中 and 😀, whole and in pieces.
        b"\xc3\xa1",
        b"\xe4\xb8\xad",
        b"\xf0\x9f\x98\x80",
        b"\xc3",
        b"\xe4\xb8",
        b"\xa9",
    ];
    prop_oneof![
        3 => prop::sample::select(pieces).prop_map(<[u8]>::to_vec),
        2 => "[a-z0-9]{0,24}".prop_map(String::into_bytes),
        2 => any::<u8>().prop_map(|byte| vec![byte]),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    /// What the parser reads is what a model that reads the output byte by
    /// byte gives, however the output is split; vte reads it in those parts
    /// as at once; and it reads no OSC longer than the limit.
    #[test]
    fn it_agrees_with_the_model_and_with_vte(
        parts in prop::collection::vec(part(), 0..40),
        sizes in prop::collection::vec(1usize..48, 1..16),
        max in 1usize..32,
    ) {
        let output = parts.concat();
        prop_assert_eq!(check_limit(&output, &sizes, max), Ok(()));
    }
}
