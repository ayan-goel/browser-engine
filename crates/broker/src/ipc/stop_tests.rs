use super::contract::{Contract, TOTAL};
use super::launch::{Child, nonblocking};
use super::wire::Id;
use super::worker::Worker;
use super::{Budget, Cleanup, Error, Process, Subresource, Tab};
use std::cell::Cell;
use std::io::{self, Read, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::ExitStatus;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

const PAGE: &str = "https://fixture.test/color.html";

#[test]
fn stop_and_expiry_interrupt_full_writes_and_partial_reads() {
    let _guard = super::launch::PIPE_OBSERVATION.lock().unwrap();
    for writing in [true, false] {
        for cancel in [true, false] {
            blocked(writing, cancel);
        }
    }
}

fn blocked(writing: bool, cancel: bool) {
    let (mut peer, mut input) = io::pipe().unwrap();
    let (output, mut sender) = io::pipe().unwrap();
    nonblocking(&input).unwrap();
    nonblocking(&output).unwrap();
    if writing {
        // Pipe capacity differs by OS. Fill even the last partial block
        // so the header cannot make progress on either runner.
        for block in [&[0; 4096][..], &[0][..]] {
            loop {
                match input.write(block) {
                    Ok(n) => assert!(n > 0),
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                    Err(e) => panic!("{e}"),
                }
            }
        }
    } else {
        sender.write_all(b"BR").unwrap();
    }

    // Keep both peer ends open through retirement. Neither EOF nor
    // a successful kill can rescue a blocking transfer in this fixture.
    let process = Process::scripted([
        Err(io::ErrorKind::PermissionDenied.into()),
        Ok(Some(ExitStatus::from_raw(0))),
    ]);
    let worker = Worker {
        id: Id::first(Contract::Fixture, 1, 1).unwrap(),
        child: Child {
            input,
            output,
            process,
        },
        remaining: TOTAL,
    };
    let stop = AtomicBool::new(false);
    let observed = Cell::new(false);
    let mut budget = Budget::new(&stop);
    let deadline = budget.deadline;
    // Force the transition only after the kernel actually refused I/O.
    // No sleep or thread scheduling assumption determines the result.
    let interrupt = |direction| {
        assert_eq!(direction, writing);
        assert!(!observed.replace(true));
        if cancel {
            stop.store(true, Ordering::Release);
            deadline
        } else {
            Instant::now()
        }
    };
    budget.blocked = Some(&interrupt);
    let mut tab = Tab::new(1, Path::new("/controlled")).unwrap();
    let error = tab.test_exchange(worker, PAGE, budget).err().unwrap();
    assert!(observed.get());
    assert_eq!(
        error,
        Error::Cleanup {
            operation: Some(Box::new(if cancel {
                Error::Cancelled
            } else {
                Error::Timeout
            })),
            failure: Cleanup::Wait(io::ErrorKind::PermissionDenied),
        }
    );
    assert!(tab.occupied());
    assert!(tab.terminal(1).is_none());
    assert!(!tab.expects([1, 1, 2]));
    assert_eq!(
        tab.fetch(1, Subresource::Image, "x", &stop).err(),
        Some(Error::Stale)
    );
    assert_eq!(tab.navigate(1, PAGE, &stop).err(), Some(Error::Stale));

    // Both host ends must already be closed despite the failed wait.
    nonblocking(&peer).unwrap();
    let mut bytes = Vec::new();
    peer.read_to_end(&mut bytes).unwrap();
    if writing {
        assert!(bytes.iter().all(|&b| b == 0));
    } else {
        assert_eq!(
            Id::first(Contract::Fixture, 1, 1)
                .unwrap()
                .read_request(&bytes[..])
                .unwrap()
                .1,
            PAGE
        );
    }
    assert_eq!(
        sender.write(b"late").unwrap_err().kind(),
        io::ErrorKind::BrokenPipe
    );
    tab.close().unwrap();
    assert!(!tab.occupied());
    assert!(tab.terminal(1).unwrap().status.success());
    tab.close().unwrap();
}

#[test]
fn cleanup_evidence_is_local_and_cannot_be_omitted_or_sent() {
    let failure = Error::Cleanup {
        operation: Some(Box::new(Error::Missing)),
        failure: Cleanup::Pending,
    };
    assert!(!failure.local());
    assert!(!failure.can_omit_resource());
    let mut bytes = Vec::new();
    let id = Id::first(Contract::Fixture, 1, 1).unwrap().next().unwrap();
    assert!(matches!(
        id.write_reply(&mut bytes, Some(Subresource::Image), Err(failure)),
        Err(Error::Cleanup { .. })
    ));
    assert!(bytes.is_empty());
}
