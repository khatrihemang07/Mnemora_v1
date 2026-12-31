//! Tauri build script: generates context and capability schemas.

mod version;

fn main() {
    // generate_context!() embeds icons at compile time (the macOS dev Dock icon included), but
    // tauri-build doesn't track them; without this, `make icons` leaves the old icon in the binary.
    println!("cargo:rerun-if-changed=icons");
    pass_on_version();
    tauri_build::build();
}

/// The app's version, for the app to report: the crates' own stays at 0.0.0. There is no fallback,
/// so a build that cannot say its version fails.
fn pass_on_version() {
    println!("cargo:rerun-if-changed=tauri.conf.json");
    let conf = match std::fs::read_to_string("tauri.conf.json") {
        Ok(conf) => conf,
        Err(error) => panic!("could not read tauri.conf.json: {error}"),
    };
    let Some(version) = version::configured(&conf) else {
        panic!("no \"version\" in tauri.conf.json");
    };
    println!("cargo:rustc-env=MNEMORA_VERSION={version}");
}
