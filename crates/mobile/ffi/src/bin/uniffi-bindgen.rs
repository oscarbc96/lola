//! `uniffi-bindgen` for the mobile pipelines: `cargo run -p lola_ffi --features cli
//! --bin uniffi-bindgen -- generate --library <lib> --language swift|kotlin`.

fn main() {
    uniffi::uniffi_bindgen_main()
}
