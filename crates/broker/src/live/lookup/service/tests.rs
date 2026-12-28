use super::*;

// The service answers localhost from this machine's own records. The
// LocalOnly scope guarantees that neither case can produce traffic.
#[test]
fn the_real_service_returns_both_local_families() {
    let wait = Duration::from_secs(5);
    let found = addresses("localhost", Scope::LocalOnly, wait, &|| false).unwrap();
    assert!(found.contains(&Ipv4Addr::LOCALHOST.into()));
    assert!(found.contains(&Ipv6Addr::LOCALHOST.into()));
    // The pin that follows a lookup would refuse every one of these.
    assert!(!found.iter().any(|&ip| resources::permits_peer(ip)));
}

#[test]
fn a_stop_interrupts_a_lookup_before_it_answers() {
    let start = Instant::now();
    let name = "no-record.browser-engine.invalid";
    let wait = Duration::from_secs(5);
    let error = addresses(name, Scope::LocalOnly, wait, &|| true).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Interrupted);
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[test]
fn an_absent_local_name_completes_both_families_without_timing_out() {
    // The SDK guarantees a negative answer for a missing LocalOnly name
    // with ReturnIntermediates. No packet can leave the machine.
    let wait = Duration::from_secs(2);
    let missing = addresses(
        "no-record.browser-engine.invalid",
        Scope::LocalOnly,
        wait,
        &|| false,
    );
    assert_eq!(missing.unwrap_err().kind(), ErrorKind::NotFound);
}
