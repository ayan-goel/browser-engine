#[path = "isolated-check/delivery.rs"]
mod delivery;
#[path = "isolated-check/partial.rs"]
mod partial;
#[path = "isolated-check/policy.rs"]
mod policy;
// The driver runs only the locally built interpreter executable supplied
// by the test script. No module bytes or executable paths originate in HTML.
#[path = "../tests/support/color.rs"]
mod color;

use protocol::{Error, FixtureTab, Operation, Request};
use std::path::Path;

fn main() {
    let path = std::env::args_os().nth(1).expect("worker path");
    let worker = Path::new(&path);
    assert!(worker.is_absolute());
    let mut tab = FixtureTab::new(3, worker).unwrap();
    let old = Operation::new(3, 1, 1).unwrap();
    let new = Operation::new(3, 2, 2).unwrap();
    tab.start(
        old,
        Request {
            width: 320,
            html: b"<p>old".to_vec(),
        },
    )
    .unwrap();
    tab.cancel(old).unwrap();
    assert_eq!(tab.finish(old), Err(Error::Unauthorized));
    tab.start(
        new,
        Request {
            width: 320,
            html: b"<p>fresh".to_vec(),
        },
    )
    .unwrap();
    tab.finish(new).unwrap();
    assert_eq!(tab.frame().unwrap().runs[0].text, "fresh");
    println!("Interpreted worker cancellation and clean replacement passed");
    color::check(worker);
    let path = std::env::args_os().nth(2).expect("separate broker");
    policy::check(worker, Path::new(&path));
    partial::check(worker, Path::new(&path));
    let frame = delivery::fetch(worker, Path::new(&path));
    color::check_frame(&frame);
    println!("Broker process and interpreted renderer matched the pinned frame");
}
