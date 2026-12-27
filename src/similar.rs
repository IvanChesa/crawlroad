//! Finds the texts that are almost the same among many.
//!
//! Comparing every pair would be 50 million comparisons for 10,000 pages. So
//! each text gets a short signature (MinHash) that is alike in texts that are
//! alike, and only the ones that share a part of it are compared, word by word.

use std::collections::HashMap;

use crate::main_text::{hash_of, mix};

/// Texts are compared by their runs of this many words.
const RUN: usize = 3;
/// The signature: groups of numbers. Two texts that share a whole group are
/// compared. With these, two texts with half of their runs in common are missed
/// once in 200 times, and with 60 %, never in practice.
const GROUPS: usize = 40;
const GROUP: usize = 3;
/// Only the first texts with the same group are kept: when there are more, they
/// share a template, and other groups tell them apart.
const ALIKE_MAX: usize = 32;
/// Each text is compared with the ones that share most groups with it, up to
/// these.
const COMPARED_MAX: usize = 16;

/// What was found for a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Match {
    /// The text that is most like it.
    pub other: usize,
    /// How much of the text of each one is in the other, of 100: that of the
    /// one that has less in common. Rounded down.
    pub percent: u64,
    /// The texts that are like this one or like one that is, without it.
    pub group: usize,
}

/// The runs of `RUN` words of a text.
struct Runs {
    /// How many words the text has.
    words: usize,
    /// The one that begins at each word.
    in_order: Vec<u32>,
    sorted: Vec<u32>,
}

impl Runs {
    fn new(text: &[u32]) -> Self {
        // A shorter text is one run.
        let runs = text.windows(RUN.min(text.len()).max(1));
        let in_order: Vec<u32> = runs.map(|run| hash_of(run) as u32).collect();
        let mut sorted = in_order.clone();
        sorted.sort_unstable();
        sorted.dedup();
        Self {
            words: text.len(),
            in_order,
            sorted,
        }
    }

    /// How many words are in some run that `other` has too.
    fn shared_with(&self, other: &Runs) -> usize {
        let run = RUN.min(self.words);
        let (mut shared, mut counted_to) = (0, 0);
        for (at, hash) in self.in_order.iter().enumerate() {
            if other.sorted.binary_search(hash).is_ok() {
                shared += at + run - counted_to.max(at);
                counted_to = at + run;
            }
        }
        shared
    }

    /// See [`Match::percent`].
    fn likeness(&self, other: &Runs) -> u64 {
        let part = |a: &Runs, b: &Runs| a.shared_with(b) * 100 / a.words.max(1);
        part(self, other).min(part(other, self)) as u64
    }

    fn signature(&self) -> [u32; GROUPS * GROUP] {
        let mut least = [u32::MAX; GROUPS * GROUP];
        for run in &self.sorted {
            // Two independent hashes make all the others.
            let hash = mix(u64::from(*run) + 1);
            let (mut value, step) = (hash as u32, (hash >> 32) as u32 | 1);
            for least in &mut least {
                *least = (*least).min(value);
                value = value.wrapping_add(step);
            }
        }
        least
    }
}

/// How much of two texts is the same: see [`Match::percent`].
pub fn percent(a: &[u32], b: &[u32]) -> u64 {
    Runs::new(a).likeness(&Runs::new(b))
}

/// For each text, the one that is most like it, when they share at least
/// `percent` of each other. The pairs that `apart` says are left out.
///
/// The texts are taken in order, and the same ones in the same order always
/// give the same result.
pub fn find(
    texts: &[&[u32]],
    percent: u64,
    apart: impl Fn(usize, usize) -> bool,
) -> Vec<Option<Match>> {
    let mut runs: Vec<Runs> = Vec::with_capacity(texts.len());
    let mut seen: HashMap<(u32, u64), Vec<u32>> = HashMap::new();
    let mut best: Vec<Option<(u64, usize)>> = vec![None; texts.len()];
    let mut groups = Groups((0..texts.len()).collect());

    for (i, text) in texts.iter().enumerate() {
        let new = Runs::new(text);
        let signature = new.signature();
        // How many groups each of the ones before shares with this one.
        let mut alike: HashMap<usize, u32> = HashMap::new();
        for (group, values) in signature.as_chunks::<GROUP>().0.iter().enumerate() {
            let seen = seen.entry((group as u32, hash_of(values))).or_default();
            for &j in seen.iter() {
                *alike.entry(j as usize).or_default() += 1;
            }
            if seen.len() < ALIKE_MAX {
                seen.push(i as u32);
            }
        }
        let mut alike: Vec<_> = alike.into_iter().filter(|(j, _)| !apart(i, *j)).collect();
        alike.sort_unstable_by_key(|(j, shared)| (std::cmp::Reverse(*shared), *j));
        for (j, _) in alike.into_iter().take(COMPARED_MAX) {
            let likeness = new.likeness(&runs[j]);
            if likeness < percent {
                continue;
            }
            groups.join(i, j);
            for (one, other) in [(i, j), (j, i)] {
                let better = |(old, at)| (likeness, at) > (old, other);
                if best[one].is_none_or(better) {
                    best[one] = Some((likeness, other));
                }
            }
        }
        runs.push(new);
    }

    let mut sizes: HashMap<usize, usize> = HashMap::new();
    for i in 0..texts.len() {
        *sizes.entry(groups.of(i)).or_default() += 1;
    }
    let found = best.into_iter().enumerate().map(|(i, best)| {
        best.map(|(percent, other)| Match {
            other,
            percent,
            group: sizes[&groups.of(i)] - 1,
        })
    });
    found.collect()
}

