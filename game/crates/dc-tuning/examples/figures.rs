//! Prints what each part does to the hatch, to balance the catalog:
//! `cargo run -p dc-tuning --example figures`.

use dc_tuning::{Catalog, Figures, Garage, Group, Slot};
use dc_vehicle::VehicleSpec;

const HATCH: &str = include_str!("../../../data/cars/hatch.toml");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let garage = Garage::new(Catalog::shipped()?, VehicleSpec::from_toml(HATCH)?, "hatch");
    println!(
        "{:32} {:>5} {:>6} {:>5} {:>6} {:>5} {:>5} {:>5} {:>5} {:>5} {:>4}",
        "part", "cv", "Nm", "kg", "0-100", "km/h", "100-0", "dry", "wet", "fast", "rate"
    );
    show("(stock)", &garage.figures()?);
    let felt = |slot: &&Slot| matches!(slot.group(), Group::Mechanics | Group::Body);
    for &slot in Slot::ALL.iter().filter(felt) {
        for part in garage.catalog().of(slot) {
            show(&part.id, &garage.figures_with(slot, Some(&part.id))?);
        }
    }
    Ok(())
}

fn show(name: &str, f: &Figures) {
    println!(
        "{name:32} {:5.0} {:6.1} {:5.0} {:6.2} {:5.0} {:5.1} {:5.2} {:5.2} {:5.2} {:4}",
        f.power_cv,
        f.torque_nm,
        f.mass_kg,
        f.sprint_s,
        f.top_kmh,
        f.stop_m,
        f.corner_dry_g,
        f.corner_wet_g,
        f.corner_fast_g,
        f.rating()
    );
}
