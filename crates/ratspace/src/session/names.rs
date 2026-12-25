//! Short, shell-friendly names for new desktops.
use super::Name;
use anyhow::Result;

const NEST: &[&str] = &[
    "rat", "mouse", "whisker", "paws", "squeak", "nibble", "cheese", "cheddar", "gouda", "brie",
    "swiss", "feta", "curd", "crumb", "colby", "edam",
];
const SPACE: &[&str] = &[
    "orbit",
    "astronaut",
    "comet",
    "nova",
    "moon",
    "star",
    "nebula",
    "pulsar",
    "galaxy",
    "eclipse",
    "saturn",
    "cosmos",
    "meteor",
    "rocket",
    "planet",
    "quasar",
];

pub(super) fn generate(mut available: impl FnMut(&Name) -> Result<bool>) -> Result<Name> {
    let count = NEST.len() * SPACE.len();
    let start = fastrand::usize(..count);
    // Visit every pair before adding a suffix, even with a large saved library.
    let mut i = 0;
    loop {
        let index = (start + i) % count;
        let mut label = format!(
            "{}-{}",
            NEST[index / SPACE.len()],
            SPACE[index % SPACE.len()]
        );
        if i >= count {
            label.push_str(&format!("-{}", i / count + 1));
        }
        let name = Name(label);
        if available(&name)? {
            return Ok(name);
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn exhausts_unique_pairs_before_using_suffixes() {
        let mut seen = HashSet::new();
        let name = generate(|name| {
            assert_eq!(name.as_str().parse::<Name>().unwrap(), *name);
            assert!(seen.insert(name.to_string()));
            Ok(seen.len() > NEST.len() * SPACE.len())
        })
        .unwrap();
        assert!(name.as_str().ends_with("-2"));
    }
}
