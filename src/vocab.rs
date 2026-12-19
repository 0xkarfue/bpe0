
pub type TokenId = usize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vocabulary {
    token_bytes: Vec<Vec<u8>>,
}


impl Vocabulary {
    // Create a vocabulary where each byte ID indexes its [byte] value
    pub fn byte_level() -> Self {
        let mut token_bytes: Vec<Vec<u8>> = Vec::with_capacity(256);

        for i in 0u8..=255 {
            token_bytes.push(vec![i]);
        }

        Self { token_bytes }
    }

    // return the number of tokens in the current vocabulary
    pub fn len(&self) -> usize {
        self.token_bytes.len()
    }

    // get the bytes represented by a token ID
    pub fn token_bytes(&self, id: TokenId) -> Option<&[u8]> {
        self.token_bytes.get(id).map(Vec::as_slice)
    }

    // Merge two existing tokens and assign the result a new ID
    pub fn add_merged_token(
        &mut self,
        left: TokenId,
        right: TokenId,
    ) -> Option<TokenId> {
        let left_bytes = self.token_bytes.get(left)?.clone();
        let right_bytes = self.token_bytes.get(right)?.clone();

        let mut merged = left_bytes;
        merged.extend_from_slice(&right_bytes);

        // New tokens are always assigned the next available ID
        let new_id = self.token_bytes.len();
        self.token_bytes.push(merged);

        Some(new_id)
    }
}
