//! Digests, versions and the log list inside the bundle.
use super::*;
use crate::certificate::transparency::list::Refusal as Defect;

#[test]
fn every_digest_is_checked() {
    let approved = Approved::new();
    let pins: [fn(&mut Material) -> &mut [u8; 32]; 5] = [
        |m| &mut m.logs.sha256,
        |m| &mut m.issuers[0].certificate_sha256,
        |m| &mut m.issuers[0].list_sha256,
        |m| &mut m.issuers[1].certificate_sha256,
        |m| &mut m.issuers[1].list_sha256,
    ];
    let bodies: [fn(&mut Material) -> &mut &'static [u8]; 5] = [
        |m| &mut m.logs.bytes,
        |m| &mut m.issuers[0].certificate,
        |m| &mut m.issuers[0].list,
        |m| &mut m.issuers[1].certificate,
        |m| &mut m.issuers[1].list,
    ];
    for (pin, body) in pins.into_iter().zip(bodies) {
        let changed = approved.after(|material| pin(material)[31] ^= 1);
        assert_eq!(changed, evidence(Refusal::Changed));
        let changed = approved.after(|material| {
            let body = body(material);
            let mut copy = body.to_vec();
            copy[body.len() / 2] ^= 1;
            *body = leak(&copy);
        });
        assert_eq!(changed, evidence(Refusal::Changed));
    }
}

#[test]
fn a_list_below_either_earlier_version_is_refused() {
    let approved = Approved::new();
    let floor = |version, asset_version| {
        approved.after(|material| {
            material.logs.floor = Revision {
                version,
                asset_version,
            };
        })
    };
    assert_eq!(floor(524, 32), Ok(()));
    assert_eq!(floor(526, 33), evidence(Refusal::Version));
    assert_eq!(floor(525, 34), evidence(Refusal::Version));
}

#[test]
fn a_defect_in_the_list_refuses_the_bundle() {
    let approved = Approved::new();
    let good = String::from_utf8(approved.material().logs.bytes.to_vec()).unwrap();
    let with = |text: &str| approved.after(|material| material.logs = logs(text));
    assert_eq!(with(&good), Ok(()));
    let unknown = good.replace("usable", "trusted");
    assert_eq!(with(&unknown), evidence(Refusal::List(Defect::State)));
    let extra = good.replacen('{', r#"{"notice":"x","#, 1);
    assert_eq!(with(&extra), evidence(Refusal::List(Defect::Undocumented)));
}

#[test]
fn logs_that_no_longer_qualify_refuse_the_leaf() {
    let approved = Approved::new();
    let refused = |operators: &[String], failure| {
        let result = approved.after(|material| material.logs = logs(&document(operators)));
        assert_eq!(result, Err(admission::Refusal::Transparency(failure)));
    };
    let [first, second] = approved.logs.each_ref().map(|log| usable(&log.spki));
    refused(
        &[operator("One", &[first.clone(), second.clone()])],
        Failure::OneOperator,
    );
    refused(
        &[operator("One", std::slice::from_ref(&first))],
        Failure::TooFewLogs,
    );
    let rejected = second.replace("usable", "rejected");
    refused(
        &[operator("One", &[first]), operator("Two", &[rejected])],
        Failure::TooFewLogs,
    );
}
