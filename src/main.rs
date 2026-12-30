mod safe_unsafe_urandondom;

fn main() {
    let mut buf = [0u8; 32];
    if let Err(e) = safe_unsafe_urandondom::random_bytes_safer(&mut buf) {
        eprintln!("Error: {e}");
    } else {
        println!("{buf:02x?}");
    }

}