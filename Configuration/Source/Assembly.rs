//! # Document::Assembly: the Document Element's Materia assembly
//!
//! ## What this is
//!
//! The `Materia::Assembly` for Document: the materials it implements and the
//! provider keys it requires and provides.
//!
//! ## Why it exists
//!
//! Every Element is an assembly over Materials. Naming them here lets the
//! backplane fold Document into the same graph as every other Element.
//!
//! ## What it refuses
//!
//! - A material whose Operation is outside its Division.
//! - An assembly with an unnamed material or a duplicate key.

use Backplane::{Backplane as Graph_Type, Connection, Edge, Node};
use Materia::{Assembly as Declaration_Type, Catalogue::Division, Material};

/// The materials Document implements.
pub fn Materials() -> Vec<Material> {
	vec![Material::New(
		"Document",
		Division::Notation,
		"Encode",
		"file",
		"text",
	)]
}

/// The Division/Operation address of each material Document implements.
pub fn Addresses() -> Vec<String> {
	Materials().iter().filter_map(|Each| Each.Address()).collect()
}

/// Document's assembly over its materials.
pub fn Declaration() -> Declaration_Type {
	let mut Out = Declaration_Type::New("Document");

	for Each in Materials() {
		Out.Material(&Each.Name);
	}

	Out.Provide("document");

	Out
}

/// Fold Document's assembly into a backplane graph.
pub fn Graph() -> Result<Graph_Type, String> {
	let mut Nodes = vec![Node::Assembly("Document".to_string())];

	let mut Connections = Vec::new();

	for Each in Materials() {
		Each.Check()?;

		Nodes.push(Node::Material(Each.Name.clone()));

		Connections.push(Connection::New(
			Node::Assembly("Document".to_string()),
			Edge::Uses,
			Node::Material(Each.Name),
		));
	}

	let Declaration = Declaration();

	for Key in &Declaration.Requires {
		Nodes.push(Node::Provider(Key.clone()));

		Connections.push(Connection::New(
			Node::Assembly("Document".to_string()),
			Edge::Requires,
			Node::Provider(Key.clone()),
		));
	}

	for Key in &Declaration.Provides {
		Nodes.push(Node::Provider(Key.clone()));

		Connections.push(Connection::New(
			Node::Assembly("Document".to_string()),
			Edge::Provides,
			Node::Provider(Key.clone()),
		));
	}

	let Out = Graph_Type::Fold(Nodes, Connections)
		.map_err(|Why| Why.Text())?;

	Out.Validate()?;

	Ok(Out)
}