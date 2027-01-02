//! `lines split N`: our coins in N groups of near equal load, each group on two lines of its own (`kb/task/TK-1129/lines.md`).
//! The load of a coin is its count of trades in the exchange's last 24 h. The busiest go first, each to the group that carries
//! least so far: the same rule at every start.

use std::collections::HashMap;

pub struct Groups {
    of: HashMap<String, u8>,
    /// Of each group: the day's prints and the coins.
    held: Vec<(u64, usize)>,
}

impl Groups {
    pub fn deal(groups: u8, mut coins: Vec<(String, u64)>) -> Groups {
        coins.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let mut dealt = Groups {
            of: HashMap::new(),
            held: vec![(0, 0); usize::from(groups)],
        };
        for (name, load) in coins {
            dealt.add(&name, load);
        }
        dealt
    }

    /// The group of a coin not dealt yet: the one with the least load, of equals the one with the fewest coins.
    pub fn add(&mut self, name: &str, load: u64) -> u8 {
        if let Some(group) = self.of(name) {
            return group;
        }
        let least = (0u8..)
            .zip(&self.held)
            .min_by_key(|&(_, held)| *held)
            .map_or(0, |(group, _)| group);
        if let Some(held) = self.held.get_mut(usize::from(least)) {
            *held = (held.0 + load, held.1 + 1);
        }
        self.of.insert(name.to_string(), least);
        least
    }

    pub fn of(&self, name: &str) -> Option<u8> {
        self.of.get(name).copied()
    }

    /// (the day's prints, coins) of each group.
    pub fn held(&self) -> &[(u64, usize)] {
        &self.held
    }

    /// Of `names` those of one group.
    pub fn pick(&self, names: &[String], group: u8) -> Vec<String> {
        let of = |n: &&String| self.of(n) == Some(group);
        names.iter().filter(of).cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_busiest_are_spread_first_and_the_rule_is_the_same_at_every_start() {
        let coins = |order: [usize; 5]| {
            let all = [("A", 100), ("B", 90), ("C", 30), ("D", 20), ("E", 10)];
            order.map(|i| (all[i].0.to_string(), all[i].1)).to_vec()
        };
        let dealt = Groups::deal(2, coins([0, 1, 2, 3, 4]));
        let of = |g: &Groups| ["A", "B", "C", "D", "E"].map(|n| g.of(n).unwrap());
        assert_eq!(of(&dealt), [0, 1, 1, 0, 0]);
        assert_eq!(dealt.held(), [(130, 3), (120, 2)]);
        assert_eq!(of(&Groups::deal(2, coins([4, 2, 0, 3, 1]))), of(&dealt));
    }

    #[test]
    fn a_new_coin_goes_to_the_lightest_group_and_keeps_its_place() {
        let mut g = Groups::deal(4, vec![("A".into(), 5), ("B".into(), 4)]);
        assert_eq!((g.add("C", 0), g.add("D", 0), g.add("C", 9)), (2, 3, 2));
        let names: Vec<String> = ["A", "B", "C", "D"].map(String::from).to_vec();
        assert_eq!(g.pick(&names, 2), ["C"]);
    }
}
