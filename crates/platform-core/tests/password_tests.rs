use argon2::password_hash::phc::PasswordHash;
use argon2::{Argon2, PasswordVerifier};
use platform_core::password::{PasswordHasher, random_password};
use platform_core::password_policy::check_password;

const PLAIN: &str = "Contoh-Sandi-Buatan-1";
const OLD_HASHES: [&str; 4] = [
    "$argon2id$v=19$m=19456,t=2,p=1$NQRGR312grywOdfKwiW68w$MLi9ZT5HUDCDiF7vOQs7XaE9w3h3jjQD3KsIwM/bsh0",
    "$argon2id$v=19$m=19456,t=2,p=1$8nv0V8K8PnpJM0y5kPt9kA$Q36nbilMJ3QzPvai1548SxgYY7niiP0qsaV5T5kS0xk",
    "$argon2id$v=19$m=19456,t=2,p=1$GIA6r4vRuCG8J1G6UN7Y8g$tMzHwrI2TXTdxdqbLJXffut4oPFddYW7ToMM0FZn3gA",
    "$argon2id$v=19$m=19456,t=2,p=1$3B843Zh/yHNuM59MSDVAsg$lCyAXErFXq2gAqmF1TRD85/BZ2QMBgPuQJgUIxstgWI",
];

fn verifies(digest: &str) -> bool {
    PasswordHash::new(digest).is_ok_and(|parsed| {
        Argon2::default()
            .verify_password(PLAIN.as_bytes(), &parsed)
            .is_ok()
    })
}

#[tokio::test]
async fn old_hashes_verify_and_new_ones_keep_the_parameters()
-> Result<(), Box<dyn std::error::Error>> {
    assert!(OLD_HASHES.iter().all(|digest| verifies(digest)));
    let digest = PasswordHasher::new(0).hash(PLAIN).await?;
    assert!(digest.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
    assert!(verifies(&digest));
    Ok(())
}

#[tokio::test]
async fn an_optional_hash_is_skipped_while_every_slot_is_taken()
-> Result<(), Box<dyn std::error::Error>> {
    let hasher = PasswordHasher::new(1);
    let (release, wait) = std::sync::mpsc::channel::<()>();
    let (taken, running) = tokio::sync::oneshot::channel();
    let busy = tokio::spawn({
        let hasher = hasher.clone();
        async move {
            hasher
                .run_bounded(move || {
                    let _ = taken.send(());
                    let _ = wait.recv();
                })
                .await
        }
    });
    running.await?;
    assert_eq!(hasher.hash_if_idle(PLAIN).await?, None);
    release.send(())?;
    busy.await??;
    let digest = hasher.hash_if_idle(PLAIN).await?.ok_or("no hash")?;
    assert!(verifies(&digest));
    Ok(())
}

#[test]
fn random_passwords_pass_the_policy() {
    let passwords: std::collections::HashSet<String> =
        (0..100).map(|_| random_password()).collect();
    assert_eq!(passwords.len(), 100);
    for password in &passwords {
        assert_eq!(password.len(), 32);
        assert_eq!(check_password(password, None), Ok(()));
    }
}
