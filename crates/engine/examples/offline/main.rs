#![forbid(unsafe_code)]

mod fixtures;
mod pipeline;
#[cfg(test)]
mod tests;

use fixtures::Fixture;
use pipeline::{STAGES, measure};

fn counts(args: &[&str]) -> Result<(usize, usize), &'static str> {
    // The opt-in run stays finite even on the largest tree. At least one
    // measured observation is required to define the summary statistics.
    match args {
        [] => Ok((3, 20)),
        [warm, samples] => match (warm.parse(), samples.parse()) {
            (Ok(w @ 0..=10), Ok(n @ 1..=100)) => Ok((w, n)),
            _ => Err("expected 0–10 warm-ups and 1–100 samples"),
        },
        _ => Err("expected CASE [WARMUPS SAMPLES]"),
    }
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_unstable_by(f64::total_cmp);
    let mid = values.len() / 2;
    (values[(values.len() - 1) / 2] + values[mid]) / 2.
}

fn summary(ns: &[u128]) -> (f64, f64) {
    // Median and unscaled median absolute deviation resist scheduling
    // outliers. Retain every observation and apply no pass/fail threshold.
    let center = median(ns.iter().map(|&v| v as f64).collect());
    let spread = median(ns.iter().map(|&v| (v as f64 - center).abs()).collect());
    (center, spread)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let name = args.first().ok_or("expected CASE [WARMUPS SAMPLES]")?;
    let fixture = Fixture::load(name)?;
    let (warm, samples) = counts(&args[1..].iter().map(String::as_str).collect::<Vec<_>>())?;
    let mut reference = None;
    let mut rows = Vec::with_capacity(samples);
    println!(
        "# case={name} html_bytes={} resource_bytes={} nodes={} elements={} warmups={warm} samples={samples}",
        fixture.html.len(),
        fixture.resource_bytes(),
        fixture.nodes,
        fixture.elements,
    );
    println!("# case,phase,iteration,{}_ns", STAGES.join("_ns,"));
    for (phase, count) in [("warmup", warm), ("sample", samples)] {
        for iteration in 1..=count {
            let result = measure(&fixture, &mut reference)?;
            if phase == "sample" {
                rows.push(result.ns);
            }
            let times = result.ns.map(|t| t.to_string()).join(",");
            println!("{name},{phase},{iteration},{times}");
            if phase == "sample" && iteration == 1 {
                println!(
                    "# items={} height={} narrow_height={} derived_resize_nodes={}",
                    result.items, result.height, result.narrow_height, result.resize_nodes
                );
            }
        }
    }
    println!("# case,stage,samples,median_ns,mad_ns");
    for (index, stage) in STAGES.iter().enumerate() {
        let times: Vec<_> = rows.iter().map(|row| row[index]).collect();
        let (center, spread) = summary(&times);
        println!("{name},{stage},{samples},{center},{spread}");
    }
    Ok(())
}
