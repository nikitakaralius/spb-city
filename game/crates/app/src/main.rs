#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    app::native::main()
}

#[cfg(target_arch = "wasm32")]
fn main() {}
