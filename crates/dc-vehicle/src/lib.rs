//! Vehicle model of Du Corre.
//!
//! The real model (engine, gearbox, tyres, suspension) arrives in phase 1.
//! The crate exists now so the workspace layout and the dependency on
//! `dc-core` are fixed before any vehicle code depends on them.

pub use dc_core::frame;

#[cfg(test)]
mod tests {
    #[test]
    fn shares_the_core_frame() {
        assert_eq!(super::frame::FORWARD.z, -1.0);
    }
}
