//! The police of Du Corre. The rules come first: what a patrol notices
//! (`Watch`), what it is worth (`Offence`), and the pursuit from the first siren
//! to the ticket or the escape (`Pursuit`). Then the driving: `Chaser` is one
//! more `Driver` for the same `Vehicle` as everybody else's, and `Trail` and
//! `Posts` say where to go. Nothing here knows about Godot.

mod chaser;
mod offence;
mod posts;
mod pursuit;
mod trail;
mod watch;
mod way_out;

pub use chaser::{Chaser, FEELER_RAD, FEELERS, Quarry, Role};
pub use offence::{MOST_TIMES, Offence, Tally};
pub use posts::{Post, Posts, way_to};
pub use pursuit::{MOST_LEVEL, News, Phase, Pursuit, Scene};
pub use trail::Trail;
pub use watch::{Doings, Watch};
pub use way_out::Cordon;
