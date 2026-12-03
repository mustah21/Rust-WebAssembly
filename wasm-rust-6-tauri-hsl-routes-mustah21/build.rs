//! Exposes `VITE_HSL_API_KEY` from `.env` to the compiler.

use std::{env, fs};

fn main() {
    println!("cargo:rerun-if-changed=.env");
    println!("cargo:rerun-if-env-changed=VITE_HSL_API_KEY");
    if env::var("VITE_HSL_API_KEY").is_ok() {
        return;
    }
    let Ok(contents) = fs::read_to_string(".env") else {
        return;
    };
    for line in contents.lines() {
        if let Some(value) = line.trim().strip_prefix("VITE_HSL_API_KEY=") {
            let value = value.trim().trim_matches('"').trim_matches('\'');
            println!("cargo:rustc-env=VITE_HSL_API_KEY={value}");
        }
    }
}
