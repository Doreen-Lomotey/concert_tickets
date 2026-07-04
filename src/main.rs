use std::io::{self, Read};
use std::collections::BTreeMap;

/// Concert Tickets (CSES)
/// Data Structure: Balanced Binary Search Tree (BTreeMap)
/// Complexity: O((n + m) log n)
/// Idea: always find the largest ticket ≤ customer price

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut it = input.split_whitespace();

    let n: usize = it.next().unwrap().parse().unwrap();
    let m: usize = it.next().unwrap().parse().unwrap();

    let mut tickets: BTreeMap<i64, i64> = BTreeMap::new();

    // store ticket counts
    for _ in 0..n {
        let x: i64 = it.next().unwrap().parse().unwrap();
        *tickets.entry(x).or_insert(0) += 1;
    }

    let mut output = Vec::with_capacity(m);

    // process customers
    for _ in 0..m {
        let max_price: i64 = it.next().unwrap().parse().unwrap();

        // find best ticket ≤ max_price
        if let Some((&price, &count)) = tickets.range(..=max_price).next_back() {
            output.push(price);

            if count == 1 {
                tickets.remove(&price);
            } else {
                tickets.insert(price, count - 1);
            }
        } else {
            output.push(-1);
        }
    }

    for x in output {
        println!("{}", x);
    }
}