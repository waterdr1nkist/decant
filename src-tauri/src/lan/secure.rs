//! Who this PC is to the devices nearby, and how what's said stays between the two. Everybody has a certificate of their own making, and is known by its
//! SHA-256: that's what LocalSend calls a fingerprint. Decant makes a new one every time it's started, so there's no key on the disk to take.

use crate::proc::Res;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{ring, verify_tls12_signature, verify_tls13_signature, CryptoProvider};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName, UnixTime};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::{CertificateError, ClientConfig, DigitallySignedStruct, DistinguishedName, Error, ServerConfig, SignatureScheme};
use sha2::{Digest, Sha256};
use std::sync::{Arc, OnceLock};

pub struct Me { pub fingerprint: String, pub server: Arc<ServerConfig>, cert: CertificateDer<'static>, key: PrivateKeyDer<'static>, provider: Arc<CryptoProvider> }

pub fn hex(b: &[u8]) -> String { b.iter().map(|b| format!("{b:02X}")).collect() }
pub fn fingerprint(cert: &CertificateDer) -> String { hex(&Sha256::digest(cert)) }

fn odd(e: impl std::fmt::Display) -> String { format!("Couldn't set up a safe connection: {e}") }

impl Me {
    /// Made when it's first needed, which is never for somebody who doesn't send or receive.
    pub fn get() -> Res<Arc<Me>> {
        static ME: OnceLock<Arc<Me>> = OnceLock::new();
        if let Some(me) = ME.get() { return Ok(me.clone()) }
        let me = Arc::new(Me::new()?);
        Ok(ME.get_or_init(|| me).clone())
    }
    pub fn new() -> Res<Me> {
        let key = rcgen::KeyPair::generate().map_err(odd)?;
        let mut about = rcgen::CertificateParams::default();
        about.distinguished_name = rcgen::DistinguishedName::new();
        // What every LocalSend says. Nobody looks at it.
        about.distinguished_name.push(rcgen::DnType::CommonName, "LocalSend User");
        let cert = about.self_signed(&key).map_err(odd)?.der().clone();
        let key = PrivateKeyDer::try_from(key.serialize_der()).map_err(odd)?;
        // Said to be old because it has nothing against the quantum computers of the future yet. Neither has LocalSend itself, which uses the same one.
        #[allow(deprecated)]
        let provider = Arc::new(ring::default_provider());
        let server = ServerConfig::builder_with_provider(provider.clone()).with_safe_default_protocol_versions().map_err(odd)?
            .with_client_cert_verifier(Arc::new(Known { provider: provider.clone(), only: None })).with_single_cert(vec![cert.clone()], key.clone_key()).map_err(odd)?;
        Ok(Me { fingerprint: fingerprint(&cert), server: Arc::new(server), cert, key, provider })
    }
    /// For talking to a device. With `only`, to that one and nobody who says they are.
    pub fn client(&self, only: Option<&str>) -> Res<Arc<ClientConfig>> {
        Ok(Arc::new(ClientConfig::builder_with_provider(self.provider.clone()).with_safe_default_protocol_versions().map_err(odd)?
            .dangerous().with_custom_certificate_verifier(Arc::new(Known { provider: self.provider.clone(), only: only.map(str::to_uppercase) }))
            .with_client_auth_cert(vec![self.cert.clone()], self.key.clone_key()).map_err(odd)?))
    }
    fn random<const N: usize>(&self) -> Res<[u8; N]> {
        let mut b = [0; N];
        self.provider.secure_random.fill(&mut b).map_err(|_| odd("no random numbers"))?;
        Ok(b)
    }
    /// A word nobody can guess.
    pub fn token(&self) -> Res<String> { Ok(hex(&self.random::<16>()?)) }
    /// Six digits, each code as likely as any other.
    pub fn pin(&self) -> Res<String> {
        loop {
            let n = u32::from_le_bytes(self.random()?);
            if n < u32::MAX - u32::MAX % 1_000_000 { return Ok(format!("{:06}", n % 1_000_000)) }
        }
    }
}

/// Nobody vouches for these certificates, so there's only one thing to check: that whoever shows one also has its key, and, if it's known already
/// who it should be, that it's them. Names and addresses don't matter.
#[derive(Debug)]
struct Known { provider: Arc<CryptoProvider>, only: Option<String> }
impl Known {
    fn is(&self, cert: &CertificateDer) -> Result<(), Error> {
        match &self.only { Some(o) if *o != fingerprint(cert) => Err(Error::InvalidCertificate(CertificateError::ApplicationVerificationFailure)), _ => Ok(()) }
    }
}
impl ServerCertVerifier for Known {
    fn verify_server_cert(&self, cert: &CertificateDer, _: &[CertificateDer], _: &ServerName, _: &[u8], _: UnixTime) -> Result<ServerCertVerified, Error> { self.is(cert).map(|()| ServerCertVerified::assertion()) }
    fn verify_tls12_signature(&self, said: &[u8], cert: &CertificateDer, by: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> { verify_tls12_signature(said, cert, by, &self.provider.signature_verification_algorithms) }
    fn verify_tls13_signature(&self, said: &[u8], cert: &CertificateDer, by: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> { verify_tls13_signature(said, cert, by, &self.provider.signature_verification_algorithms) }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> { self.provider.signature_verification_algorithms.supported_schemes() }
}
impl ClientCertVerifier for Known {
    /// A device that shows none can still ask. It just can't say that it's one it isn't.
    fn client_auth_mandatory(&self) -> bool { false }
    fn root_hint_subjects(&self) -> &[DistinguishedName] { &[] }
    fn verify_client_cert(&self, cert: &CertificateDer, _: &[CertificateDer], _: UnixTime) -> Result<ClientCertVerified, Error> { self.is(cert).map(|()| ClientCertVerified::assertion()) }
    fn verify_tls12_signature(&self, said: &[u8], cert: &CertificateDer, by: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> { verify_tls12_signature(said, cert, by, &self.provider.signature_verification_algorithms) }
    fn verify_tls13_signature(&self, said: &[u8], cert: &CertificateDer, by: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> { verify_tls13_signature(said, cert, by, &self.provider.signature_verification_algorithms) }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> { self.provider.signature_verification_algorithms.supported_schemes() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn everybody_is_somebody_else() {
        let (a, b) = (Me::new().unwrap(), Me::new().unwrap());
        assert!(a.fingerprint != b.fingerprint && a.fingerprint.len() == 64 && a.fingerprint.bytes().all(|c| matches!(c, b'0'..=b'9' | b'A'..=b'F')));
        assert_ne!(a.token().unwrap(), a.token().unwrap());
        let pins: std::collections::HashSet<String> = (0..50).map(|_| a.pin().unwrap()).collect();
        assert!(pins.len() > 45 && pins.iter().all(|p| p.len() == 6 && p.bytes().all(|c| c.is_ascii_digit())));
    }
}
