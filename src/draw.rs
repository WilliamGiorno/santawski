//! The draw itself: who gives a gift to whom, and in which category.

use crate::model::Player;

#[derive(Debug, Clone)]
pub struct Assignment {
    pub giver: Player,
    pub receiver: Player,
    pub category: String,
}

/// Shuffles the players and makes each one give to the next, wrapping around.
/// A single cycle means nobody can draw themselves and everyone gives and
/// receives exactly once. Categories are not repeated until all were used.
///
/// `rand(n)` must return a uniform integer in `0..n`; it is a parameter so
/// tests can pass a seeded generator.
pub fn draw(players: &[Player], categories: &[String], mut rand: impl FnMut(usize) -> usize) -> Vec<Assignment> {
    let mut order = players.to_vec();
    // Fisher-Yates shuffle
    for i in (1..order.len()).rev() {
        order.swap(i, rand(i + 1));
    }

    let mut pool: Vec<String> = Vec::new();
    (0..order.len())
        .map(|i| {
            if pool.is_empty() {
                pool = categories.to_vec();
            }
            Assignment {
                giver: order[i].clone(),
                receiver: order[(i + 1) % order.len()].clone(),
                category: pool.swap_remove(rand(pool.len())),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Small deterministic generator (xorshift) so test runs are repeatable.
    fn seeded(mut state: u64) -> impl FnMut(usize) -> usize {
        move |n| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % n as u64) as usize
        }
    }

    fn players(n: usize) -> Vec<Player> {
        (0..n)
            .map(|i| Player {
                name: format!("P{i}"),
                email: format!("p{i}@x.it"),
            })
            .collect()
    }

    fn categories(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("C{i}")).collect()
    }

    #[test]
    fn everyone_gives_and_receives_once_never_to_themselves() {
        for seed in 1..500 {
            let ps = players(2 + (seed as usize % 12));
            let a = draw(&ps, &categories(5), seeded(seed));
            assert_eq!(a.len(), ps.len());
            let givers: HashSet<_> = a.iter().map(|x| &x.giver.email).collect();
            let receivers: HashSet<_> = a.iter().map(|x| &x.receiver.email).collect();
            assert_eq!(givers.len(), ps.len());
            assert_eq!(receivers.len(), ps.len());
            assert!(a.iter().all(|x| x.giver != x.receiver));
        }
    }

    #[test]
    fn categories_do_not_repeat_until_the_pool_is_empty() {
        let cats = categories(6);
        let a = draw(&players(6), &cats, seeded(42));
        let used: HashSet<_> = a.iter().map(|x| &x.category).collect();
        assert_eq!(used.len(), 6);
    }

    #[test]
    fn categories_refill_when_there_are_more_players() {
        let a = draw(&players(9), &categories(4), seeded(7));
        assert!(a.iter().all(|x| x.category.starts_with('C')));
    }
}
