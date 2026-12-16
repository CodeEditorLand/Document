//! # Document::Binary::Document: the clap entry point
//!
//! ## What this is
//!
//! Parses the command line for the `Document` binary. The command carries no
//! subcommands yet, so nothing is dispatched.
//!
//! ## What it refuses
//!
//! - A dangling import: the previous `Library::Fn::Cache` module never existed
//!   and nothing read it.

#![allow(non_snake_case)]

use clap::Command;

fn main() {
	let Match = Command::new("Document 📄")
		.version(env!("CARGO_PKG_VERSION"))
		.author("Nikola Hristov")
		.about("Build.")
		.get_matches();

	let _ = Match;
}
