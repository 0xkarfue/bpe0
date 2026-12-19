use bpe0::{bpe::count_pairs, vocab::TokenId};


#[test]
fn counts_repeated_pairs() {
    let tokens = vec![65, 66, 65, 66, 67];
    let pairs = count_pairs(&tokens);

    assert_eq!(pairs.get(&(65, 66)), Some(&2));
    assert_eq!(pairs.get(&(66, 65)), Some(&1));
    assert_eq!(pairs.get(&(66, 67)), Some(&1));
    assert_eq!(pairs.len(), 3);
}

#[test]
fn empty_sequence_has_no_pairs() {
    let tokens: Vec<TokenId> = vec![];
    assert!(count_pairs(&tokens).is_empty());
}

#[test]
fn single_token_has_no_pairs() {
    let tokens = vec![65];
    assert!(count_pairs(&tokens).is_empty());
}

#[test]
fn counts_all_overlapping_pairs() {
    let tokens = vec![10, 10, 10, 10];
    let pairs = count_pairs(&tokens);

    assert_eq!(pairs.get(&(10, 10)), Some(&3));
}
