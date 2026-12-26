use std::collections::BTreeMap;

use crate::vocab::TokenId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeRule {
    pub left: TokenId,
    pub right: TokenId,
    pub new_id: TokenId,
}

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

// find the most frequent adjacent pair of tokens and replace that pair with a new token
// input --> [10, 20, 10, 20, 30, 10, 20]
// output -> (10, 20) → 256
pub fn merge_pair(tokens: &[TokenId], pair: (TokenId, TokenId), new_id: TokenId) -> Vec<TokenId> {
    let mut merged_tokens: Vec<TokenId> = Vec::with_capacity(tokens.len());
    let mut i = 0;

    while i < tokens.len() {
        if i + 1 < tokens.len() && tokens[i] == pair.0 && tokens[i + 1] == pair.1 {
            merged_tokens.push(new_id);
            i += 2 // token merged so move forward by two.
        } else {
            merged_tokens.push(tokens[i]);
            i += 1  // not merged so move forward by one.
        }
    }

    merged_tokens
}

