#[cfg(target_arch = "wasm32")]
mod browser;
fn main() {
    #[cfg(target_arch = "wasm32")]
    browser::start();
}
