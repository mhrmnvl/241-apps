use std::time::Duration;

use platform_core::storage::{S3StorageConfig, presign_get};

const QUERY: &str = "X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=AKIDEXAMPLE%2F20261222%2Fap-southeast-1%2Fs3%2Faws4_request&X-Amz-Date=20261222T010203Z&X-Amz-Expires=900&X-Amz-SignedHeaders=host&X-Amz-Signature=";

#[test]
fn matches_the_urls_of_the_replaced_presigners() -> Result<(), Box<dyn std::error::Error>> {
    for (bucket, key, path, signature) in [
        (
            "media",
            "a folder/foto +1.avif",
            "media/a%20folder/foto%20%2B1.avif",
            "d0348d6625c6166d926d95ba0f420cac6951b75849abda175e8209b686aabf80",
        ),
        (
            "",
            "x.pdf",
            "x.pdf",
            "835b5c29becff3130dbeedff5f8c4fd741742d026e4448b659edf76cc19a85c1",
        ),
    ] {
        let config = S3StorageConfig {
            endpoint: "https://s3.example.test:9000/".to_owned(),
            region: "ap-southeast-1".to_owned(),
            bucket: bucket.to_owned(),
            access_key_id: "AKIDEXAMPLE".to_owned(),
            secret_access_key: "invented-secret".to_owned(),
        };
        let now = "2026-12-22T01:02:03Z".parse()?;
        assert_eq!(
            presign_get(&config, key, Duration::from_mins(15), now)?,
            format!("https://s3.example.test:9000/{path}?{QUERY}{signature}")
        );
        assert!(presign_get(&config, "/", Duration::from_mins(15), now).is_err());
    }
    Ok(())
}
