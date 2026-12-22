use rcgen::{
    BasicConstraints, CertificateParams, DistinguishedName, DnType, ExtendedKeyUsagePurpose, IsCa,
    KeyPair,
};
use rustls::{ServerConfig, ServerConnection, pki_types::PrivatePkcs8KeyDer};
use tls::{Authenticated, Error, Handshake, record_len};

pub const NAME: &str = "fixture.test";

pub struct Peer {
    pub server: ServerConnection,
    pub root: Vec<u8>,
}

impl Peer {
    pub fn new(expired: bool, alpn: bool) -> Self {
        Self::with_chain(expired, alpn, ExtendedKeyUsagePurpose::ServerAuth, true)
    }

    pub fn with_chain(
        expired: bool,
        alpn: bool,
        usage: ExtendedKeyUsagePurpose,
        include_issuer: bool,
    ) -> Self {
        // Generate fresh keys only in memory. The fixture never trusts a system CA.
        let ca_key = KeyPair::generate().unwrap();
        let mut ca = CertificateParams::default();
        ca.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        ca.distinguished_name = DistinguishedName::new();
        ca.distinguished_name.push(DnType::CommonName, "Fixture CA");
        let ca = ca.self_signed(&ca_key).unwrap();
        let issuer_key = KeyPair::generate().unwrap();
        let mut issuer = CertificateParams::default();
        issuer.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
        issuer.distinguished_name = DistinguishedName::new();
        issuer
            .distinguished_name
            .push(DnType::CommonName, "Fixture issuer");
        let issuer = issuer.signed_by(&issuer_key, &ca, &ca_key).unwrap();
        let key = KeyPair::generate().unwrap();
        let mut leaf = CertificateParams::new(vec![NAME.into()]).unwrap();
        // Fixed historical expiry keeps the negative case independent of local time zones.
        if expired {
            leaf.not_after = rcgen::date_time_ymd(2001, 1, 1);
        }
        leaf.extended_key_usages.push(usage);
        let leaf = leaf.signed_by(&key, &issuer, &issuer_key).unwrap();
        let mut chain = vec![leaf.der().clone()];
        if include_issuer {
            chain.push(issuer.der().clone());
        }
        #[expect(
            deprecated,
            reason = "The offline peer exercises only the classical P-256 profile."
        )]
        let mut config =
            ServerConfig::builder_with_provider(rustls::crypto::ring::default_provider().into())
                .with_protocol_versions(&[&rustls::version::TLS13])
                .unwrap()
                .with_no_client_auth()
                .with_single_cert(chain, PrivatePkcs8KeyDer::from(key.serialize_der()).into())
                .unwrap();
        if alpn {
            config.alpn_protocols.push(b"http/1.1".to_vec());
        }
        // Small records exercise encrypted handshake fragmentation.
        config.max_fragment_size = Some(256);
        config.send_tls13_tickets = 0;
        Self {
            server: ServerConnection::new(config.into()).unwrap(),
            root: ca.der().to_vec(),
        }
    }

    pub fn deliver(&mut self, mut bytes: &[u8]) {
        while !bytes.is_empty() {
            assert!(self.server.read_tls(&mut bytes).unwrap() > 0);
            self.server.process_new_packets().unwrap();
        }
    }

    pub fn outgoing(&mut self) -> Vec<Vec<u8>> {
        let mut bytes = vec![];
        while self.server.wants_write() {
            assert!(self.server.write_tls(&mut bytes).unwrap() > 0);
        }
        let mut records = Vec::new();
        let mut rest = bytes.as_slice();
        while !rest.is_empty() {
            let len = record_len(rest).unwrap();
            records.push(rest[..len].to_vec());
            rest = &rest[len..];
        }
        records
    }

    pub fn connect(&mut self, host: &str) -> Result<Authenticated, Error> {
        let (mut client, hello) = Handshake::start(host, &self.root)?;
        self.deliver(&hello);
        let mut result = None;
        for record in self.outgoing() {
            result = client.receive(&record)?;
        }
        let authenticated = result.expect("expected client Finished");
        self.deliver(&authenticated.finished);
        assert!(!self.server.is_handshaking());
        assert_eq!(self.server.server_name(), Some(host));
        assert_eq!(self.server.alpn_protocol(), Some(b"http/1.1".as_slice()));
        Ok(authenticated)
    }
}
