/// SLOW SOLUTION (Brute Force)
/// Algorithm: Linear scan for each customer
/// Time: O(n * m)
/// Idea: for each customer, search all tickets manually

pub fn solve(prices: &Vec<u64>, customers: &Vec<u64>) -> Vec<i64> {
    let mut used = vec![false; prices.len()];
    let mut result = Vec::new();

    for &c in customers {
        let mut best = None;
        let mut best_idx = 0;

        for (i, &p) in prices.iter().enumerate() {
            if !used[i] && p <= c {
                if best.is_none() || p > best.unwrap() {
                    best = Some(p);
                    best_idx = i;
                }
            }
        }

        if let Some(val) = best {
            used[best_idx] = true;
            result.push(val as i64);
        } else {
            result.push(-1);
        }
    }

    result
}