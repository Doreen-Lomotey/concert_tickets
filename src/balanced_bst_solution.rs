/// FAST SOLUTION (Balanced Binary Search Tree)
/// Algorithm: BTreeMap (ordered multiset simulation)
/// Time: O(n log n)
/// Idea: store ticket prices in sorted structure, always take best match ≤ customer price

use std::collections::BTreeMap;

pub fn solve(prices: &Vec<u64>, customers: &Vec<u64>) -> Vec<i64> {
    let mut map: BTreeMap<u64, u64> = BTreeMap::new();

    // build frequency map
    for &p in prices {
        *map.entry(p).or_insert(0) += 1;
    }

    let mut result = Vec::new();

    for &c in customers {
        // find best ticket ≤ customer price
        let key = map.range(..=c).next_back().map(|(k, _)| *k);

        match key {
            Some(price) => {
                result.push(price as i64);

                let count = map.get_mut(&price).unwrap();
                *count -= 1;

                if *count == 0 {
                    map.remove(&price);
                }
            }
            None => result.push(-1),
        }
    }

    result
}