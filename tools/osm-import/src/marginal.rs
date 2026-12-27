//! What the streets of the Marginal Pinheiros and of Faria Lima have of their own.
//! `docs/marginal-pinheiros.md` has the measures and where they come from.

use crate::streets::Edge;

/// Sidewalks as they are, m: the class of a street says little about them here.
const SIDEWALKS: [(&str, f64); 8] = [
    ("Avenida Brigadeiro Faria Lima", 5.0),
    ("Avenida Presidente Juscelino Kubitschek", 4.0),
    ("Avenida das Nações Unidas", 3.0),
    ("Avenida Magalhães de Castro", 2.6),
    ("Avenida Doutora Ruth Cardoso", 3.0),
    ("Avenida Cidade Jardim", 3.5),
    ("Avenida dos Bandeirantes", 2.6),
    ("Rua Hungria", 2.6),
];

/// Width of the sidewalk of a street that has one of its own. An expressway has
/// the strip its walls of concrete stand on.
pub fn sidewalk(e: &Edge) -> Option<f64> {
    if e.express {
        return Some(0.95);
    }
    let named = |(name, _): &&(&str, f64)| *name == e.name;
    let own = SIDEWALKS.iter().find(named).map(|(_, wide)| *wide);
    own.filter(|_| !e.link && !e.bridge)
}
