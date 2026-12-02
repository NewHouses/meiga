use proptest::prelude::*;

use super::*;

fn score(query: &str, name: &str) -> Option<i32> {
    Matcher::new().score(&Query::new(query), name)
}

/// The score of `query` in `name`, and where its letters go.
fn found(query: &str, name: &str) -> Option<(i32, Vec<usize>)> {
    let mut positions = vec![usize::MAX];
    let score = Matcher::new().positions(&Query::new(query), name, &mut positions)?;
    Some((score, positions))
}

/// `name`, with the characters where the letters of `query` go in
/// brackets.
fn highlight(query: &str, name: &str) -> Option<String> {
    let (_, positions) = found(query, name)?;
    Some(
        name.char_indices()
            .map(|(at, c)| {
                if positions.contains(&at) {
                    format!("[{c}]")
                } else {
                    c.to_string()
                }
            })
            .collect(),
    )
}

#[test]
fn latin_letters_fold_to_their_base_letter_in_lower_case() {
    for (c, folded) in [
        ('A', 'a'),
        ('z', 'z'),
        ('á', 'a'),
        ('Á', 'a'),
        ('ñ', 'n'),
        ('Ñ', 'n'),
        ('ç', 'c'),
        ('ü', 'u'),
        ('ő', 'o'),
        ('ạ', 'a'),
        ('Ố', 'o'),
        ('ÿ', 'y'),
        ('Ÿ', 'y'),
        // With a stroke, a hook or a bar, which Unicode does not decompose.
        ('ø', 'o'),
        ('Ø', 'o'),
        ('ł', 'l'),
        ('Ł', 'l'),
        ('đ', 'd'),
        ('ħ', 'h'),
        ('ƒ', 'f'),
        ('ȼ', 'c'),
        ('ỿ', 'y'),
        // The dotless i, and the i with a dot.
        ('ı', 'i'),
        ('İ', 'i'),
        // A capital in the table, whose lower case is out of it, and the
        // other way round.
        ('Ɓ', 'b'),
        ('ɓ', 'b'),
        ('ⱦ', 't'),
        ('Ȿ', 's'),
        ('Ɋ', 'q'),
        // The sign of the ångström, whose lower case is `å`.
        ('\u{212b}', 'a'),
    ] {
        assert_eq!(fold(c), folded, "{c}");
    }
}

#[test]
fn each_letter_folds_as_its_lower_case() {
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let mut lower = c.to_lowercase();
        if let (Some(first), None) = (lower.next(), lower.next()) {
            assert_eq!(fold(c), fold(first), "U+{:04X}", u32::from(c));
        }
    }
}

#[test]
fn the_other_characters_only_fold_their_case() {
    for (c, folded) in [
        ('7', '7'),
        ('_', '_'),
        ('€', '€'),
        ('中', '中'),
        // Latin letters without a mark, and the digraphs, two letters.
        ('Æ', 'æ'),
        ('ß', 'ß'),
        ('Œ', 'œ'),
        ('Ð', 'ð'),
        ('Þ', 'þ'),
        ('ǅ', 'ǆ'),
        ('Ǆ', 'ǆ'),
        ('×', '×'),
        ('÷', '÷'),
        // The letters of other scripts keep their marks.
        ('Ά', 'ά'),
        ('Ω', 'ω'),
        ('Ё', 'ё'),
        ('Й', 'й'),
    ] {
        assert_eq!(fold(c), folded, "{c}");
    }
}

#[test]
fn the_tables_have_the_latin_letters_with_marks() {
    let mut letters = 0;
    for c in ('\u{c0}'..='\u{24f}').chain('\u{1e00}'..='\u{1eff}') {
        let folded = fold(c);
        if folded.is_ascii() {
            assert!(folded.is_ascii_lowercase(), "{c} {folded}");
            letters += 1;
        } else {
            assert_eq!(Some(folded), c.to_lowercase().next(), "{c}");
        }
    }
    // As many as the names of Unicode say: the 488 that it decomposes, and
    // 75 with a stroke, a hook or a bar, or dotless; and `Ɋ`, whose name is
    // of a small q, through its lower case.
    assert_eq!(letters, 564);
}

