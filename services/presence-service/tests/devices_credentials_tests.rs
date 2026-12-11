mod common;

use axum::http::{Method, StatusCode};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use common::{TEST_PROVISIONING_TOKEN, TestHarness, TestResult, mock_introspect, send_json};
use jiff::civil::Date;
use jiff::{SignedDuration, Timestamp};
use platform_core::identity::Identity;
use platform_core::time::jakarta_tz;
use presence_service::modules::credentials::{
    CredentialLookup, CredentialStatus, PresenceSubjectType, count_active_holders,
    find_active_subject_type, find_by_code, list_active_roster_user_ids, was_valid_on_date,
};
use presence_service::modules::devices::touch_last_seen;
use presence_service::platform::profile_lookup::ProfileSummary;
use presence_service::shared::device_auth::hash_device_token;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn utc_dt(raw: &str) -> Result<Timestamp, Box<dyn std::error::Error>> {
    Ok((raw).parse::<Timestamp>()?)
}

fn d(y: i16, m: i8, day: i8) -> Result<Date, Box<dyn std::error::Error>> {
    Ok(Date::new(y, m, day)?)
}

fn make_super_admin_identity(user_id: Uuid) -> Identity {
    Identity {
        user_id: user_id.to_string(),
        identifier: "super-admin".to_owned(),
        session_id: "sess-super".to_owned(),
        roles: vec!["SUPER_ADMIN".to_owned()],
        permissions: Vec::new(),
    }
}

