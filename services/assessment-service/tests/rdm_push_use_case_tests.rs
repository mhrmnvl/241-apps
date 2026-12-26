mod common;
#[path = "rdm_push_use_case_tests/fake_gateway.rs"]
mod fake_gateway;

use std::sync::Arc;
use std::time::Duration;

use assessment_service::modules::rdm::dtos_push::{
    RdmPushStatus, RdmPushStep, SaveRdmAccountRequest,
};
use assessment_service::modules::rdm::gateway::{
    RdmClassEntry, RdmClassWeights, RdmGatewayError, RdmImportResult, RdmReportRow, RdmRows,
    RdmStep, RdmTemplateKind,
};
use assessment_service::modules::rdm::repo::account_repo::{
    find_account_by_user, find_accounts_by_users, mark_account_unverified, upsert_account,
};
use assessment_service::modules::rdm::repo::push_repo::{
    RecordRdmPushInput, candidate_teaching_assignment_ids, latest_pushes_for, record_push,
};
use assessment_service::modules::rdm::use_cases::list_rdm_push_status::list_status;
use assessment_service::modules::rdm::use_cases::push_rdm::{ActingAs, PushRdmInput, push_rdm};
use assessment_service::modules::rdm::use_cases::push_rdm_all::{run_push_all, start_push_all};
use assessment_service::modules::rdm::use_cases::rdm_account::{get_account, save_account};
use assessment_service::shared::grading::SubmissionWeight;
use assessment_service::shared::types::AssessmentType;
use fake_gateway::{
    FakeRdmGateway, build_state_with_fake, build_template_xlsx, make_detail, make_enr,
    mount_basic_peers, seed_submission, sub_row,
};
use jiff::Timestamp;
use service_kit::error::{AppError, Refusal};
use sqlx::PgPool;
use tokio::sync::Notify;
use uuid::Uuid;
use wiremock::MockServer;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn make_rdm_row(student_id: &str, nis: &str, nisn: &str, score: &str) -> RdmReportRow {
    RdmReportRow {
        student_id: student_id.to_owned(),
        nis: nis.to_owned(),
        nisn: nisn.to_owned(),
        score: score.to_owned(),
        predicate: String::new(),
        description: String::new(),
        guidance_description: String::new(),
    }
}

fn default_weights() -> Vec<SubmissionWeight> {
    vec![
        SubmissionWeight {
            assessment_type: AssessmentType::Daily,
            weight: 60.0,
        },
        SubmissionWeight {
            assessment_type: AssessmentType::Final,
            weight: 40.0,
        },
    ]
}

