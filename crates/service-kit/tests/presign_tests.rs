use std::time::Duration;

use service_kit::storage::{S3StorageConfig, presign_get, presign_get_pdf};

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

fn pdf_url(name: &str) -> Result<reqwest::Url, Box<dyn std::error::Error>> {
    let config = S3StorageConfig {
        endpoint: "https://examplebucket.s3.amazonaws.com".to_owned(),
        region: "us-east-1".to_owned(),
        bucket: String::new(),
        access_key_id: "AKIAIOSFODNN7EXAMPLE".to_owned(),
        secret_access_key: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".to_owned(),
    };
    let now = "2013-05-24T00:00:00Z".parse()?;
    let url = presign_get_pdf(&config, "brosur.pdf", name, Duration::from_hours(24), now)?;
    Ok(url.parse()?)
}

fn disposition(name: &str) -> Result<String, Box<dyn std::error::Error>> {
    pdf_url(name)?
        .query_pairs()
        .find(|(field, _)| field == "response-content-disposition")
        .map(|(_, value)| value.into_owned())
        .ok_or_else(|| "missing disposition".into())
}

#[test]
fn signs_the_name_of_a_pdf_like_an_independent_signer() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        pdf_url("Kalender 2027 é.pdf")?.as_str(),
        "https://examplebucket.s3.amazonaws.com/brosur.pdf?X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=AKIAIOSFODNN7EXAMPLE%2F20130524%2Fus-east-1%2Fs3%2Faws4_request&X-Amz-Date=20130524T000000Z&X-Amz-Expires=86400&X-Amz-SignedHeaders=host&response-content-disposition=inline%3B%20filename%3D%22Kalender%202027%20_.pdf%22%3B%20filename%2A%3DUTF-8%27%27Kalender%25202027%2520%25C3%25A9.pdf&X-Amz-Signature=6f9eea4fa15feb93dfb391d7a7c85af54afdcdcb09c54c65dfdf7b0e60653898"
    );
    Ok(())
}

#[test]
fn cleans_the_name_of_a_pdf() -> Result<(), Box<dyn std::error::Error>> {
    for (name, plain, encoded) in [
        ("sk.pdf", "sk.pdf", "sk.pdf"),
        ("SK.PDF", "SK.pdf", "SK.pdf"),
        ("sk.pdf.exe", "sk.pdf.exe.pdf", "sk.pdf.exe.pdf"),
        ("a\"b/c\\d\r\ne.pdf", "a_b_c_d__e.pdf", "a_b_c_d__e.pdf"),
        ("a\u{2028}b\u{202e}c\u{0}.pdf", "a_b_c_.pdf", "a_b_c_.pdf"),
        ("50%.pdf", "50_.pdf", "50%25.pdf"),
        ("a'(b)*.pdf", "a'(b)*.pdf", "a%27%28b%29%2A.pdf"),
        ("", "document.pdf", "document.pdf"),
        (" .pdf", "document.pdf", "document.pdf"),
    ] {
        assert_eq!(
            disposition(name)?,
            format!("inline; filename=\"{plain}\"; filename*=UTF-8''{encoded}"),
            "{name:?}"
        );
    }
    Ok(())
}

#[test]
fn limits_the_length_of_the_name_of_a_pdf() -> Result<(), Box<dyn std::error::Error>> {
    let kept = "é".repeat(100);
    for length in [100, 101, 5_000] {
        let header = disposition(&format!("{}.pdf", "é".repeat(length)))?;
        assert_eq!(
            header,
            format!(
                "inline; filename=\"{}.pdf\"; filename*=UTF-8''{}.pdf",
                "_".repeat(100),
                kept.replace('é', "%C3%A9")
            )
        );
    }
    Ok(())
}
