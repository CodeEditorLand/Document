//! Tests for `Document::Assembly` (the Document Element's `Materia::Assembly`
//! declaration).
//!
//! `Assembly::Graph` must fold and validate, and the declaration must pass
//! `Check` with every material carrying an address.

Backplane::Element_Assembly_Test!(DocumentLibrary, "Document");
