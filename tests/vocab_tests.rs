use bpe0::vocab::{TokenId, Vocabulary};

#[test]
fn initial_vocab_size() {
    let vocab = Vocabulary::byte_level();

    assert_eq!(vocab.len(), 256);
}

#[test]
fn add_merged_tokens_appends_new_token() {
    let mut vocab = Vocabulary::byte_level();
    let left: TokenId = 65;
    let right: TokenId = 66;

    let merged = vocab.add_merged_token(left, right);

    assert_eq!(merged, Some(256));
    assert_eq!(vocab.token_bytes(256), Some(&[65, 66][..]));
}
