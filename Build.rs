//! # Document::Build: bake the crate version
//!
//! ## What this is
//!
//! Emits `CARGO_PKG_VERSION` from the manifest's own version.
//!
//! ## What it refuses
//!
//! - A silent manifest: an unreadable or unparsable `Cargo.toml` panics with
//!   the reason.

use serde::Deserialize;

#[derive(Deserialize)]
struct Manifest {
	package:Package,
}

#[derive(Deserialize)]
struct Package {
	version:String,
}

fn main() {
	println!("cargo:rerun-if-changed=Cargo.toml");

	println!(
		"cargo:rustc-env=CARGO_PKG_VERSION={}",
		toml::from_str::<Manifest>(
			&std::fs::read_to_string("Cargo.toml").expect("Cannot Cargo.toml.")
		)
		.expect("Cannot toml.")
		.package
		.version
	);
}
