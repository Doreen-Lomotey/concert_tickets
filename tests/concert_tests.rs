use concert_tickets::balanced_bst_solution;
use concert_tickets::naive_linear_solution;

/// TEST INTERPRETATION:
/// Both solutions must return same results.
/// Fast = BTreeMap (efficient ordered structure)
/// Slow = brute force (verification baseline)

#[test]
fn test_basic_case() {
    let prices = vec![5, 3, 7, 8, 5];
    let customers = vec![4, 8, 3];

    let fast = balanced_bst_solution::solve(&prices, &customers);
    let slow = naive_linear_solution::solve(&prices, &customers);

    assert_eq!(fast, slow);
}