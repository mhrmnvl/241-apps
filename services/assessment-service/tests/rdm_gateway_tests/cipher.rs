use assessment_service::modules::rdm::cipher::RdmCredentialCipher;

use crate::helpers::{PASSWORD, TestResult};

#[test]
fn cipher_roundtrip_tamper_and_nodejs_vector() -> TestResult {
    let cipher = RdmCredentialCipher::new([7_u8; 32]);
    let debug = format!("{cipher:?}");
    assert!(!debug.contains("7, 7, 7"));
    let nodejs_token = "v1.CQkJCQkJCQkJCQkJ.Wm1p5jF/RYYKTJCnNnLXRA==.VeTs9c2ZoEzHF7lNy9uR7A==";
    assert_eq!(cipher.decrypt(nodejs_token)?, PASSWORD);
    let enc = cipher.encrypt(PASSWORD)?;
    assert_eq!(cipher.decrypt(&enc)?, PASSWORD);
    let parts: Vec<&str> = enc.split('.').collect();
    assert_eq!((parts.len(), parts[0]), (4, "v1"));
    assert!(
        cipher
            .decrypt(&format!("v2.{}.{}.{}", parts[1], parts[2], parts[3]))
            .is_err()
    );
    let mut bad_ct = parts[3].to_owned();
    let replacement = if bad_ct.starts_with('A') { 'B' } else { 'A' };
    bad_ct.replace_range(0..1, &replacement.to_string());
    assert!(
        cipher
            .decrypt(&format!("v1.{}.{}.{bad_ct}", parts[1], parts[2]))
            .is_err()
    );
    assert!(cipher.decrypt("v1.only.three").is_err());
    Ok(())
}
