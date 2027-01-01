//! Prints what each car does and what each part does to it, to balance the
//! catalog: `cargo run -p dc-tuning --example figures [car]`. With the path of a sheet
//! instead of a car, prints what that one would do, even before it is for sale.

use dc_tuning::{CarModel, Catalog, Figures, Garage, Group, Slot};
use dc_vehicle::VehicleSpec;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (catalog, models) = (Catalog::shipped()?, CarModel::shipped()?);
    println!(
        "{:32} {:>5} {:>6} {:>5} {:>6} {:>6} {:>5} {:>5} {:>5} {:>5} {:>5} {:>4}",
        "part", "cv", "Nm", "kg", "0-100", "nitro", "km/h", "100-0", "dry", "wet", "fast", "rate"
    );
    let car = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "hatch".to_owned());
    if car.ends_with(".toml") {
        let sheet = VehicleSpec::from_toml(&std::fs::read_to_string(&car)?)?;
        show(&sheet.name, &Figures::of(&sheet));
        return Ok(());
    }
    let mut garage = Garage::new(catalog, models, &car).ok_or("no such car")?;
    let every: Vec<String> = garage.models().iter().map(|m| m.id.clone()).collect();
    for id in &every {
        garage.drive(id);
        show(&format!("({id})"), &garage.figures()?);
    }
    garage.drive(&car);
    let felt = |slot: &&Slot| matches!(slot.group(), Group::Mechanics | Group::Body);
    for &slot in Slot::ALL.iter().filter(felt) {
        for part in garage.shelf(slot) {
            show(&part.id, &garage.figures_with(slot, Some(&part.id))?);
        }
    }
    Ok(())
}

fn show(name: &str, f: &Figures) {
    println!(
        "{name:32} {:5.0} {:6.1} {:5.0} {:6.2} {:6.2} {:5.0} {:5.1} {:5.2} {:5.2} {:5.2} {:4}",
        f.power_cv,
        f.torque_nm,
        f.mass_kg,
        f.sprint_s,
        f.sprint_nitro_s,
        f.top_kmh,
        f.stop_m,
        f.corner_dry_g,
        f.corner_wet_g,
        f.corner_fast_g,
        f.rating()
    );
}