#[test]
fn marks_that_come_apart_do_not_count() {
    assert!(is_mark('\u{300}'));
    assert!(is_mark('\u{301}'));
    assert!(is_mark('\u{36f}'));
    assert!(!is_mark('\u{2ff}'));
    assert!(!is_mark('\u{370}'));
    assert!(!is_mark('a'));
    // "Canción" with its accent apart, as macOS writes it, and the filter
    // too.
    assert_eq!(
        highlight("cancion", "cancio\u{301}n.mp3").as_deref(),
        Some("[c][a][n][c][i][o]\u{301}[n].mp3")
    );
    assert_eq!(
        highlight("cancio\u{301}n", "canción.mp3").as_deref(),
        Some("[c][a][n][c][i][ó][n].mp3")
    );
    assert!(Query::new("\u{301}").is_empty());
}

#[test]
fn a_query_folds_its_letters() {
    assert_eq!(Query::new("Canción"), Query::new("cancion"));
    assert_eq!(Query::new("CANCIO\u{301}N"), Query::new("cancion"));
    assert!(Query::new("").is_empty());
    assert!(!Query::new(" ").is_empty());
}

#[test]
fn a_name_matches_with_the_letters_of_the_filter_in_order() {
    assert!(Query::new("cnc").matches("canción.mp3"));
    assert!(!Query::new("ncc").matches("canción.mp3"));
    assert!(!Query::new("cancions").matches("canción"));
    assert!(Query::new("").matches("anything"));
    assert!(!Query::new("a").matches(""));
    assert_eq!(score("x", "abc"), None);
    assert_eq!(found("x", "abc"), None);
    assert_eq!(score("a", ""), None);
}

#[test]
fn neither_case_nor_accents_count_either_way() {
    for (query, name) in [
        ("cancion", "Canción 2.mp3"),
        ("canción", "cancion.txt"),
        ("ÁRBORE", "arbore"),
        ("arbore", "Árbore_1.txt"),
        ("lodz", "Łódź"),
        ("łódź", "Lodz"),
        ("NOTA", "nota1.TXT"),
    ] {
        assert!(score(query, name).is_some(), "{query} in {name}");
    }
}

#[test]
fn a_space_is_a_letter_as_any_other() {
    assert_eq!(
        highlight("foto 1", "Foto 1 (copia).png").as_deref(),
        Some("[F][o][t][o][ ][1] (copia).png")
    );
    // The signs between the words can be skipped.
    assert!(score("foto1", "Foto 1 (copia).png").is_some());
    assert!(score("informefinal", "informe_final.docx").is_some());
    // The words go in their order.
    assert_eq!(score("copia foto", "Foto 1 (copia).png"), None);
}

#[test]
fn an_empty_query_matches_everything_with_nothing_highlighted() {
    assert_eq!(found("", "abc"), Some((0, Vec::new())));
    assert_eq!(found("", ""), Some((0, Vec::new())));
    assert_eq!(score("", "abc"), Some(0));
}

