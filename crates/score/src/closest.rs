//! Finding the name that somebody meant.

/// The name that can be turned into this one with the fewest changes, if there are any names. Those
/// that have all of it in them come first, because a part of a name is often forgotten.
pub(crate) fn closest<'a>(name: &str, known: &[&'a str]) -> Option<&'a str> {
    let part = name.to_lowercase();
    let known = known.iter().copied();
    known.min_by_key(|known| {
        let has_part = known.to_lowercase().contains(&part);
        (!has_part, changes(name, known))
    })
}

/// How many letters have to be added, left out or replaced to turn one word into another.
///
/// This is known as the Levenshtein distance. It is worked out by the method of R. A. Wagner and
/// M. J. Fischer, [*The string-to-string correction
/// problem*](https://doi.org/10.1145/321796.321811).
fn changes(from: &str, to: &str) -> usize {
    // How many changes turn the letters of `from` so far into each start of `to`.
    let mut row: Vec<_> = (0..=to.chars().count()).collect();
    for (i, letter) in from.chars().enumerate() {
        let mut before = row[0];
        row[0] = i + 1;
        for (j, wanted) in to.chars().enumerate() {
            let replaced = before + usize::from(letter != wanted);
            before = row[j + 1];
            row[j + 1] = replaced.min(before + 1).min(row[j] + 1);
        }
    }
    row[row.len() - 1]
}
