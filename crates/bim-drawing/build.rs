use std::{
    fs,
    path::{Path, PathBuf},
};
fn sources(path: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(path).expect("crate sources") {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, files)
        } else {
            files.push(path);
        }
    }
}
fn main() {
    // A reproducible source fingerprint distinguishes unreleased development builds.
    // This is a generation label, not a cryptographic integrity check.
    let mut files = vec![PathBuf::from("Cargo.toml"), PathBuf::from("build.rs")];
    sources(Path::new("src"), &mut files);
    files.sort();
    let mut hash = 0xcbf29ce484222325u64;
    for file in files {
        println!("cargo:rerun-if-changed={}", file.display());
        for b in file
            .to_string_lossy()
            .bytes()
            .chain([0])
            .chain(fs::read(&file).unwrap())
        {
            hash = (hash ^ u64::from(b)).wrapping_mul(0x100000001b3);
        }
    }
    println!(
        "cargo:rustc-env=BIM_DRAWING_BUILD_REVISION={}-{:016x}",
        env!("CARGO_PKG_VERSION"),
        hash
    );
}
