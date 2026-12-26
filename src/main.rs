#[cfg(any(target_arch = "wasm32", test))]
mod search;

#[cfg(target_arch = "wasm32")]
mod app;

#[cfg(target_arch = "wasm32")]
fn main() {
    leptos::mount::mount_to_body(app::App);
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    println!("WSPRviz runs in the browser. Use `trunk serve` to preview or `trunk build --release` to build a static site.");
}
