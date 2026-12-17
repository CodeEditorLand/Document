//! # Document::Binary: the binary tree
//!
//! ## What this is
//!
//! The single relation the crate's binary needs: `Document`, the clap entry
//! point.
//!
//! ## What it refuses
//!
//! - A second binary: one `main` in the tree.
//!
//! Implementation detail: `Binary/Document.rs` is also the `[[bin]]` target
//! path in `Configuration/Cargo.toml`, so the unary child directory is the
//! binary target and is kept.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Document;
