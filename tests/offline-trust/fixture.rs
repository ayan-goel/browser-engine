use super::{AMAZON, Chain, Error, Identity, TUBITAK, Trust};
use rustls_pki_types::CertificateDer;

#[test]
fn export_verified_path() {
    let identity = AMAZON.identity();
    let selected = AMAZON.verify(&identity, AMAZON.at).unwrap();
    // Compile the same relative path as the reviewed material even on
    // the empty public build, so an incomplete test workspace fails here.
    let root = CertificateDer::from_slice(include_bytes!(
        "../../../../../tests/ct-reference/amazon-root-ca-3.der"
    ));
    assert_eq!(webpki::anchor_from_trusted_cert(&root).unwrap(), selected);

    // Refuse incomplete paths here. Passing them on could invite the system
    // evaluator to search for substitute certificates.
    for issuers in [&[][..], TUBITAK.intermediates] {
        let changed = Chain {
            intermediates: issuers,
            ..AMAZON
        };
        assert_eq!(
            changed.verify(&identity, AMAZON.at),
            Err(Error::UnknownIssuer)
        );
    }
    let wrong = Identity::new("wrong.invalid", Trust::Mozilla).unwrap();
    assert!(matches!(
        AMAZON.verify(&wrong, AMAZON.at),
        Err(Error::CertNotValidForName(_))
    ));
    let expired = AMAZON.not_after + 1;
    assert!(matches!(
        AMAZON.verify(&identity, expired),
        Err(Error::CertExpired { .. })
    ));

    // Only the single supplied issuer can link this leaf to the selected
    // anchor. Carry the same checked instant, DNS name and bytes into Swift.
    let [issuer] = AMAZON.intermediates else {
        panic!("expected exactly one intermediate");
    };
    let source = format!(
        "let host = {:?}\nlet instant = {}\nlet expired = {}\nlet chain: [[UInt8]] = [{:?}, {:?}, {:?}]\n",
        AMAZON.host,
        AMAZON.at,
        expired,
        AMAZON.leaf,
        issuer.as_ref(),
        root.as_ref()
    );
    std::fs::write(std::env::var_os("CHECKED_FIXTURE").unwrap(), source).unwrap();
}