#[sqlx::test(migrations = "./migrations")]
async fn push_repo_crud_latest_ordering_and_candidates(pool: PgPool) -> TestResult {
    let (u1, u2, ta1, ta2) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let now = Timestamp::now();
    upsert_account(&pool, u1, "guru1", "v1.a.b.c", now).await?;
    upsert_account(&pool, u2, "guru2", "v1.d.e.f", now).await?;
    assert_eq!(
        find_account_by_user(&pool, u1).await?.map(|a| a.username),
        Some("guru1".to_owned())
    );
    mark_account_unverified(&pool, u2).await?;
    let batch = find_accounts_by_users(&pool, &[u1, u2]).await?;
    assert!(batch.get(&u1).and_then(|a| a.verified_at).is_some());
    assert!(batch.get(&u2).is_some_and(|a| a.verified_at.is_none()));
    record_push(
        &pool,
        &RecordRdmPushInput {
            teaching_assignment_id: ta1,
            pushed_by_id: u1,
            batch_id: None,
            status: RdmPushStatus::Failed,
            step: Some(RdmPushStep::Login),
            refusal: Some(Refusal::new("RDM_UNREACHABLE")),
            written: 0,
        },
    )
    .await?;
    tokio::time::sleep(Duration::from_millis(10)).await;
    record_push(
        &pool,
        &RecordRdmPushInput {
            teaching_assignment_id: ta1,
            pushed_by_id: u1,
            batch_id: None,
            status: RdmPushStatus::Success,
            step: None,
            refusal: None,
            written: 25,
        },
    )
    .await?;
    let stored: Option<String> =
        sqlx::query_scalar("SELECT refusal->>'code' FROM rdm_pushes WHERE status = 'FAILED'")
            .fetch_one(&pool)
            .await?;
    assert_eq!(stored.as_deref(), Some("RDM_UNREACHABLE"));
    let latest = latest_pushes_for(&pool, &[ta1, ta2]).await?;
    assert_eq!(
        latest.get(&ta1).map(|r| r.status),
        Some(RdmPushStatus::Success)
    );
    assert!(!latest.contains_key(&ta2));
    sqlx::query("INSERT INTO assessment_items (teaching_assignment_id, name, type) VALUES ($1, 'UH1', 'DAILY')")
        .bind(ta1)
        .execute(&pool)
        .await?;
    let candidates = candidate_teaching_assignment_ids(&pool).await?;
    assert!(candidates.contains(&ta1));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn account_get_and_save_cover_unconfigured_auth_gateway_and_cipher(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    let gw = FakeRdmGateway::default();
    let off = build_state_with_fake(pool.clone(), &server, gw.clone(), false)?;
    let view_off = get_account(&off, user_id).await?;
    assert!(!view_off.configured);
    let err_503 = save_account(
        &off,
        user_id,
        SaveRdmAccountRequest {
            username: "guru".to_owned(),
            password: "secret".to_owned(),
        },
    )
    .await
    .err()
    .ok_or("expected 503")?;
    assert!(matches!(err_503, AppError::ServiceUnavailable { .. }));

    let state = build_state_with_fake(pool.clone(), &server, gw.clone(), true)?;
    gw.inner.lock().map_err(|_| "lock")?.open_error =
        Some(RdmGatewayError::refused(RdmStep::Login, "Password salah").bad_login());
    let err_400 = save_account(
        &state,
        user_id,
        SaveRdmAccountRequest {
            username: "guru".to_owned(),
            password: "wrong".to_owned(),
        },
    )
    .await
    .err()
    .ok_or("expected 400")?;
    assert!(matches!(err_400, AppError::BadRequest { .. }));

    gw.inner.lock().map_err(|_| "lock")?.open_error =
        Some(RdmGatewayError::new(RdmStep::Login, "RDM_UNREACHABLE"));
    let unreachable = save_account(
        &state,
        user_id,
        SaveRdmAccountRequest {
            username: "guru".to_owned(),
            password: "secret".to_owned(),
        },
    )
    .await
    .err()
    .ok_or("expected 502")?;
    assert!(matches!(unreachable, AppError::ServiceUnavailable { .. }));

    gw.inner.lock().map_err(|_| "lock")?.open_error = None;
    let saved = save_account(
        &state,
        user_id,
        SaveRdmAccountRequest {
            username: " guru01 ".to_owned(),
            password: "secret-password".to_owned(),
        },
    )
    .await
    .map_err(|e| format!("{e:?}"))?;
    assert!(
        saved.configured
            && saved.username.as_deref() == Some("guru01")
            && saved.verified_at.is_some()
    );
    let stored = find_account_by_user(&pool, user_id)
        .await?
        .ok_or("account")?;
    assert!(stored.password_ciphertext.starts_with("v1."));
    assert!(!stored.password_ciphertext.contains("secret-password"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn push_rdm_happy_path_proportion_weights_and_unsent_changes(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let (sem, cls, ta, emp, user) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let enr = make_enr(cls, sem, Some("1001"), Some("00990001"), "Ahmad");
    let detail = make_detail(ta, sem, cls, emp, user, "IX.A", "Informatika");
    mount_basic_peers(
        &server,
        &[detail],
        std::slice::from_ref(&enr),
        user,
        emp,
        "Bu Guru",
    )
    .await;
    let (uh, sas) = (Uuid::new_v4(), Uuid::new_v4());
    seed_submission(
        &pool,
        ta,
        default_weights(),
        vec![
            sub_row(enr.id, uh, "UH 1", AssessmentType::Daily, Some(80.0), false),
            sub_row(enr.id, sas, "SAS", AssessmentType::Final, Some(90.0), false),
        ],
    )
    .await?;
    let gw = FakeRdmGateway::default();
    {
        let mut st = gw.inner.lock().map_err(|_| "lock")?;
        st.templates.insert(
            RdmTemplateKind::Summative,
            build_template_xlsx(
                RdmTemplateKind::Summative,
                15,
                &[("1001", "00990001", "Ahmad")],
            )?,
        );
        st.templates.insert(
            RdmTemplateKind::Sas,
            build_template_xlsx(RdmTemplateKind::Sas, 1, &[("1001", "00990001", "Ahmad")])?,
        );
        let row = make_rdm_row("s1", "1001", "00990001", "84");
        let rdm_rows = RdmRows {
            rows: vec![row],
            sent: false,
            weights: RdmClassWeights {
                summative: 30.0,
                final_weight: 20.0,
            },
        };
        st.rows_queue.push_back(rdm_rows.clone());
        st.rows_queue.push_back(rdm_rows);
    }
    let state = build_state_with_fake(pool.clone(), &server, gw.clone(), true)?;
    save_account(
        &state,
        user,
        SaveRdmAccountRequest {
            username: "guru01".to_owned(),
            password: "pw".to_owned(),
        },
    )
    .await
    .map_err(|e| format!("{e:?}"))?;
    let res = push_rdm(
        &state,
        PushRdmInput {
            user_id: user,
            teaching_assignment_id: ta,
            confirm_resend: false,
            acting_as: ActingAs::Teacher,
            batch_id: None,
        },
    )
    .await?;
    assert_eq!(
        (res.status, res.written, res.unsent_changes),
        (RdmPushStatus::Success, 1, true)
    );
    assert_eq!(gw.inner.lock().map_err(|_| "lock")?.saved_weights.len(), 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn push_rdm_resend_409_confirm_weight_sync_and_auth_unverify(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let (sem, cls, ta, emp, user) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let enr = make_enr(cls, sem, Some("1001"), Some("00990001"), "Ahmad");
    let detail = make_detail(ta, sem, cls, emp, user, "IX.A", "Informatika");
    mount_basic_peers(
        &server,
        &[detail],
        std::slice::from_ref(&enr),
        user,
        emp,
        "Bu Guru",
    )
    .await;
    seed_submission(
        &pool,
        ta,
        default_weights(),
        vec![
            sub_row(
                enr.id,
                Uuid::new_v4(),
                "UH 1",
                AssessmentType::Daily,
                Some(80.0),
                false,
            ),
            sub_row(
                enr.id,
                Uuid::new_v4(),
                "SAS",
                AssessmentType::Final,
                Some(90.0),
                false,
            ),
        ],
    )
    .await?;
    let gw = FakeRdmGateway::default();
    let tpl_sum = build_template_xlsx(
        RdmTemplateKind::Summative,
        15,
        &[("1001", "00990001", "Ahmad")],
    )?;
    let tpl_sas = build_template_xlsx(RdmTemplateKind::Sas, 1, &[("1001", "00990001", "Ahmad")])?;
    let sent_rows = RdmRows {
        rows: vec![make_rdm_row("s1", "1001", "00990001", "84")],
        sent: true,
        weights: RdmClassWeights {
            summative: 50.0,
            final_weight: 50.0,
        },
    };
    {
        let mut st = gw.inner.lock().map_err(|_| "lock")?;
        st.templates.insert(RdmTemplateKind::Summative, tpl_sum);
        st.templates.insert(RdmTemplateKind::Sas, tpl_sas);
        st.rows_queue.push_back(sent_rows.clone());
        st.rows_queue.push_back(sent_rows.clone());
        st.rows_queue.push_back(sent_rows);
    }
    let state = build_state_with_fake(pool.clone(), &server, gw.clone(), true)?;
    save_account(
        &state,
        user,
        SaveRdmAccountRequest {
            username: "guru01".to_owned(),
            password: "pw".to_owned(),
        },
    )
    .await
    .map_err(|e| format!("{e:?}"))?;
    let conflict = push_rdm(
        &state,
        PushRdmInput {
            user_id: user,
            teaching_assignment_id: ta,
            confirm_resend: false,
            acting_as: ActingAs::Teacher,
            batch_id: None,
        },
    )
    .await
    .err()
    .ok_or("expected 409")?;
    assert_eq!(conflict.into_refusal().code, "RDM_ALREADY_SENT");
    assert!(latest_pushes_for(&pool, &[ta]).await?.is_empty());

    let ok = push_rdm(
        &state,
        PushRdmInput {
            user_id: user,
            teaching_assignment_id: ta,
            confirm_resend: true,
            acting_as: ActingAs::Teacher,
            batch_id: None,
        },
    )
    .await?;
    assert_eq!(ok.status, RdmPushStatus::Success);
    {
        let st = gw.inner.lock().map_err(|_| "lock")?;
        assert_eq!(st.saved_weights.len(), 1);
        assert_eq!(st.canceled, vec!["cls-1".to_owned()]);
    }
    gw.inner.lock().map_err(|_| "lock")?.open_error =
        Some(RdmGatewayError::refused(RdmStep::Login, "expired").bad_login());
    let fail = push_rdm(
        &state,
        PushRdmInput {
            user_id: user,
            teaching_assignment_id: ta,
            confirm_resend: true,
            acting_as: ActingAs::Teacher,
            batch_id: None,
        },
    )
    .await?;
    assert_eq!(
        (fail.status, fail.step),
        (RdmPushStatus::Failed, Some(RdmPushStep::Login))
    );
    let opens_after_fail = gw.inner.lock().map_err(|_| "lock")?.open_calls;
    let skipped = push_rdm(
        &state,
        PushRdmInput {
            user_id: user,
            teaching_assignment_id: ta,
            confirm_resend: true,
            acting_as: ActingAs::Teacher,
            batch_id: None,
        },
    )
    .await?;
    assert_eq!(
        (skipped.status, skipped.step),
        (RdmPushStatus::Skipped, Some(RdmPushStep::Login))
    );
    assert_eq!(
        gw.inner.lock().map_err(|_| "lock")?.open_calls,
        opens_after_fail
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn push_rdm_nisn_only_and_manual_override_readback_verification(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let (sem, cls, ta, emp, user) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let enr_nisn = make_enr(cls, sem, None, Some("00990009"), "Budi NISN");
    let detail = make_detail(ta, sem, cls, emp, user, "IX.A", "Informatika");
    mount_basic_peers(
        &server,
        &[detail],
        std::slice::from_ref(&enr_nisn),
        user,
        emp,
        "Bu Guru",
    )
    .await;
    seed_submission(
        &pool,
        ta,
        default_weights(),
        vec![
            sub_row(
                enr_nisn.id,
                Uuid::new_v4(),
                "UH 1",
                AssessmentType::Daily,
                Some(70.0),
                false,
            ),
            sub_row(
                enr_nisn.id,
                Uuid::new_v4(),
                "SAS",
                AssessmentType::Final,
                Some(70.0),
                false,
            ),
            sub_row(
                enr_nisn.id,
                Uuid::new_v4(),
                "Manual",
                AssessmentType::Final,
                Some(88.0),
                true,
            ),
        ],
    )
    .await?;
    let gw = FakeRdmGateway::default();
    let base_rows = RdmRows {
        rows: vec![make_rdm_row("s-nisn", "", "00990009", "70")],
        sent: false,
        weights: RdmClassWeights {
            summative: 60.0,
            final_weight: 40.0,
        },
    };
    let dropped_readback = RdmRows {
        rows: vec![make_rdm_row("s-nisn", "", "00990009", "70")],
        sent: true,
        weights: base_rows.weights,
    };
    {
        let mut st = gw.inner.lock().map_err(|_| "lock")?;
        st.templates.insert(
            RdmTemplateKind::Summative,
            build_template_xlsx(
                RdmTemplateKind::Summative,
                15,
                &[("", "00990009", "Budi NISN")],
            )?,
        );
        st.templates.insert(
            RdmTemplateKind::Sas,
            build_template_xlsx(RdmTemplateKind::Sas, 1, &[("", "00990009", "Budi NISN")])?,
        );
        st.rows_queue.push_back(base_rows.clone());
        st.rows_queue.push_back(base_rows);
        st.rows_queue.push_back(dropped_readback);
    }
    let state = build_state_with_fake(pool, &server, gw.clone(), true)?;
    save_account(
        &state,
        user,
        SaveRdmAccountRequest {
            username: "guru01".to_owned(),
            password: "pw".to_owned(),
        },
    )
    .await
    .map_err(|e| format!("{e:?}"))?;
    let res = push_rdm(
        &state,
        PushRdmInput {
            user_id: user,
            teaching_assignment_id: ta,
            confirm_resend: false,
            acting_as: ActingAs::Teacher,
            batch_id: None,
        },
    )
    .await?;
    assert_eq!(
        (res.status, res.step),
        (RdmPushStatus::Failed, Some(RdmPushStep::Send))
    );
    assert_eq!(
        res.refusal,
        Some(Refusal::new("RDM_MANUAL_SCORES_LOST").with("students", ["Budi NISN"]))
    );
    let sent = gw.inner.lock().map_err(|_| "lock")?.sent_rows.clone();
    assert_eq!(sent[0][0].score, "88");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn push_rdm_reports_snapshot_class_match_import_and_compare_stops(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let (sem, cls, ta, emp, user) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let enr = make_enr(cls, sem, Some("1001"), None, "Ahmad");
    let detail = make_detail(ta, sem, cls, emp, user, "IX.A", "Informatika");
    mount_basic_peers(
        &server,
        &[detail],
        std::slice::from_ref(&enr),
        user,
        emp,
        "Bu Guru",
    )
    .await;
    let gw = FakeRdmGateway::default();
    let state = build_state_with_fake(pool.clone(), &server, gw.clone(), true)?;
    let no_snap = push_rdm(
        &state,
        PushRdmInput {
            user_id: user,
            teaching_assignment_id: ta,
            confirm_resend: false,
            acting_as: ActingAs::Teacher,
            batch_id: None,
        },
    )
    .await?;
    assert_eq!(
        (no_snap.status, no_snap.step),
        (RdmPushStatus::Skipped, Some(RdmPushStep::Snapshot))
    );
    seed_submission(
        &pool,
        ta,
        default_weights(),
        vec![
            sub_row(
                enr.id,
                Uuid::new_v4(),
                "UH 1",
                AssessmentType::Daily,
                Some(80.0),
                false,
            ),
            sub_row(
                enr.id,
                Uuid::new_v4(),
                "SAS",
                AssessmentType::Final,
                Some(90.0),
                false,
            ),
        ],
    )
    .await?;
    save_account(
        &state,
        user,
        SaveRdmAccountRequest {
            username: "guru01".to_owned(),
            password: "pw".to_owned(),
        },
    )
    .await
    .map_err(|e| format!("{e:?}"))?;
    {
        let mut st = gw.inner.lock().map_err(|_| "lock")?;
        st.classes = vec![RdmClassEntry {
            rdm_class_id: "x".to_owned(),
            class_name: "VII.Z".to_owned(),
            subject_name: "Lain".to_owned(),
        }];
    }
    let no_cls = push_rdm(
        &state,
        PushRdmInput {
            user_id: user,
            teaching_assignment_id: ta,
            confirm_resend: false,
            acting_as: ActingAs::Teacher,
            batch_id: None,
        },
    )
    .await?;
    assert_eq!(
        (no_cls.status, no_cls.step),
        (RdmPushStatus::Failed, Some(RdmPushStep::Classes))
    );
    {
        let mut st = gw.inner.lock().map_err(|_| "lock")?;
        st.classes = vec![RdmClassEntry {
            rdm_class_id: "cls-1".to_owned(),
            class_name: "IX.A".to_owned(),
            subject_name: "Informatika".to_owned(),
        }];
        st.templates.insert(
            RdmTemplateKind::Summative,
            build_template_xlsx(RdmTemplateKind::Summative, 15, &[("1001", "", "Ahmad")])?,
        );
        st.templates.insert(
            RdmTemplateKind::Sas,
            build_template_xlsx(RdmTemplateKind::Sas, 1, &[("1001", "", "Ahmad")])?,
        );
        st.import_results.insert(
            RdmTemplateKind::Summative,
            RdmImportResult {
                imported: 1,
                rejected: 2,
                duplicates: 0,
            },
        );
        st.rows_queue.push_back(RdmRows {
            rows: vec![make_rdm_row("s1", "1001", "", "84")],
            sent: false,
            weights: RdmClassWeights {
                summative: 60.0,
                final_weight: 40.0,
            },
        });
    }
    let imp_fail = push_rdm(
        &state,
        PushRdmInput {
            user_id: user,
            teaching_assignment_id: ta,
            confirm_resend: false,
            acting_as: ActingAs::Teacher,
            batch_id: None,
        },
    )
    .await?;
    assert_eq!(
        (imp_fail.status, imp_fail.step),
        (RdmPushStatus::Failed, Some(RdmPushStep::Import))
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn push_all_holds_single_flight_permit_and_list_status_joins_all_fields(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let [sem, cls, ta, emp, user, op] = [(); 6].map(|()| Uuid::new_v4());
    let enr = make_enr(cls, sem, Some("1001"), None, "Ahmad");
    let detail = make_detail(ta, sem, cls, emp, user, "IX.A", "Informatika");
    mount_basic_peers(
        &server,
        &[detail],
        std::slice::from_ref(&enr),
        user,
        emp,
        "Bu Guru",
    )
    .await;
    sqlx::query("INSERT INTO assessment_items (teaching_assignment_id, name, type) VALUES ($1, 'UH 1', 'DAILY')")
        .bind(ta)
        .execute(&pool)
        .await?;
    seed_submission(
        &pool,
        ta,
        default_weights(),
        vec![
            sub_row(
                enr.id,
                Uuid::new_v4(),
                "UH 1",
                AssessmentType::Daily,
                Some(80.0),
                false,
            ),
            sub_row(
                enr.id,
                Uuid::new_v4(),
                "SAS",
                AssessmentType::Final,
                Some(90.0),
                false,
            ),
        ],
    )
    .await?;
    let gw = FakeRdmGateway::default();
    let entered = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    {
        let mut st = gw.inner.lock().map_err(|_| "lock")?;
        st.rows_queue.push_back(RdmRows {
            rows: vec![make_rdm_row("s1", "1001", "", "84")],
            sent: true,
            weights: RdmClassWeights {
                summative: 60.0,
                final_weight: 40.0,
            },
        });
    }
    let state = build_state_with_fake(pool.clone(), &server, gw.clone(), true)?;
    save_account(
        &state,
        user,
        SaveRdmAccountRequest {
            username: "guru01".to_owned(),
            password: "pw".to_owned(),
        },
    )
    .await
    .map_err(|e| format!("{e:?}"))?;
    gw.inner.lock().map_err(|_| "lock")?.open_hold =
        Some((Arc::clone(&entered), Arc::clone(&release)));
    let batch_id = start_push_all(&state, op, sem, false)?;
    entered.notified().await;
    let busy = start_push_all(&state, op, sem, false)
        .err()
        .ok_or("expected 409 busy")?;
    assert_eq!(busy.into_refusal().code, "RDM_PUSH_RUNNING");
    release.notify_one();
    let mut status_rows = list_status(&state, sem).await?;
    for _ in 0..200 {
        if status_rows.iter().all(|row| row.last_push.is_some()) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
        status_rows = list_status(&state, sem).await?;
    }
    assert_eq!(status_rows.len(), 1);
    assert_eq!(status_rows[0].teacher_name.as_deref(), Some("Bu Guru"));
    assert!(status_rows[0].account_verified && status_rows[0].has_snapshot);
    let last = status_rows[0].last_push.as_ref().ok_or("last push")?;
    assert_eq!(
        (last.status, last.batch_id),
        (RdmPushStatus::Skipped, Some(batch_id))
    );
    gw.inner.lock().map_err(|_| "lock")?.open_hold = None;
    let cipher = assessment_service::modules::rdm::cipher::RdmCredentialCipher::new([7_u8; 32]);
    let batch2 = Uuid::new_v4();
    run_push_all(&state, batch2, op, sem, false, &cipher).await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn push_rdm_match_compare_busy_and_forbidden_guards(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let (sem, cls, ta, emp, user, other) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let enr = make_enr(cls, sem, Some("1001"), None, "Ahmad");
    let detail = make_detail(ta, sem, cls, emp, user, "IX.A", "Informatika");
    mount_basic_peers(
        &server,
        &[detail],
        std::slice::from_ref(&enr),
        user,
        emp,
        "Bu Guru",
    )
    .await;
    wiremock::Mock::given(wiremock::matchers::method("GET"))
        .and(wiremock::matchers::path(format!(
            "/employees/by-user/{other}"
        )))
        .respond_with(
            wiremock::ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({ "data": { "employeeId": null } })),
        )
        .mount(&server)
        .await;
    seed_submission(
        &pool,
        ta,
        default_weights(),
        vec![
            sub_row(
                enr.id,
                Uuid::new_v4(),
                "UH 1",
                AssessmentType::Daily,
                Some(80.0),
                false,
            ),
            sub_row(
                enr.id,
                Uuid::new_v4(),
                "SAS",
                AssessmentType::Final,
                Some(90.0),
                false,
            ),
        ],
    )
    .await?;
    let gw = FakeRdmGateway::default();
    let state = build_state_with_fake(pool, &server, gw.clone(), true)?;
    save_account(
        &state,
        user,
        SaveRdmAccountRequest {
            username: "guru01".to_owned(),
            password: "pw".to_owned(),
        },
    )
    .await
    .map_err(|e| format!("{e:?}"))?;
    let forbidden = push_rdm(
        &state,
        PushRdmInput {
            user_id: other,
            teaching_assignment_id: ta,
            confirm_resend: false,
            acting_as: ActingAs::Teacher,
            batch_id: None,
        },
    )
    .await
    .err()
    .ok_or("expected 403")?;
    assert!(matches!(forbidden, AppError::Forbidden { .. }));
    let held = state.rdm_push_lock.try_acquire()?;
    let busy = push_rdm(
        &state,
        PushRdmInput {
            user_id: user,
            teaching_assignment_id: ta,
            confirm_resend: false,
            acting_as: ActingAs::Teacher,
            batch_id: None,
        },
    )
    .await
    .err()
    .ok_or("expected 409")?;
    assert_eq!(busy.into_refusal().code, "RDM_PUSH_RUNNING");
    drop(held);
    {
        let mut st = gw.inner.lock().map_err(|_| "lock")?;
        st.templates.insert(
            RdmTemplateKind::Summative,
            build_template_xlsx(RdmTemplateKind::Summative, 15, &[("9999", "", "Asing")])?,
        );
        st.templates.insert(
            RdmTemplateKind::Sas,
            build_template_xlsx(RdmTemplateKind::Sas, 1, &[("1001", "", "Ahmad")])?,
        );
        st.rows_queue.push_back(RdmRows {
            rows: vec![make_rdm_row("s1", "1001", "", "84")],
            sent: false,
            weights: RdmClassWeights {
                summative: 60.0,
                final_weight: 40.0,
            },
        });
    }
    let match_err = push_rdm(
        &state,
        PushRdmInput {
            user_id: user,
            teaching_assignment_id: ta,
            confirm_resend: false,
            acting_as: ActingAs::Teacher,
            batch_id: None,
        },
    )
    .await?;
    assert_eq!(
        (match_err.status, match_err.step),
        (RdmPushStatus::Failed, Some(RdmPushStep::Match))
    );
    {
        let mut st = gw.inner.lock().map_err(|_| "lock")?;
        st.templates.insert(
            RdmTemplateKind::Summative,
            build_template_xlsx(RdmTemplateKind::Summative, 15, &[("1001", "", "Ahmad")])?,
        );
        st.rows_queue.push_back(RdmRows {
            rows: vec![make_rdm_row("s1", "1001", "", "84")],
            sent: false,
            weights: RdmClassWeights {
                summative: 60.0,
                final_weight: 40.0,
            },
        });
        st.rows_queue.push_back(RdmRows {
            rows: vec![make_rdm_row("s1", "1001", "", "50")],
            sent: false,
            weights: RdmClassWeights {
                summative: 60.0,
                final_weight: 40.0,
            },
        });
    }
    let diff_err = push_rdm(
        &state,
        PushRdmInput {
            user_id: user,
            teaching_assignment_id: ta,
            confirm_resend: false,
            acting_as: ActingAs::Teacher,
            batch_id: None,
        },
    )
    .await?;
    assert_eq!(
        (diff_err.status, diff_err.step),
        (RdmPushStatus::Failed, Some(RdmPushStep::Compare))
    );
    assert_eq!(
        (
            diff_err.differences.len(),
            diff_err.differences[0].app,
            diff_err.differences[0].rdm
        ),
        (1, Some(84), 50)
    );
    Ok(())
}

#[test]
fn save_rdm_account_request_redacts_password_in_debug() {
    let req = SaveRdmAccountRequest {
        username: "guru01".to_owned(),
        password: "top-secret-password".to_owned(),
    };
    let dbg = format!("{req:?}");
    assert!(
        dbg.contains("guru01")
            && dbg.contains("[REDACTED]")
            && !dbg.contains("top-secret-password")
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn push_rdm_manual_override_only_student_happy_readback_and_zero_weight_sync(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let (sem, cls, ta, emp, user) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let enr_norm = make_enr(cls, sem, Some("1001"), None, "Ahmad");
    let enr_only = make_enr(cls, sem, None, Some("00990077"), "Citra Manual");
    let detail = make_detail(ta, sem, cls, emp, user, "IX.A", "Informatika");
    mount_basic_peers(
        &server,
        &[detail],
        &[enr_norm.clone(), enr_only.clone()],
        user,
        emp,
        "Bu Guru",
    )
    .await;
    seed_submission(
        &pool,
        ta,
        default_weights(),
        vec![
            sub_row(
                enr_norm.id,
                Uuid::new_v4(),
                "UH 1",
                AssessmentType::Daily,
                Some(80.0),
                false,
            ),
            sub_row(
                enr_norm.id,
                Uuid::new_v4(),
                "SAS",
                AssessmentType::Final,
                Some(90.0),
                false,
            ),
            sub_row(
                enr_only.id,
                Uuid::new_v4(),
                "Manual",
                AssessmentType::Final,
                Some(91.0),
                true,
            ),
        ],
    )
    .await?;
    let gw = FakeRdmGateway::default();
    let tpl_students = [("1001", "", "Ahmad"), ("", "00990077", "Citra Manual")];
    let after = RdmRows {
        rows: vec![
            make_rdm_row("s1", "1001", "", "84"),
            make_rdm_row("s2", "", "00990077", "0"),
        ],
        sent: false,
        weights: RdmClassWeights {
            summative: 0.0,
            final_weight: 0.0,
        },
    };
    let readback = RdmRows {
        rows: vec![
            make_rdm_row("s1", "1001", "", "84"),
            make_rdm_row("s2", "", "00990077", "91"),
        ],
        sent: true,
        weights: RdmClassWeights {
            summative: 60.0,
            final_weight: 40.0,
        },
    };
    {
        let mut st = gw.inner.lock().map_err(|_| "lock")?;
        st.templates.insert(
            RdmTemplateKind::Summative,
            build_template_xlsx(RdmTemplateKind::Summative, 15, &tpl_students)?,
        );
        st.templates.insert(
            RdmTemplateKind::Sas,
            build_template_xlsx(RdmTemplateKind::Sas, 1, &tpl_students)?,
        );
        st.rows_queue.extend([after.clone(), after, readback]);
    }
    let state = build_state_with_fake(pool, &server, gw.clone(), true)?;
    save_account(
        &state,
        user,
        SaveRdmAccountRequest {
            username: "guru01".to_owned(),
            password: "pw".to_owned(),
        },
    )
    .await
    .map_err(|e| format!("{e:?}"))?;
    let ok = push_rdm(
        &state,
        PushRdmInput {
            user_id: user,
            teaching_assignment_id: ta,
            confirm_resend: false,
            acting_as: ActingAs::Teacher,
            batch_id: None,
        },
    )
    .await?;
    let st = gw.inner.lock().map_err(|_| "lock")?;
    assert_eq!(
        (
            ok.status,
            ok.written,
            st.saved_weights.len(),
            st.sent_rows[0][1].score.as_str()
        ),
        (RdmPushStatus::Success, 2, 1, "91")
    );
    Ok(())
}
