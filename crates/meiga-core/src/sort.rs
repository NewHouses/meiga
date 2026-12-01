//! The sorts of meiga: one for the short lists, such as the variables of the
//! environment, the problems of the configuration, the versions of
//! PowerShell and the distributions of WSL; and one for the long ones, such
//! as the entries of a folder.
//!
//! The sorts of the standard library are made for long lists, and each
//! kind of list that they sort adds a few kilobytes of code to `meiga.exe`:
//! about 33 KB for those five, measured in subphase 2.5. An insertion sort
//! takes a few hundred bytes for each, and with a few dozen items it is as
//! fast; with a list that is nearly sorted already, as the environment that
//! Windows gives, faster. With thousands of items it is far too slow: the
//! entries of a folder take the merge sort, which, measured in subphase 5.1
//! with 5 000 of them, takes about 1.5 KB, against 12 KB for the stable sort
//! of the standard library, and sorts them in less than half of its time,
//! because the file system gives them nearly sorted already (ADR 0037).

use std::cmp::Ordering;

/// Sorts `items` as `compare` orders them. Items that it finds equal keep
/// their order, as with [`slice::sort_by`].
pub fn insertion_sort_by<T>(items: &mut [T], mut compare: impl FnMut(&T, &T) -> Ordering) {
    for end in 1..items.len() {
        // The items before `end` are sorted: the one at `end` goes back past
        // the ones that go after it.
        let mut at = end;
        while at > 0 && compare(&items[at - 1], &items[at]) == Ordering::Greater {
            items.swap(at - 1, at);
            at -= 1;
        }
    }
}

/// The lists that are this long or shorter are sorted by insertion, which
/// is faster with them than merging.
const SHORT: usize = 20;

/// Sorts `items` as `compare` orders them, in time proportional to n log n,
/// with a buffer of half of their length. Items that it finds equal keep
/// their order, as with [`slice::sort_by`]. Two halves that are already in
/// order are not merged, so a list that is nearly sorted takes little more
/// than one comparison for each item.
pub fn merge_sort_by<T: Copy>(items: &mut [T], mut compare: impl FnMut(&T, &T) -> Ordering) {
    let mut buffer = Vec::with_capacity(items.len() / 2);
    merge_sort(items, &mut buffer, &mut compare);
}

