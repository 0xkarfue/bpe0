use std::collections::BTreeMap;

use crate::vocab::TokenId;

// Count how often each adjacent token pair appears
pub fn count_pairs(tokens: &[TokenId]) -> BTreeMap<(TokenId, TokenId), usize> {
    let mut pairs: BTreeMap<(TokenId, TokenId), usize> = BTreeMap::new();

    for pair in tokens.windows(2) {
        let key = (pair[0], pair[1]);

        // Increase the count if the pair already exists, otherwise start at 0
        *pairs.entry(key).or_insert(0) += 1;
    }

    pairs
}

// returns the most frequent pair
pub fn most_frequent_pair(
    pairs: &BTreeMap<(TokenId, TokenId), usize>,
) -> Option<(TokenId, TokenId)> {
    let mut best: Option<((TokenId, TokenId), usize)> = None;

    for (&pair, &count) in pairs {
        match best {
            Some((best_pair, best_count)) => {
                if count > best_count || (count == best_count && pair < best_pair) {
                    best = Some((pair, count));
                }
            }
            None => best = Some((pair, count)),
        }
    }

    match best {
        Some((pair, _count)) => Some(pair),
        None => None,
    }
}
