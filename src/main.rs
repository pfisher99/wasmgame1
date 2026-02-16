#[cfg(target_arch = "wasm32")]
fn main() {
    println!("Build this project for WebAssembly and serve ./www for gameplay.");
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    println!("This crate is web-first. Build native binaries only for utility/testing.");
}
