use assessment_service::modules::rdm::gateway_form::{build_multipart_upload, encode_rdm_form};
use assessment_service::modules::rdm::gateway_html::parse_login_page;
use serde_json::json;

use crate::helpers::{TestResult, fixture};

#[test]
fn form_encoding_multipart_and_html_parsing_match_legacy() -> TestResult {
    let nested = json!({
        "kirimnilai": [{ "siswa_id": "1", "rapor": "82" }],
        "selectKelas": "x"
    });
    assert_eq!(
        encode_rdm_form(nested.as_object().ok_or("map")?),
        "kirimnilai%5B0%5D%5Brapor%5D=82&kirimnilai%5B0%5D%5Bsiswa_id%5D=1&selectKelas=x"
    );
    let empties = json!({ "a": null, "c": 0, "kirimnilai": [], "tags": ["x", "y"] });
    assert_eq!(
        encode_rdm_form(empties.as_object().ok_or("map")?),
        "a=&c=0&tags%5B%5D=x&tags%5B%5D=y"
    );
    let spaces = json!({ "desc": "Sangat baik & rapi" });
    assert_eq!(
        encode_rdm_form(spaces.as_object().ok_or("map")?),
        "desc=Sangat%20baik%20%26%20rapi"
    );
    let mp = build_multipart_upload("bnd123", "nilai.xlsx", b"PK\x03\x04");
    let mp_str = String::from_utf8_lossy(&mp);
    assert!(mp_str.contains(
        "--bnd123\r\nContent-Disposition: form-data; name=\"file\"; filename=\"nilai.xlsx\""
    ));
    assert!(mp_str.contains("\r\n--bnd123--\r\n"));
    let parsed = parse_login_page(&fixture("login-page.html")).ok_or("login page")?;
    assert_eq!(
        (
            parsed.csrf_token.as_str(),
            parsed.academic_year.as_str(),
            parsed.semester.as_str()
        ),
        ("csrf-token-1", "ta-2026", "sem-1")
    );
    assert!(parse_login_page("<html>no form</html>").is_none());
    Ok(())
}
