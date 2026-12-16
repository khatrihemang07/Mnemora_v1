//! Makes Reflections for real over a copy of the Sandbox's seeded data and writes what the Model
//! wrote: `cargo run -p mnemora-app --features seed --example ai_reflect -- --out <folder>`. It
//! needs the `seed` feature, which keeps the harness out of the app.

#[cfg(feature = "seed")]
fn main() {
    std::process::exit(mnemora_lib::ai_qa::run_reflect_cli(
        std::env::args().skip(1),
    ));
}

#[cfg(not(feature = "seed"))]
fn main() {
    eprintln!(
        "ai_reflect needs the seed feature: cargo run -p mnemora-app --features seed --example ai_reflect"
    );
    std::process::exit(2);
}
