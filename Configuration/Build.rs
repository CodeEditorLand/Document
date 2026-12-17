//! # Document::Build: bake the crate version
//!
//! ## What this is
//!
//! Reads `Cargo.toml`, emits `CARGO_PKG_VERSION` from the manifest's own
//! version, and declares the rerun trigger for the manifest.
//!
//! ## What it refuses
//!
//! - A silent manifest: an unreadable or unparsable `Cargo.toml` panics with
//!   the reason, because a binary carrying no version is worse than a failed
//!   build.
//!
//! Implementation detail: `Manifest` and `Package` are the deserialisation
//! shapes `main` alone reads, so they live here rather than at their own
//! addresses.

use serde::Deserialize;

#[derive(Deserialize)]
struct Manifest {
	package:Package,
}

#[derive(Deserialize)]
struct Package {
	version:String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	println!("cargo:rerun-if-changed=Cargo.toml");

	let Text = std::fs::read_to_string("Cargo.toml")?;

	let Manifest = toml::from_str::<Manifest>(&Text)?;

	println!("cargo:rustc-env=CARGO_PKG_VERSION={}", Manifest.package.version);

	Ok(())
}