#[test]
fn each_letter_scores_by_where_it_goes() {
    let first = |bonus| MATCH + FIRST_TIMES * bonus;
    let next = |bonus| MATCH + bonus;
    // From the start of the name, a run.
    assert_eq!(
        score("fol", "folders"),
        Some(first(BONUS_START) + 2 * next(BONUS_START))
    );
    // In the middle of a word, the least bonus of a run.
    assert_eq!(
        score("fol", "Cartafol 10"),
        Some(first(0) + 2 * next(BONUS_RUN))
    );
    // A run, a gap of three, and a letter after a space.
    assert_eq!(
        score("fol", "Foto lol"),
        Some(
            first(BONUS_START)
                + next(BONUS_START)
                + GAP_START
                + 2 * GAP_EXTENSION
                + next(BONUS_START)
        )
    );
    // After a sign, and the run of it.
    assert_eq!(
        score("rs", "readers.rs"),
        Some(first(BONUS_SIGN) + next(BONUS_SIGN))
    );
    // An upper-case letter after a lower-case one.
    assert_eq!(
        score("fb", "fooBar"),
        Some(first(BONUS_START) + GAP_START + GAP_EXTENSION + next(BONUS_CAMEL))
    );
    // A digit after a letter, and the run that it starts.
    assert_eq!(
        score("a12", "a_x12"),
        Some(
            first(BONUS_START) + GAP_START + GAP_EXTENSION + next(BONUS_CAMEL) + next(BONUS_CAMEL)
        )
    );
    assert_eq!(
        score("img12", "IMG_0012.jpg"),
        Some(
            first(BONUS_START)
                + 2 * next(BONUS_START)
                + GAP_START
                + 2 * GAP_EXTENSION
                + next(0)
                + next(BONUS_RUN)
        )
    );
    // A space or a sign of the filter.
    assert_eq!(
        score("a b", "a b"),
        Some(first(BONUS_START) + 2 * next(BONUS_START))
    );
    assert_eq!(
        score("x.", "x.y"),
        Some(first(BONUS_START) + next(BONUS_START))
    );
    assert_eq!(score(".", "x.y"), Some(first(BONUS_SIGN)));
    // On a space, out of a run; and after a space, or a sign, that are not
    // ASCII: a no-break space, and an en dash.
    assert_eq!(score(" ", "a b"), Some(first(BONUS_START)));
    assert_eq!(score("b", "a\u{a0}b"), Some(first(BONUS_START)));
    assert_eq!(score("b", "a\u{2013}b"), Some(first(BONUS_SIGN)));
    // An upper-case letter with a mark after a lower-case one; and an
    // ideograph, which has no case, after a letter, as a lower-case one.
    assert_eq!(score("é", "fooÉte"), Some(first(BONUS_CAMEL)));
    assert_eq!(score("中", "a中"), Some(first(0)));
    // A gap so long that the score is below zero.
    assert_eq!(
        score("ab", &format!("a{}b", "x".repeat(100))),
        Some(first(BONUS_START) + GAP_START + 99 * GAP_EXTENSION + next(0))
    );
}

#[test]
fn long_gaps_score_below_zero_and_keep_the_way_of_the_letters() {
    let first = |bonus| MATCH + FIRST_TIMES * bonus;
    let next = |bonus| MATCH + bonus;
    let gap = |length: i32| GAP_START + (length - 1) * GAP_EXTENSION;
    let gaps = "x".repeat(100);
    // A run after a letter whose score is below zero.
    let run = format!("a{gaps}bc");
    let score_of_run = first(BONUS_START) + gap(100) + next(0) + next(BONUS_RUN);
    assert!(score_of_run < 0);
    assert_eq!(found("abc", &run), Some((score_of_run, vec![0, 101, 102])));
    assert_eq!(score("abc", &run), Some(score_of_run));
    // A gap after one.
    let apart = format!("a{gaps}b{gaps}c");
    let score_apart = first(BONUS_START) + 2 * (gap(100) + next(0));
    assert_eq!(found("abc", &apart), Some((score_apart, vec![0, 101, 202])));
    assert_eq!(score("abc", &apart), Some(score_apart));
    // Twice the same letters, apart: the score of the best way, the first
    // one, is below the one of the first two letters of the second time,
    // which do not count for the whole filter.
    let o = "o".repeat(40);
    let twice = format!("wx{o}y{o}zwx{o}y{o}z");
    assert_eq!(
        score("wxyz", &twice),
        Some(first(BONUS_START) + next(BONUS_START) + 2 * (gap(40) + next(0)))
    );
    // And with three letters, the score of the first letter alone of the
    // second time.
    let twice = format!("x{o}y{o}zx{o}y{o}z");
    assert_eq!(
        score("xyz", &twice),
        Some(first(BONUS_START) + 2 * (gap(40) + next(0)))
    );
}

