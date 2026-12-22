#![forbid(unsafe_code)]

// Build this check separately in an exported source tree. Writing out a
// reference frame inside the measured example would change its peak RSS.
#[path = "crates/engine/examples/offline/fixtures.rs"]
mod fixtures;
#[path = "crates/engine/examples/offline/pipeline.rs"]
mod pipeline;

use engine::css::{Computed, Length};
use engine::html::NodeId;
use fixtures::Fixture;
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let name = std::env::args().nth(1).ok_or("missing fixture")?;
    let fixture = Fixture::load(&name)?;
    let mut reference = None;
    let result = pipeline::measure(&fixture, &mut reference)?;
    assert_eq!(result.ns[..6].iter().sum::<u128>(), result.ns[6]);
    eprintln!(
        "length={} computed={} entry={}",
        size_of::<Length>(),
        size_of::<Computed>(),
        size_of::<(NodeId, Computed)>()
    );
    eprintln!(
        "# case={name} html_bytes={} resource_bytes={} nodes={} elements={}",
        fixture.html.len(),
        fixture.resource_bytes(),
        fixture.nodes,
        fixture.elements,
    );
    eprintln!(
        "# items={} height={} narrow_height={} derived_resize_nodes={}",
        result.items, result.height, result.narrow_height, result.resize_nodes
    );
    let mut output = io::stdout().lock();
    output.write_all(fixture.html.as_bytes())?;
    output.write_all(&reference.ok_or("missing frame")?)?;
    Ok(())
}
