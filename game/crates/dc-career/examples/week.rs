//! Prints what the career offers on a map, day by day, to judge the pay and the
//! streets without playing.
//! Run: cargo run -p dc-career --example week -- <map folder> [x z]

use std::time::Instant;

use dc_career::{Career, Cargo, Dispatch, Period, Receipt, Rival, reais};
use dc_world::{Roads, StreetGraph};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args().skip(1);
    let folder = arguments.next().ok_or("which map folder?")?;
    let place: Vec<f32> = arguments.filter_map(|a| a.parse().ok()).collect();
    let from = [
        place.first().copied().unwrap_or(0.0),
        place.get(1).copied().unwrap_or(0.0),
    ];
    let graph = StreetGraph::decode(&std::fs::read(format!("{folder}/streets.bin"))?)
        .map_err(|e| e.to_string())?;
    let graph = Roads::from(graph);
    let (cargos, rivals) = (Cargo::shipped()?, Rival::shipped()?);
    let start = Instant::now();
    let dispatch = Dispatch::new(&graph);
    println!(
        "{} streets, stops in {:?}",
        graph.streets.len(),
        start.elapsed()
    );
    let mut career = Career::default();
    while career.day() < 8 {
        let clock = career.clock_min();
        println!(
            "\nday {} {:02}:{:02} {:?}, {}",
            career.day(),
            clock / 60,
            clock % 60,
            career.weather(),
            reais(career.balance_cents())
        );
        let start = Instant::now();
        let jobs = dispatch.deliveries(&graph, &career, &cargos, from, [1.0, 0.0]);
        let took = start.elapsed();
        for job in &jobs {
            println!(
                "  {:28} {:>7} +{:<7} {:5.0} m {:4.0} s  {} -> {}",
                job.cargo.name,
                reais(job.pay_cents),
                reais(job.tip_cents),
                job.trip.length_m,
                job.deadline_s,
                job.trip.pickup.street,
                job.trip.drop.street,
            );
        }
        println!("  ({took:?})");
        if career.period() == Period::Night {
            let start = Instant::now();
            for race in dispatch.races(&graph, &career, &rivals, from, [1.0, 0.0], None) {
                let drive = &race.course.drive;
                println!(
                    "  {}: {:.0} m, {:.1} m wide, {} -> {}",
                    race.rival.name,
                    drive.length_m,
                    drive.width_m,
                    race.course.start.street,
                    race.course.finish.street
                );
            }
            println!("  ({:?})", start.elapsed());
        }
        let pay = jobs.get(1).map(|j| (j.pay_cents, j.tip_cents / 2));
        career.finish_delivery(
            pay.map(|(pay_cents, tip_cents)| Receipt {
                pay_cents,
                tip_cents,
                late: false,
            })
            .as_ref(),
        );
    }
    Ok(())
}
