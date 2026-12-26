use crate::{bpe::{MergeRule, merge_pair}, vocab::TokenId};

// Use those already-discovered merges on new text.
pub fn encode(text: &str, merges: &[MergeRule]) -> Vec<TokenId> {
    // Convert each UTF-8 byte into its initial token ID.
    let mut tokens: Vec<TokenId> = text
        .as_bytes()
        .iter()
        .map(|&byte| byte as TokenId)
        .collect();

    // Apply learned merge rules in their original training order.
    for rule in merges {
        tokens = merge_pair(
            &tokens,
            (rule.left, rule.right),
            rule.new_id,
        );
    }

    tokens
}