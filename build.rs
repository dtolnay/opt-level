use std::env;
use std::fs;
use std::path::Path;

fn opt_level() -> char {
    let s = env::var("OPT_LEVEL").expect("The `OPT_LEVEL` env is not set!");
    let mut chars = s.chars();
    let level = chars.next().expect("The `OPT_LEVEL` env is empty!");
    assert!(['0', '1', '2', '3', 's', 'z'].contains(&level), "Invalid value for opt-level!");

    // Opt levels are always represented by a single char;
    // if a variable contains more than one char, something has gone wrong.
    assert!(chars.next().is_none());
    level
}

fn main() {
    let out_dir = env::var_os("OUT_DIR")
        .expect("The `OUT_DIR` env is not set!");

    let dest_path = Path::new(&out_dir).join("opt-level");
    let level = opt_level();

    fs::write(dest_path, level.to_string())
        .expect("Failed to create the file");

    println!("cargo:rerun-if-env-changed=OPT_LEVEL");
}