#[test]
fn a_run_from_the_start_of_a_word_scores_more() {
    let folders = score("fol", "folders");
    let foto = score("fol", "Foto lol");
    let cartafol = score("fol", "Cartafol 10");
    assert!(folders > foto, "{folders:?} {foto:?}");
    assert!(foto > cartafol, "{foto:?} {cartafol:?}");
}

#[test]
fn the_letters_go_the_best_way() {
    for (query, name, highlighted) in [
        ("rs", "readers.rs", "readers.[r][s]"),
        ("abc", "a_b_c_abc", "a_b_c_[a][b][c]"),
        ("cancion", "canción 12.mp3", "[c][a][n][c][i][ó][n] 12.mp3"),
        ("s10", "src-10", "[s]rc-[1][0]"),
        (
            "readme",
            "README_and_readme.md",
            "[R][E][A][D][M][E]_and_readme.md",
        ),
        ("ntpd", "notepad.exe", "[n]o[t]e[p]a[d].exe"),
        ("anx", "Ánxeles 20", "[Á][n][x]eles 20"),
        // Of two equal ways, the one that ends first.
        ("a", "a a", "[a] a"),
        ("ab", "ab ab", "[a][b] ab"),
        // Of two equal ways to the last letter, the one with the shortest
        // gap: from the start of the name (2 × 10) with a gap of five, or
        // after a sign (2 × 8) with a gap of one.
        ("ac", "axx_axc", "axx_[a]x[c]"),
    ] {
        assert_eq!(
            highlight(query, name).as_deref(),
            Some(highlighted),
            "{query} in {name}"
        );
    }
}

#[test]
fn the_positions_are_byte_offsets_of_the_characters() {
    assert_eq!(
        found("中b", "a中文b"),
        score("中b", "a中文b").map(|score| (score, vec![1, 7]))
    );
    let (_, positions) = found("é", "cafe\u{301}").expect("a match");
    assert_eq!(positions, [3]);
}

#[test]
fn a_matcher_scores_one_name_after_another() {
    let mut matcher = Matcher::new();
    let query = Query::new("ab");
    let mut positions = Vec::new();
    assert_eq!(
        matcher.positions(&query, "xxxxxxxxab", &mut positions),
        score("ab", "xxxxxxxxab")
    );
    assert_eq!(positions, [8, 9]);
    assert_eq!(matcher.score(&query, "ab"), score("ab", "ab"));
    assert_eq!(
        matcher.positions(&query, "a_b", &mut positions),
        score("ab", "a_b")
    );
    assert_eq!(positions, [0, 2]);
    assert_eq!(matcher.positions(&query, "ba", &mut positions), None);
    assert!(positions.is_empty());
}

#[test]
fn a_long_filter_on_a_long_name_gives_its_memory_back() {
    let name = "ab".repeat(200);
    let filter = "ab".repeat(100);
    let mut matcher = Matcher::new();
    let mut positions = Vec::new();
    assert!(
        matcher
            .positions(&Query::new(&filter), &name, &mut positions)
            .is_some()
    );
    assert_eq!(positions.len(), 200);
    assert!(matcher.scores.capacity() <= KEEP_SCORES);
    assert!(matcher.score(&Query::new(&filter), &name).is_some());
    // A filter and a name as the ones of a folder keep it, for the next
    // name.
    assert!(
        matcher
            .positions(&Query::new("src"), "src-old.txt", &mut positions)
            .is_some()
    );
    assert!(matcher.scores.capacity() > 0);
}

/// The characters of `name` that are not marks, and the byte offset of
/// each one.
fn letters_of(name: &str) -> (Vec<char>, Vec<usize>) {
    name.char_indices()
        .filter(|&(_, c)| !is_mark(c))
        .map(|(at, c)| (c, at))
        .unzip()
}