fn profile(user_id: Uuid, identifier: &str, name: &str, avatar: Option<&str>) -> ProfileSummary {
    ProfileSummary {
        user_id,
        identifier: identifier.to_owned(),
        is_active: true,
        name: name.to_owned(),
        avatar_storage_key: avatar.map(str::to_owned),
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn devices_register_validates_returns_token_once_and_list_filters_with_tie_breaker(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    harness
        .identity
        .grant(
            "dev-rw",
            &["presence-devices.read", "presence-devices.create"],
        )
        .await;

    let (bad_short, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/devices",
        Some("dev-rw"),
        None,
        Some(json!({ "name": "A" })),
    )
    .await?;
    assert_eq!(bad_short, StatusCode::BAD_REQUEST);

    let (bad_long_loc, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/devices",
        Some("dev-rw"),
        None,
        Some(json!({ "name": "Gerbang A", "location": "x".repeat(151) })),
    )
    .await?;
    assert_eq!(bad_long_loc, StatusCode::BAD_REQUEST);

    let (s1, b1) = send_json(
        &harness.router,
        Method::POST,
        "/presence/devices",
        Some("dev-rw"),
        None,
        Some(json!({ "name": "Gerbang Kembar", "location": "Utara 50%" })),
    )
    .await?;
    assert_eq!(s1, StatusCode::CREATED);
    let tok1 = b1["data"]["token"]
        .as_str()
        .ok_or("missing token")?
        .to_owned();
    let decoded_tok1 = URL_SAFE_NO_PAD.decode(&tok1)?;
    assert_eq!(decoded_tok1.len(), 32);
    let dev1_id = Uuid::parse_str(b1["data"]["device"]["id"].as_str().ok_or("id")?)?;
    assert_eq!(b1["data"]["device"]["name"], "Gerbang Kembar");
    assert_eq!(b1["data"]["device"]["location"], "Utara 50%");
    assert_eq!(b1["data"]["device"]["isActive"], true);
    assert!(b1["data"]["device"]["lastSeenAt"].is_null());
    assert!(b1["data"]["device"].get("token").is_none());
    assert!(b1["data"]["device"].get("tokenHash").is_none());

    let stored_hash: String =
        sqlx::query_scalar("SELECT token_hash FROM presence_devices WHERE id = $1")
            .bind(dev1_id)
            .fetch_one(&pool)
            .await?;
    assert_ne!(stored_hash, tok1);
    assert_eq!(stored_hash, hash_device_token(&tok1));

    let (s2, b2) = send_json(
        &harness.router,
        Method::POST,
        "/presence/devices",
        Some("dev-rw"),
        None,
        Some(json!({ "name": "Gerbang Kembar" })),
    )
    .await?;
    assert_eq!(s2, StatusCode::CREATED);
    let dev2_id = Uuid::parse_str(b2["data"]["device"]["id"].as_str().ok_or("id2")?)?;

    let (s3, b3) = send_json(
        &harness.router,
        Method::POST,
        "/presence/devices",
        Some("dev-rw"),
        None,
        Some(json!({ "name": "Gerbang Selatan", "location": "Selatan" })),
    )
    .await?;
    assert_eq!(s3, StatusCode::CREATED);
    let dev3_id = Uuid::parse_str(b3["data"]["device"]["id"].as_str().ok_or("id3")?)?;
    sqlx::query("UPDATE presence_devices SET is_active = false WHERE id = $1")
        .bind(dev3_id)
        .execute(&pool)
        .await?;

    let (list_status, list_body) = send_json(
        &harness.router,
        Method::GET,
        "/presence/devices?isActive=true&search=Kembar&page=1&limit=10",
        Some("dev-rw"),
        None,
        None,
    )
    .await?;
    assert_eq!(list_status, StatusCode::OK);
    assert_eq!(list_body["meta"]["total"], 2);
    let items = list_body["data"].as_array().ok_or("array")?;
    assert_eq!(items.len(), 2);
    let mut expected_pair = [dev1_id, dev2_id];
    expected_pair.sort();
    assert_eq!(items[0]["id"], expected_pair[0].to_string());
    assert_eq!(items[1]["id"], expected_pair[1].to_string());
    for item in items {
        assert!(item.get("token").is_none());
        assert!(item.get("tokenHash").is_none());
    }

    let (inactive_status, inactive_body) = send_json(
        &harness.router,
        Method::GET,
        "/presence/devices?isActive=false",
        Some("dev-rw"),
        None,
        None,
    )
    .await?;
    assert_eq!(inactive_status, StatusCode::OK);
    assert_eq!(inactive_body["meta"]["total"], 1);
    assert_eq!(inactive_body["data"][0]["id"], dev3_id.to_string());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn devices_rotate_patch_delete_and_touch_last_seen_work(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    harness
        .identity
        .grant(
            "dev-all",
            &[
                "presence-devices.read",
                "presence-devices.create",
                "presence-devices.update",
                "presence-devices.delete",
            ],
        )
        .await;

    let (_, created) = send_json(
        &harness.router,
        Method::POST,
        "/presence/devices",
        Some("dev-all"),
        None,
        Some(json!({ "name": "Gerbang Timur", "location": "Pos 1" })),
    )
    .await?;
    let device_id = Uuid::parse_str(created["data"]["device"]["id"].as_str().ok_or("id")?)?;
    let tok1 = created["data"]["token"].as_str().ok_or("tok1")?.to_owned();

    let (rot_status, rot_body) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/devices/{device_id}/rotate-token"),
        Some("dev-all"),
        None,
        None,
    )
    .await?;
    assert_eq!(rot_status, StatusCode::CREATED);
    let tok2 = rot_body["data"]["token"].as_str().ok_or("tok2")?.to_owned();
    assert_ne!(tok1, tok2);
    assert_eq!(URL_SAFE_NO_PAD.decode(&tok2)?.len(), 32);

    let db_hash: String =
        sqlx::query_scalar("SELECT token_hash FROM presence_devices WHERE id = $1")
            .bind(device_id)
            .fetch_one(&pool)
            .await?;
    assert_ne!(db_hash, hash_device_token(&tok1));
    assert_eq!(db_hash, hash_device_token(&tok2));

    let (preserve_status, preserve_body) = send_json(
        &harness.router,
        Method::PATCH,
        &format!("/presence/devices/{device_id}"),
        Some("dev-all"),
        None,
        Some(json!({ "name": "Gerbang Tengah" })),
    )
    .await?;
    assert_eq!(preserve_status, StatusCode::OK);
    assert_eq!(preserve_body["data"]["name"], "Gerbang Tengah");
    assert_eq!(preserve_body["data"]["location"], "Pos 1");
    assert_eq!(preserve_body["data"]["isActive"], true);

    let (patch_status, patch_body) = send_json(
        &harness.router,
        Method::PATCH,
        &format!("/presence/devices/{device_id}"),
        Some("dev-all"),
        None,
        Some(json!({ "name": "Gerbang Baru", "location": null, "isActive": false })),
    )
    .await?;
    assert_eq!(patch_status, StatusCode::OK);
    assert_eq!(patch_body["data"]["name"], "Gerbang Baru");
    assert!(patch_body["data"]["location"].is_null());
    assert_eq!(patch_body["data"]["isActive"], false);

    let seen_at = utc_dt("2026-08-10T01:02:03Z")?;
    touch_last_seen(&pool, device_id, seen_at).await?;
    let db_seen: Option<jiff_sqlx::Timestamp> =
        sqlx::query_scalar("SELECT last_seen_at FROM presence_devices WHERE id = $1")
            .bind(device_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(db_seen.map(jiff_sqlx::Timestamp::to_jiff), Some(seen_at));

    sqlx::query(
        "INSERT INTO presence_scans (device_id, presented_code, client_event_id, occurred_at, outcome) \
         VALUES ($1, 'CODE1', $2, $3, 'REJECTED_UNKNOWN')",
    )
    .bind(device_id)
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Timestamp::from(seen_at))
    .execute(&pool)
    .await?;

    let (del_status, del_body) = send_json(
        &harness.router,
        Method::DELETE,
        &format!("/presence/devices/{device_id}"),
        Some("dev-all"),
        None,
        None,
    )
    .await?;
    assert_eq!(del_status, StatusCode::OK);
    assert_eq!(del_body["data"]["id"], device_id.to_string());
    assert_eq!(del_body["data"]["isActive"], false);

    let deleted_at: Option<jiff_sqlx::Timestamp> =
        sqlx::query_scalar("SELECT deleted_at FROM presence_devices WHERE id = $1")
            .bind(device_id)
            .fetch_one(&pool)
            .await?;
    assert!(deleted_at.is_some());

    let scan_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM presence_scans WHERE device_id = $1")
            .bind(device_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(scan_count, 1);

    let (missing_rot, _) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/devices/{device_id}/rotate-token"),
        Some("dev-all"),
        None,
        None,
    )
    .await?;
    assert_eq!(missing_rot, StatusCode::NOT_FOUND);

    let (missing_patch, _) = send_json(
        &harness.router,
        Method::PATCH,
        &format!("/presence/devices/{device_id}"),
        Some("dev-all"),
        None,
        Some(json!({ "name": "Lain" })),
    )
    .await?;
    assert_eq!(missing_patch, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn devices_enforce_rbac_401_403_and_super_admin(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool);
    harness.identity.grant("no-perms", &[]).await;
    harness
        .identity
        .insert("super-tok", make_super_admin_identity(Uuid::new_v4()))
        .await;

    let fake_id = Uuid::new_v4();
    let checks = [
        (Method::GET, "/presence/devices", None),
        (
            Method::POST,
            "/presence/devices",
            Some(json!({ "name": "Gerbang" })),
        ),
        (
            Method::POST,
            &format!("/presence/devices/{fake_id}/rotate-token"),
            None,
        ),
        (
            Method::PATCH,
            &format!("/presence/devices/{fake_id}"),
            Some(json!({ "name": "Baru" })),
        ),
        (
            Method::DELETE,
            &format!("/presence/devices/{fake_id}"),
            None,
        ),
    ];

    for (method, path, body) in &checks {
        let (s401, _) = send_json(
            &harness.router,
            method.clone(),
            path,
            None,
            None,
            body.clone(),
        )
        .await?;
        assert_eq!(s401, StatusCode::UNAUTHORIZED);

        let (s403, _) = send_json(
            &harness.router,
            method.clone(),
            path,
            Some("no-perms"),
            None,
            body.clone(),
        )
        .await?;
        assert_eq!(s403, StatusCode::FORBIDDEN);
    }

    let (s_create, created) = send_json(
        &harness.router,
        Method::POST,
        "/presence/devices",
        Some("super-tok"),
        None,
        Some(json!({ "name": "Gerbang Admin" })),
    )
    .await?;
    assert_eq!(s_create, StatusCode::CREATED);
    let dev_id = created["data"]["device"]["id"].as_str().ok_or("id")?;

    let (s_list, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/devices",
        Some("super-tok"),
        None,
        None,
    )
    .await?;
    assert_eq!(s_list, StatusCode::OK);

    let (s_rot, _) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/devices/{dev_id}/rotate-token"),
        Some("super-tok"),
        None,
        None,
    )
    .await?;
    assert_eq!(s_rot, StatusCode::CREATED);

    let (s_patch, _) = send_json(
        &harness.router,
        Method::PATCH,
        &format!("/presence/devices/{dev_id}"),
        Some("super-tok"),
        None,
        Some(json!({ "isActive": false })),
    )
    .await?;
    assert_eq!(s_patch, StatusCode::OK);

    let (s_del, _) = send_json(
        &harness.router,
        Method::DELETE,
        &format!("/presence/devices/{dev_id}"),
        Some("super-tok"),
        None,
        None,
    )
    .await?;
    assert_eq!(s_del, StatusCode::OK);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn credentials_issue_returns_16_byte_code_once_and_rejects_second_active(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool);
    let actor_id = harness
        .identity
        .grant(
            "cred-rw",
            &["presence-credentials.read", "presence-credentials.create"],
        )
        .await;
    let user_id = Uuid::new_v4();
    let missing_profile_user = Uuid::new_v4();
    harness
        .profile_lookup
        .insert(profile(
            user_id,
            "EMP-01",
            "Ustadz Ahmad",
            Some("avatars/a.png"),
        ))
        .await;

    let (s1, b1) = send_json(
        &harness.router,
        Method::POST,
        "/presence/credentials",
        Some("cred-rw"),
        None,
        Some(json!({ "userId": user_id, "subjectType": "EMPLOYEE" })),
    )
    .await?;
    assert_eq!(s1, StatusCode::CREATED);
    let code = b1["data"]["code"].as_str().ok_or("missing code")?;
    assert_eq!(URL_SAFE_NO_PAD.decode(code)?.len(), 16);
    assert_eq!(b1["data"]["status"], "ACTIVE");
    assert_eq!(b1["data"]["subjectType"], "EMPLOYEE");
    assert_eq!(b1["data"]["issuedBy"], actor_id.to_string());
    assert_eq!(b1["data"]["holder"]["id"], user_id.to_string());
    assert_eq!(b1["data"]["holder"]["identifier"], "EMP-01");
    assert_eq!(b1["data"]["holder"]["displayName"], "Ustadz Ahmad");
    assert_eq!(b1["data"]["holder"]["photoUrl"], "/files/avatars/a.png");

    let (s_dup, b_dup) = send_json(
        &harness.router,
        Method::POST,
        "/presence/credentials",
        Some("cred-rw"),
        None,
        Some(json!({ "userId": user_id, "subjectType": "EMPLOYEE" })),
    )
    .await?;
    assert_eq!(s_dup, StatusCode::CONFLICT);
    assert_eq!(b_dup["code"], "ACTIVE_CREDENTIAL_EXISTS");

    let (s_missing_prof, b_missing_prof) = send_json(
        &harness.router,
        Method::POST,
        "/presence/credentials",
        Some("cred-rw"),
        None,
        Some(json!({ "userId": missing_profile_user, "subjectType": "STUDENT" })),
    )
    .await?;
    assert_eq!(s_missing_prof, StatusCode::CREATED);
    assert_eq!(b_missing_prof["data"]["holder"]["identifier"], "");
    assert!(b_missing_prof["data"]["holder"]["displayName"].is_null());
    assert!(b_missing_prof["data"]["holder"]["photoUrl"].is_null());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn credentials_list_and_get_hide_code_filter_and_sort_deterministically(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    harness
        .identity
        .grant(
            "cred-rw",
            &[
                "presence-credentials.read",
                "presence-credentials.create",
                "presence-credentials.update",
            ],
        )
        .await;

    let u1 = Uuid::new_v4();
    let u2 = Uuid::new_v4();
    let u3 = Uuid::new_v4();
    harness
        .profile_lookup
        .insert(profile(u1, "S-01", "Zaidan Alfarizi", None))
        .await;
    harness
        .profile_lookup
        .insert(profile(u2, "S-02", "Zainab Alfarizi", None))
        .await;
    harness
        .profile_lookup
        .insert(profile(u3, "E-01", "Burhanuddin", None))
        .await;

    let (_, c1) = send_json(
        &harness.router,
        Method::POST,
        "/presence/credentials",
        Some("cred-rw"),
        None,
        Some(json!({ "userId": u1, "subjectType": "STUDENT" })),
    )
    .await?;
    harness.clock.advance(SignedDuration::from_secs(5));
    let (_, c2) = send_json(
        &harness.router,
        Method::POST,
        "/presence/credentials",
        Some("cred-rw"),
        None,
        Some(json!({ "userId": u2, "subjectType": "STUDENT" })),
    )
    .await?;
    let (_, c3) = send_json(
        &harness.router,
        Method::POST,
        "/presence/credentials",
        Some("cred-rw"),
        None,
        Some(json!({ "userId": u3, "subjectType": "EMPLOYEE" })),
    )
    .await?;
    let c1_id = Uuid::parse_str(c1["data"]["id"].as_str().ok_or("c1")?)?;
    let c2_id = Uuid::parse_str(c2["data"]["id"].as_str().ok_or("c2")?)?;
    let c3_id = Uuid::parse_str(c3["data"]["id"].as_str().ok_or("c3")?)?;

    let same_ts = utc_dt("2026-08-10T03:00:00Z")?;
    sqlx::query("UPDATE presence_credentials SET issued_at = $1 WHERE id IN ($2, $3)")
        .bind(jiff_sqlx::Timestamp::from(same_ts))
        .bind(c1_id)
        .bind(c2_id)
        .execute(&pool)
        .await?;
    sqlx::query("UPDATE presence_credentials SET issued_at = $1 WHERE id = $2")
        .bind(jiff_sqlx::Timestamp::from(utc_dt("2026-08-10T04:00:00Z")?))
        .bind(c3_id)
        .execute(&pool)
        .await?;

    send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/credentials/{c3_id}/revoke"),
        Some("cred-rw"),
        None,
        Some(json!({ "reason": "Pindah tugas" })),
    )
    .await?;

    let (list_s, list_b) = send_json(
        &harness.router,
        Method::GET,
        "/presence/credentials?subjectType=STUDENT&status=ACTIVE&search=alfarizi&page=1&limit=10",
        Some("cred-rw"),
        None,
        None,
    )
    .await?;
    assert_eq!(list_s, StatusCode::OK);
    assert_eq!(list_b["meta"]["total"], 2);
    let items = list_b["data"].as_array().ok_or("items")?;
    assert_eq!(items.len(), 2);
    let mut expected_pair = [c1_id, c2_id];
    expected_pair.sort();
    assert_eq!(items[0]["id"], expected_pair[0].to_string());
    assert_eq!(items[1]["id"], expected_pair[1].to_string());
    for item in items {
        assert!(item.get("code").is_none());
    }

    let (by_user_s, by_user_b) = send_json(
        &harness.router,
        Method::GET,
        &format!("/presence/credentials?userId={u3}&status=REVOKED"),
        Some("cred-rw"),
        None,
        None,
    )
    .await?;
    assert_eq!(by_user_s, StatusCode::OK);
    assert_eq!(by_user_b["meta"]["total"], 1);
    assert_eq!(by_user_b["data"][0]["id"], c3_id.to_string());

    let (get_s, get_b) = send_json(
        &harness.router,
        Method::GET,
        &format!("/presence/credentials/{c1_id}"),
        Some("cred-rw"),
        None,
        None,
    )
    .await?;
    assert_eq!(get_s, StatusCode::OK);
    assert_eq!(get_b["data"]["id"], c1_id.to_string());
    assert!(get_b["data"].get("code").is_none());

    let (missing_s, _) = send_json(
        &harness.router,
        Method::GET,
        &format!("/presence/credentials/{}", Uuid::new_v4()),
        Some("cred-rw"),
        None,
        None,
    )
    .await?;
    assert_eq!(missing_s, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn credentials_print_supports_csv_and_repeated_params_and_validates_bounds(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool);
    harness
        .identity
        .grant(
            "cred-rw",
            &[
                "presence-credentials.read",
                "presence-credentials.create",
                "presence-credentials.update",
            ],
        )
        .await;

    let u1 = Uuid::new_v4();
    let u2 = Uuid::new_v4();
    let u3 = Uuid::new_v4();
    harness
        .profile_lookup
        .insert(profile(u1, "S-1", "Siswa Satu", None))
        .await;
    harness
        .profile_lookup
        .insert(profile(u2, "S-2", "Siswa Dua", None))
        .await;
    harness
        .profile_lookup
        .insert(profile(u3, "S-3", "Siswa Tiga", None))
        .await;

    let (_, c1) = send_json(
        &harness.router,
        Method::POST,
        "/presence/credentials",
        Some("cred-rw"),
        None,
        Some(json!({ "userId": u1, "subjectType": "STUDENT" })),
    )
    .await?;
    harness.clock.advance(SignedDuration::from_secs(5));
    let (_, c2) = send_json(
        &harness.router,
        Method::POST,
        "/presence/credentials",
        Some("cred-rw"),
        None,
        Some(json!({ "userId": u2, "subjectType": "STUDENT" })),
    )
    .await?;
    let (_, c3) = send_json(
        &harness.router,
        Method::POST,
        "/presence/credentials",
        Some("cred-rw"),
        None,
        Some(json!({ "userId": u3, "subjectType": "STUDENT" })),
    )
    .await?;
    let c3_id = c3["data"]["id"].as_str().ok_or("c3")?;
    send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/credentials/{c3_id}/revoke"),
        Some("cred-rw"),
        None,
        Some(json!({ "reason": "Tidak dipakai" })),
    )
    .await?;

    let (csv_s, csv_b) = send_json(
        &harness.router,
        Method::GET,
        &format!("/presence/credentials/print?userIds={u1},{u2},{u3}"),
        Some("cred-rw"),
        None,
        None,
    )
    .await?;
    assert_eq!(csv_s, StatusCode::OK);
    let csv_rows = csv_b["data"].as_array().ok_or("csv rows")?;
    assert_eq!(csv_rows.len(), 2);
    assert_eq!(csv_rows[0]["code"], c2["data"]["code"]);
    assert_eq!(csv_rows[1]["code"], c1["data"]["code"]);

    let (enc_s, enc_b) = send_json(
        &harness.router,
        Method::GET,
        &format!("/presence/credentials/print?userIds={u1}%2C{u2}"),
        Some("cred-rw"),
        None,
        None,
    )
    .await?;
    assert_eq!(enc_s, StatusCode::OK);
    assert_eq!(enc_b["data"].as_array().ok_or("enc")?.len(), 2);

    let (rep_s, rep_b) = send_json(
        &harness.router,
        Method::GET,
        &format!("/presence/credentials/print?userIds={u1}&userIds={u2}"),
        Some("cred-rw"),
        None,
        None,
    )
    .await?;
    assert_eq!(rep_s, StatusCode::OK);
    assert_eq!(rep_b["data"].as_array().ok_or("rep")?.len(), 2);

    for bad_uri in [
        "/presence/credentials/print",
        "/presence/credentials/print?userIds=",
        "/presence/credentials/print?userIds=not-a-uuid",
    ] {
        let (s, _) = send_json(
            &harness.router,
            Method::GET,
            bad_uri,
            Some("cred-rw"),
            None,
            None,
        )
        .await?;
        assert_eq!(s, StatusCode::BAD_REQUEST);
    }

    let too_many: String = (0..201)
        .map(|_| Uuid::new_v4().to_string())
        .collect::<Vec<_>>()
        .join(",");
    let (s_201, _) = send_json(
        &harness.router,
        Method::GET,
        &format!("/presence/credentials/print?userIds={too_many}"),
        Some("cred-rw"),
        None,
        None,
    )
    .await?;
    assert_eq!(s_201, StatusCode::BAD_REQUEST);

    let max_ok: String = (0..200)
        .map(|_| Uuid::new_v4().to_string())
        .collect::<Vec<_>>()
        .join(",");
    let (s_200, b_200) = send_json(
        &harness.router,
        Method::GET,
        &format!("/presence/credentials/print?userIds={max_ok}"),
        Some("cred-rw"),
        None,
        None,
    )
    .await?;
    assert_eq!(s_200, StatusCode::OK);
    assert_eq!(b_200["data"], json!([]));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn credentials_revoke_and_replace_transition_atomically_and_guard_race(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    harness
        .identity
        .grant(
            "cred-rw",
            &["presence-credentials.create", "presence-credentials.update"],
        )
        .await;

    let u1 = Uuid::new_v4();
    let u2 = Uuid::new_v4();
    harness
        .profile_lookup
        .insert(profile(u1, "E-1", "Guru Satu", None))
        .await;
    harness
        .profile_lookup
        .insert(profile(u2, "E-2", "Guru Dua", None))
        .await;

    let (_, issued1) = send_json(
        &harness.router,
        Method::POST,
        "/presence/credentials",
        Some("cred-rw"),
        None,
        Some(json!({ "userId": u1, "subjectType": "EMPLOYEE" })),
    )
    .await?;
    let c1_id = issued1["data"]["id"].as_str().ok_or("c1")?;

    let (bad_rev, _) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/credentials/{c1_id}/revoke"),
        Some("cred-rw"),
        None,
        Some(json!({ "reason": "ab" })),
    )
    .await?;
    assert_eq!(bad_rev, StatusCode::BAD_REQUEST);

    let (rev_s, rev_b) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/credentials/{c1_id}/revoke"),
        Some("cred-rw"),
        None,
        Some(json!({ "reason": "Kartu hilang" })),
    )
    .await?;
    assert_eq!(rev_s, StatusCode::CREATED);
    assert_eq!(rev_b["data"]["status"], "REVOKED");
    assert_eq!(rev_b["data"]["revokedReason"], "Kartu hilang");
    assert!(rev_b["data"]["revokedAt"].is_string());
    assert!(rev_b["data"].get("code").is_none());
    assert!(rev_b["data"].get("holder").is_none());

    let (rev_again_s, rev_again_b) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/credentials/{c1_id}/revoke"),
        Some("cred-rw"),
        None,
        Some(json!({ "reason": "Ulangi" })),
    )
    .await?;
    assert_eq!(rev_again_s, StatusCode::CONFLICT);
    assert_eq!(rev_again_b["code"], "CREDENTIAL_INACTIVE");

    let (rep_revoked_s, rep_revoked_b) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/credentials/{c1_id}/replace"),
        Some("cred-rw"),
        None,
        Some(json!({ "reason": "Tidak boleh" })),
    )
    .await?;
    assert_eq!(rep_revoked_s, StatusCode::CONFLICT);
    assert_eq!(rep_revoked_b["code"], "CREDENTIAL_INACTIVE");

    let (rep_bad_reason, _) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/credentials/{c1_id}/replace"),
        Some("cred-rw"),
        None,
        Some(json!({ "reason": "xy" })),
    )
    .await?;
    assert_eq!(rep_bad_reason, StatusCode::BAD_REQUEST);

    let (rep_missing, _) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/credentials/{}/replace", Uuid::new_v4()),
        Some("cred-rw"),
        None,
        Some(json!({ "reason": "Tidak ada" })),
    )
    .await?;
    assert_eq!(rep_missing, StatusCode::NOT_FOUND);

    let (_, issued2) = send_json(
        &harness.router,
        Method::POST,
        "/presence/credentials",
        Some("cred-rw"),
        None,
        Some(json!({ "userId": u2, "subjectType": "EMPLOYEE" })),
    )
    .await?;
    let c2_id = Uuid::parse_str(issued2["data"]["id"].as_str().ok_or("c2")?)?;
    let c2_code = issued2["data"]["code"]
        .as_str()
        .ok_or("c2 code")?
        .to_owned();

    let (rep_s, rep_b) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/credentials/{c2_id}/replace"),
        Some("cred-rw"),
        None,
        Some(json!({ "reason": "Kartu rusak" })),
    )
    .await?;
    assert_eq!(rep_s, StatusCode::CREATED);
    let c2_new_id = Uuid::parse_str(rep_b["data"]["id"].as_str().ok_or("new")?)?;
    let c2_new_code = rep_b["data"]["code"].as_str().ok_or("new code")?.to_owned();
    assert_ne!(c2_new_id, c2_id);
    assert_ne!(c2_new_code, c2_code);

    let replace_url = format!("/presence/credentials/{c2_new_id}/replace");
    let (rep_a, rep_b) = tokio::join!(
        send_json(
            &harness.router,
            Method::POST,
            &replace_url,
            Some("cred-rw"),
            None,
            Some(json!({ "reason": "Kartu rusak A" })),
        ),
        send_json(
            &harness.router,
            Method::POST,
            &replace_url,
            Some("cred-rw"),
            None,
            Some(json!({ "reason": "Kartu rusak B" })),
        ),
    );
    let (sa, ba) = rep_a?;
    let (sb, bb) = rep_b?;
    let mut statuses = [sa, sb];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::CREATED, StatusCode::CONFLICT]);

    let (winner_body, loser_body) = if sa == StatusCode::CREATED {
        (&ba, &bb)
    } else {
        (&bb, &ba)
    };
    assert_eq!(loser_body["code"], "CREDENTIAL_INACTIVE");
    let new_id = Uuid::parse_str(winner_body["data"]["id"].as_str().ok_or("new id")?)?;
    assert_ne!(new_id, c2_id);
    assert_eq!(winner_body["data"]["status"], "ACTIVE");
    assert_ne!(winner_body["data"]["code"], c2_new_code);
    assert_eq!(winner_body["data"]["holder"]["displayName"], "Guru Dua");

    let (old_row_id, winner_check_id) = (c2_new_id, c2_id);
    let prev_row: (String, Option<Uuid>) =
        sqlx::query_as("SELECT status, replaced_by_id FROM presence_credentials WHERE id = $1")
            .bind(winner_check_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(prev_row, ("REPLACED".to_owned(), Some(old_row_id)));

    let old_row: (String, Option<Uuid>) =
        sqlx::query_as("SELECT status, replaced_by_id FROM presence_credentials WHERE id = $1")
            .bind(old_row_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(old_row, ("REPLACED".to_owned(), Some(new_id)));

    let active_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM presence_credentials \
         WHERE user_id = $1 AND status = 'ACTIVE' AND deleted_at IS NULL",
    )
    .bind(u2)
    .fetch_one(&pool)
    .await?;
    assert_eq!(active_count, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn credentials_issue_and_replace_fail_closed_503_before_tx_on_identity_outage(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let actor_id = Uuid::new_v4();
    mock_introspect(
        &server,
        "tok-admin",
        actor_id,
        &["presence-credentials.create"],
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .and(header("x-provisioning-token", TEST_PROVISIONING_TOKEN))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;

    let harness = TestHarness::with_wiremock(pool.clone(), &server.uri())?;
    let user_id = Uuid::new_v4();

    let (s_issue, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/credentials",
        Some("tok-admin"),
        None,
        Some(json!({ "userId": user_id, "subjectType": "EMPLOYEE" })),
    )
    .await?;
    assert_eq!(s_issue, StatusCode::SERVICE_UNAVAILABLE);

    let count_after_issue: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM presence_credentials")
        .fetch_one(&pool)
        .await?;
    assert_eq!(count_after_issue, 0);

    let existing_id: Uuid = sqlx::query_scalar(
        "INSERT INTO presence_credentials (user_id, subject_type, code, status, issued_by) \
         VALUES ($1, 'EMPLOYEE', 'EXISTING_CODE_1', 'ACTIVE', $2) RETURNING id",
    )
    .bind(user_id)
    .bind(actor_id)
    .fetch_one(&pool)
    .await?;

    let (s_replace, _) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/credentials/{existing_id}/replace"),
        Some("tok-admin"),
        None,
        Some(json!({ "reason": "Penggantian saat identity mati" })),
    )
    .await?;
    assert_eq!(s_replace, StatusCode::SERVICE_UNAVAILABLE);

    let rows_after_replace: Vec<(Uuid, String, Option<Uuid>)> = sqlx::query_as(
        "SELECT id, status, replaced_by_id FROM presence_credentials ORDER BY created_at",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(
        rows_after_replace,
        vec![(existing_id, "ACTIVE".to_owned(), None)]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn credentials_facade_queries_and_was_valid_on_date_respect_jakarta_midnight(
    pool: PgPool,
) -> TestResult {
    let emp_id = Uuid::new_v4();
    let stu_id = Uuid::new_v4();
    let deleted_user = Uuid::new_v4();

    let emp_card: Uuid = sqlx::query_scalar(
        "INSERT INTO presence_credentials (user_id, subject_type, code, status, issued_at) \
         VALUES ($1, 'EMPLOYEE', 'CODE-EMP-1', 'ACTIVE', $2) RETURNING id",
    )
    .bind(emp_id)
    .bind(jiff_sqlx::Timestamp::from(utc_dt("2026-08-10T16:59:00Z")?))
    .fetch_one(&pool)
    .await?;

    let stu_card: Uuid = sqlx::query_scalar(
        "INSERT INTO presence_credentials (user_id, subject_type, code, status, issued_at, revoked_at, revoked_reason) \
         VALUES ($1, 'STUDENT', 'CODE-STU-REV', 'REVOKED', $2, $3, 'Lulus') RETURNING id",
    )
    .bind(stu_id)
    .bind(jiff_sqlx::Timestamp::from(utc_dt("2026-08-01T00:00:00Z")?))
    .bind(jiff_sqlx::Timestamp::from(utc_dt("2026-08-10T16:59:59Z")?))
    .fetch_one(&pool)
    .await?;

    sqlx::query(
        "INSERT INTO presence_credentials (user_id, subject_type, code, status, issued_at, deleted_at) \
         VALUES ($1, 'EMPLOYEE', 'CODE-DEL', 'ACTIVE', $2, now())",
    )
    .bind(deleted_user)
    .bind(jiff_sqlx::Timestamp::from(utc_dt("2026-08-01T00:00:00Z")?))
    .execute(&pool)
    .await?;

    assert_eq!(
        find_by_code(&pool, "CODE-EMP-1").await?,
        Some(CredentialLookup {
            id: emp_card,
            user_id: emp_id,
            subject_type: PresenceSubjectType::Employee,
            status: CredentialStatus::Active,
        })
    );
    assert_eq!(
        find_by_code(&pool, "CODE-STU-REV").await?,
        Some(CredentialLookup {
            id: stu_card,
            user_id: stu_id,
            subject_type: PresenceSubjectType::Student,
            status: CredentialStatus::Revoked,
        })
    );
    assert_eq!(find_by_code(&pool, "CODE-DEL").await?, None);

    assert_eq!(
        find_active_subject_type(&pool, emp_id).await?,
        Some(PresenceSubjectType::Employee)
    );
    assert_eq!(find_active_subject_type(&pool, stu_id).await?, None);

    assert_eq!(
        list_active_roster_user_ids(&pool, PresenceSubjectType::Employee, None).await?,
        vec![emp_id]
    );
    assert_eq!(
        list_active_roster_user_ids(&pool, PresenceSubjectType::Employee, Some(Uuid::new_v4()))
            .await?,
        Vec::<Uuid>::new()
    );
    assert_eq!(
        count_active_holders(&pool, PresenceSubjectType::Employee).await?,
        1
    );
    assert_eq!(
        count_active_holders(&pool, PresenceSubjectType::Student).await?,
        0
    );

    let tz = jakarta_tz();
    assert!(!was_valid_on_date(&pool, emp_id, d(2026, 8, 9)?, &tz).await?);
    assert!(was_valid_on_date(&pool, emp_id, d(2026, 8, 10)?, &tz).await?);
    assert!(was_valid_on_date(&pool, stu_id, d(2026, 8, 10)?, &tz).await?);
    assert!(!was_valid_on_date(&pool, stu_id, d(2026, 8, 11)?, &tz).await?);
    assert!(!was_valid_on_date(&pool, deleted_user, d(2026, 8, 10)?, &tz).await?);

    sqlx::query("UPDATE presence_credentials SET revoked_at = $1 WHERE id = $2")
        .bind(jiff_sqlx::Timestamp::from(utc_dt("2026-08-10T17:00:00Z")?))
        .bind(stu_card)
        .execute(&pool)
        .await?;
    assert!(was_valid_on_date(&pool, stu_id, d(2026, 8, 11)?, &tz).await?);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn credentials_enforce_rbac_401_403_and_super_admin(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool);
    harness.identity.grant("no-perms", &[]).await;
    harness
        .identity
        .insert("super-tok", make_super_admin_identity(Uuid::new_v4()))
        .await;

    let target_user = Uuid::new_v4();
    harness
        .profile_lookup
        .insert(profile(target_user, "E-9", "Admin Target", None))
        .await;
    let fake_id = Uuid::new_v4();

    let checks = [
        (Method::GET, "/presence/credentials", None),
        (
            Method::GET,
            &format!("/presence/credentials/print?userIds={target_user}"),
            None,
        ),
        (
            Method::GET,
            &format!("/presence/credentials/{fake_id}"),
            None,
        ),
        (
            Method::POST,
            "/presence/credentials",
            Some(json!({ "userId": target_user, "subjectType": "EMPLOYEE" })),
        ),
        (
            Method::POST,
            &format!("/presence/credentials/{fake_id}/revoke"),
            Some(json!({ "reason": "Hilang" })),
        ),
        (
            Method::POST,
            &format!("/presence/credentials/{fake_id}/replace"),
            Some(json!({ "reason": "Rusak" })),
        ),
    ];

    for (method, path, body) in &checks {
        let (s401, _) = send_json(
            &harness.router,
            method.clone(),
            path,
            None,
            None,
            body.clone(),
        )
        .await?;
        assert_eq!(s401, StatusCode::UNAUTHORIZED);

        let (s403, _) = send_json(
            &harness.router,
            method.clone(),
            path,
            Some("no-perms"),
            None,
            body.clone(),
        )
        .await?;
        assert_eq!(s403, StatusCode::FORBIDDEN);
    }

    let (s_issue, b_issue) = send_json(
        &harness.router,
        Method::POST,
        "/presence/credentials",
        Some("super-tok"),
        None,
        Some(json!({ "userId": target_user, "subjectType": "EMPLOYEE" })),
    )
    .await?;
    assert_eq!(s_issue, StatusCode::CREATED);
    let card_id = b_issue["data"]["id"].as_str().ok_or("card id")?;

    let (s_list, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/credentials",
        Some("super-tok"),
        None,
        None,
    )
    .await?;
    assert_eq!(s_list, StatusCode::OK);

    let (s_print, _) = send_json(
        &harness.router,
        Method::GET,
        &format!("/presence/credentials/print?userIds={target_user}"),
        Some("super-tok"),
        None,
        None,
    )
    .await?;
    assert_eq!(s_print, StatusCode::OK);

    let (s_get, _) = send_json(
        &harness.router,
        Method::GET,
        &format!("/presence/credentials/{card_id}"),
        Some("super-tok"),
        None,
        None,
    )
    .await?;
    assert_eq!(s_get, StatusCode::OK);

    let (s_replace, b_replace) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/credentials/{card_id}/replace"),
        Some("super-tok"),
        None,
        Some(json!({ "reason": "Ganti baru" })),
    )
    .await?;
    assert_eq!(s_replace, StatusCode::CREATED);
    let new_card_id = b_replace["data"]["id"].as_str().ok_or("new card id")?;

    let (s_revoke, _) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/credentials/{new_card_id}/revoke"),
        Some("super-tok"),
        None,
        Some(json!({ "reason": "Nonaktif" })),
    )
    .await?;
    assert_eq!(s_revoke, StatusCode::CREATED);
    Ok(())
}
