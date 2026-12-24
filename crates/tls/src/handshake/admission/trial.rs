//! The compiled evidence through a complete handshake with rustls.
use super::*;
use crate::certificate::Approved;

#[test]
fn only_the_trial_bundle_releases_a_session_for_the_evidenced_leaf() {
    let approved = Approved::new();
    let exchange = |trust| {
        exchange_chain(
            NAME,
            approved.presented(),
            &approved.leaf.key_pair,
            approved.root(),
            trust,
        )
    };
    exchange(Trust::Trial(approved.trial())).unwrap();
    // The same peer, leaf and instant without the compiled bundle.
    let at = Moment::check(Approved::instant()).unwrap();
    assert_eq!(exchange(Trust::Public(at)).err(), Some(Error::Certificate));
}

#[test]
fn another_name_is_refused_before_any_hello() {
    let approved = Approved::new();
    let refused = Handshake::begin("other.test", Trust::Trial(approved.trial()));
    assert_eq!(refused.err(), Some(Error::Name));
}
