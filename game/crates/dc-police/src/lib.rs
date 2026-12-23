//! The police of Du Corre. The rules come first: what a patrol notices
//! (`Watch`), what it is worth (`Offence`), and the pursuit from the first siren
//! to the ticket or the escape (`Pursuit`). Then the driving: `Chaser` is one
//! more `Driver` for the same `Vehicle` as everybody else's, `squad` shares out
//! who does what, `Barrier` closes a street, and `Trail` and `Posts` say where to
//! go. Nothing here knows about Godot.

mod barrier;
mod chaser;
mod offence;
mod posts;
mod pursuit;
mod squad;
mod trail;
mod watch;
mod way_out;

pub use barrier::Barrier;
pub use chaser::{Chaser, FEELER_RAD, FEELERS, Quarry, Role};
pub use offence::{MOST_TIMES, Offence, Tally};
pub use posts::{Post, Posts, way_to};
pub use pursuit::{MOST_LEVEL, News, Phase, Pursuit, Scene};
pub use squad::{Force, Hunter, share_out};
pub use trail::Trail;
pub use watch::{Doings, Watch};
pub use way_out::Cordon;
