use base64::{engine::general_purpose, Engine as _};

fn main() {
    let text = "messageencodedintobase64";
    let encoded = general_purpose::STANDARD.encode(text);
    println!("base64: {}", encoded);
}