fn merge_sort<T: Copy>(
    items: &mut [T],
    buffer: &mut Vec<T>,
    compare: &mut impl FnMut(&T, &T) -> Ordering,
) {
    if items.len() <= SHORT {
        insertion_sort_by(items, &mut *compare);
        return;
    }
    let middle = items.len() / 2;
    merge_sort(&mut items[..middle], buffer, compare);
    merge_sort(&mut items[middle..], buffer, compare);
    if compare(&items[middle - 1], &items[middle]) != Ordering::Greater {
        return;
    }
    // The left half waits in the buffer, and each item goes to its place
    // from the left: the right half never overtakes what it has not merged.
    buffer.clear();
    buffer.extend_from_slice(&items[..middle]);
    let (mut left, mut right, mut at) = (0, middle, 0);
    while left < buffer.len() && right < items.len() {
        // On a tie, the item of the left half goes first: the sort is
        // stable.
        if compare(&items[right], &buffer[left]) == Ordering::Less {
            items[at] = items[right];
            right += 1;
        } else {
            items[at] = buffer[left];
            left += 1;
        }
        at += 1;
    }
    // What is left of the right half is in its place already.
    let rest = &buffer[left..];
    items[at..at + rest.len()].copy_from_slice(rest);
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn it_sorts_as_the_stable_sort_of_the_standard_library() {
        // Keys from 0 to 7, with the place of each item: equal keys keep the
        // order of their places only if the sort is stable.
        let mut state = 0x2545_f491_u32;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state
        };
        for length in 0..40 {
            let items: Vec<(u32, usize)> = (0..length).map(|place| (next() % 8, place)).collect();
            let mut sorted = items.clone();
            insertion_sort_by(&mut sorted, |a, b| a.0.cmp(&b.0));
            let mut expected = items;
            expected.sort_by_key(|item| item.0);
            assert_eq!(sorted, expected);
        }
    }

    #[test]
    fn it_follows_the_order_that_it_is_given() {
        let mut items = [3, 1, 4, 1, 5, 9, 2, 6];
        insertion_sort_by(&mut items, |a, b| b.cmp(a));
        assert_eq!(items, [9, 6, 5, 4, 3, 2, 1, 1]);
    }

    /// `merge_sort_by` with a comparison that counts how many times it is
    /// called.
    fn merge_counting<T: Copy + Ord>(items: &mut [T]) -> usize {
        let mut count = 0;
        merge_sort_by(items, |a, b| {
            count += 1;
            a.cmp(b)
        });
        count
    }

    #[test]
    fn the_merge_sort_sorts_the_lists_that_it_merges_and_the_short_ones() {
        for length in [0, 1, 2, SHORT - 1, SHORT, SHORT + 1, 2 * SHORT + 1, 1000] {
            // Reversed, the worst case for merging and for insertion.
            let mut items: Vec<usize> = (0..length).rev().collect();
            merge_sort_by(&mut items, Ord::cmp);
            assert_eq!(items, (0..length).collect::<Vec<_>>(), "{length}");
        }
    }

    #[test]
    fn the_merge_sort_follows_the_order_that_it_is_given() {
        let mut items: Vec<u32> = (0..100).map(|n| (n * 37) % 100).collect();
        merge_sort_by(&mut items, |a, b| b.cmp(a));
        assert_eq!(items, (0..100).rev().collect::<Vec<_>>());
    }

    #[test]
    fn a_sorted_list_takes_one_comparison_for_each_item_and_a_few_more() {
        // Sorted halves are not merged: with 1 000 items, each of the 64
        // short runs takes one comparison less than its length, and each
        // of the 63 merges, one.
        let mut items: Vec<u32> = (0..1000).collect();
        assert_eq!(merge_counting(&mut items), 1000 - 64 + 63);
        // A list that is nearly sorted, as the entries that the file system
        // gives, takes far fewer than a shuffled one: here, two items out of
        // place, which are merged on each level of their way to the top.
        let mut items: Vec<u32> = (0..1000).collect();
        items.swap(10, 900);
        let nearly = merge_counting(&mut items);
        assert_eq!(items, (0..1000).collect::<Vec<_>>());
        let mut items: Vec<u32> = (0..1000).map(|n| (n * 389) % 1000).collect();
        let shuffled = merge_counting(&mut items);
        assert_eq!(items, (0..1000).collect::<Vec<_>>());
        assert!(nearly * 2 < shuffled, "{nearly} against {shuffled}");
    }

    #[test]
    fn the_merge_sort_keeps_the_order_of_equal_items() {
        // Pairs of a key and a place: equal keys keep the order of their
        // places only if the sort is stable, also across the halves that
        // it merges.
        let mut items: Vec<(u32, usize)> = (0..200)
            .map(|place| (place as u32 % 3, place))
            .rev()
            .collect();
        merge_sort_by(&mut items, |a, b| a.0.cmp(&b.0));
        for pair in items.windows(2) {
            assert!(
                pair[0].0 < pair[1].0 || (pair[0].0 == pair[1].0 && pair[0].1 > pair[1].1),
                "{pair:?}"
            );
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(2_000))]

        /// The merge sort puts any list in the order of the stable sort of
        /// the standard library, also with many equal keys.
        #[test]
        fn the_merge_sort_is_the_stable_sort_of_the_standard_library(
            keys in prop::collection::vec(0u8..12, 0..300),
        ) {
            let items: Vec<(u8, usize)> = keys.iter().copied().zip(0..).collect();
            let mut sorted = items.clone();
            merge_sort_by(&mut sorted, |a, b| a.0.cmp(&b.0));
            let mut expected = items;
            expected.sort_by_key(|item| item.0);
            prop_assert_eq!(sorted, expected);
        }
    }
}
