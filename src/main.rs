use bpe0::bytes::text_to_bytes;

fn main() {
    let text = "Hello 😊";

    let bytes = text_to_bytes(text);

    println!("{:?}", bytes);
}