/// Which texts go together: each one points to another of its group, and the
/// first one to itself.
struct Groups(Vec<usize>);

impl Groups {
    fn of(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.of(a), self.of(b));
        self.0[a.max(b)] = a.min(b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `n` words that no other `from` has.
    fn text(from: u32, n: u32) -> Vec<u32> {
        (0..n)
            .map(|i| mix(u64::from(from) << 32 | u64::from(i)) as u32)
            .collect()
    }

    fn search(texts: &[Vec<u32>], percent: u64) -> Vec<Option<Match>> {
        let texts: Vec<_> = texts.iter().map(Vec::as_slice).collect();
        find(&texts, percent, |_, _| false)
    }

    #[test]
    fn how_much_two_texts_share() {
        let base = text(1, 100);
        let likeness = |other: &[u32]| {
            let likeness = Runs::new(&base).likeness(&Runs::new(other));
            assert_eq!(likeness, Runs::new(other).likeness(&Runs::new(&base)));
            likeness
        };
        assert_eq!(likeness(&base), 100);
        assert_eq!(likeness(&text(2, 100)), 0);
        // Four words changed, far from each other.
        let mut changed = base.clone();
        for at in [10, 30, 50, 70] {
            changed[at] = 7;
        }
        assert_eq!(likeness(&changed), 96);
        // Half of it is not the same as all of it.
        assert_eq!(likeness(&base[..50]), 50);
        // The same words in another order are another text.
        let mut reversed = base.clone();
        reversed.reverse();
        assert_eq!(likeness(&reversed), 0);
        for short in 0..RUN {
            let runs = Runs::new(&base[..short]);
            assert_eq!(runs.likeness(&runs), if short == 0 { 0 } else { 100 });
        }
    }

    #[test]
    fn groups_and_the_most_alike() {
        let near = |changes: usize| {
            let mut near = text(1, 200);
            (0..changes).for_each(|i| near[i * 10 + 5] = i as u32);
            near
        };
        let texts = [near(0), text(2, 200), near(2), near(6), text(3, 200)];
        let like = |other, percent| {
            Some(Match {
                other,
                percent,
                group: 2,
            })
        };
        assert_eq!(
            search(&texts, 90),
            [like(2, 99), None, like(0, 99), like(2, 98), None]
        );
        assert_eq!(
            search(&texts, 99),
            [2, 0]
                .map(|other| like(other, 99).map(|m| Match { group: 1, ..m }))
                .into_iter()
                .zip([0, 2])
                .fold(vec![None; 5], |mut all, (found, at)| {
                    all[at] = found;
                    all
                })
        );
        let texts: Vec<_> = texts.iter().map(Vec::as_slice).collect();
        let found = find(&texts, 90, |a, b| a.min(b) == 0);
        assert_eq!(found[0], None);
        assert_eq!(found[3].unwrap().other, 2);
    }

    /// Pages made with the same template share most of their text and are not
    /// the same. Two that are have to be found among them.
    #[test]
    fn a_pair_among_many_of_the_same_template() {
        let template = text(0, 150);
        let page = |i: u32| [template.clone(), text(i + 1, 50)].concat();
        let mut texts: Vec<_> = (0..600).map(page).collect();
        let mut copy = texts[321].clone();
        copy[160] = 5;
        texts.push(copy);
        let found = search(&texts, 90);
        let who: Vec<_> = (0..texts.len()).filter(|i| found[*i].is_some()).collect();
        assert_eq!(who, [321, 600]);
        assert_eq!(found[600].unwrap().other, 321);
    }

    #[test]
    fn many_copies_are_one_group() {
        let copy = |i: u32| {
            let mut copy = text(1, 120);
            copy[60] = i;
            copy
        };
        let texts: Vec<_> = (0..500).map(copy).collect();
        let found = search(&texts, 90);
        assert!(found.iter().all(|m| m.is_some_and(|m| m.group == 499)));
    }
}
