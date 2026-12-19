
use std::collections::BTreeMap;

use crate::vocab::TokenId;

// Count how often each adjacent token pair appears
pub fn count_pairs(
    tokens: &[TokenId],
) -> BTreeMap<(TokenId, TokenId), usize> {
    let mut pairs: BTreeMap<(TokenId, TokenId), usize> = BTreeMap::new();

    for pair in tokens.windows(2) {
        let key = (pair[0], pair[1]);

        // Increase the count if the pair already exists, otherwise start at 0
        *pairs.entry(key).or_insert(0) += 1;
    }

    pairs
}