/// The score of the letters of a query on the characters of `name` at
/// `places`, counted from scratch, as the module says.
fn reference(name: &[char], places: &[usize]) -> i32 {
    let mut bonuses = Vec::new();
    let mut previous = class(' ');
    for &c in name {
        let current = class(c);
        bonuses.push(bonus(previous, current));
        previous = current;
    }
    let mut total = 0;
    let mut run = 0;
    for (index, &place) in places.iter().enumerate() {
        let bonus = bonuses[place];
        if index > 0 && place == places[index - 1] + 1 {
            run = run.max(bonus);
            total += MATCH + run.max(BONUS_RUN);
        } else {
            if index > 0 {
                let length = place - places[index - 1] - 1;
                total += GAP_START + GAP_EXTENSION * (length as i32 - 1);
            }
            run = bonus;
            let times = if index == 0 { FIRST_TIMES } else { 1 };
            total += MATCH + times * bonus;
        }
    }
    total
}

/// The best score of all the ways in which `query` goes on `name`, trying
/// them all.
fn exhaustive(query: &[char], name: &[char]) -> Option<i32> {
    fn go(
        query: &[char],
        name: &[char],
        from: usize,
        places: &mut Vec<usize>,
        best: &mut Option<i32>,
    ) {
        let Some(&letter) = query.get(places.len()) else {
            let score = reference(name, places);
            *best = Some(best.map_or(score, |best| best.max(score)));
            return;
        };
        for at in from..name.len() {
            if fold(name[at]) == letter {
                places.push(at);
                go(query, name, at + 1, places, best);
                places.pop();
            }
        }
    }
    let mut best = None;
    go(query, name, 0, &mut Vec::new(), &mut best);
    best
}

/// Names of a few characters: letters in both cases and with accents,
/// digits, spaces, signs, a mark apart and a wide character.
fn name_strategy(length: std::ops::Range<usize>) -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop::sample::select(vec![
            'a', 'b', 'A', 'B', 'á', 'Ñ', 'n', '1', '2', ' ', '_', '.', '\u{301}', '中',
        ]),
        length,
    )
    .prop_map(|chars| chars.into_iter().collect())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(3_000))]

    /// The score is the best of all the ways, and the positions are one of
    /// them with that score: the characters of the name, in order, that are
    /// the letters of the query.
    #[test]
    fn the_score_is_the_best_of_all_the_ways(
        name in name_strategy(0..10),
        filter in name_strategy(0..5),
    ) {
        let query = Query::new(&filter);
        let (letters, offsets) = letters_of(&name);
        let best = if query.is_empty() {
            Some(0)
        } else {
            exhaustive(&query.letters, &letters)
        };
        let mut matcher = Matcher::new();
        prop_assert_eq!(matcher.score(&query, &name), best);
        prop_assert_eq!(query.matches(&name), best.is_some());
        let mut positions = Vec::new();
        prop_assert_eq!(matcher.positions(&query, &name, &mut positions), best);
        if best.is_none() || query.is_empty() {
            prop_assert!(positions.is_empty());
            return Ok(());
        }
        let places: Vec<usize> = positions
            .iter()
            .map(|offset| offsets.iter().position(|at| at == offset).expect("a character"))
            .collect();
        prop_assert!(places.windows(2).all(|pair| pair[0] < pair[1]), "{:?}", places);
        let folded: Vec<char> = places.iter().map(|&place| fold(letters[place])).collect();
        prop_assert_eq!(&folded, &query.letters);
        prop_assert_eq!(Some(reference(&letters, &places)), best);
    }

    /// A filter made of characters of a name always matches it.
    #[test]
    fn a_filter_from_the_name_matches_it(
        name in name_strategy(1..30),
        keep in prop::collection::vec(any::<bool>(), 30),
    ) {
        let filter: String = name
            .chars()
            .zip(&keep)
            .filter(|&(c, &kept)| kept && !is_mark(c))
            .map(|(c, _)| c)
            .collect();
        let mut positions = Vec::new();
        prop_assert!(Matcher::new().positions(&Query::new(&filter), &name, &mut positions).is_some());
        prop_assert_eq!(positions.len(), Query::new(&filter).letters.len());
    }
}
