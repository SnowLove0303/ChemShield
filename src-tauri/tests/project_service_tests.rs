use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use universal_compliance_shell_lib::core::cas::CasInputRow;
use universal_compliance_shell_lib::core::report::OverallVerdict;
use universal_compliance_shell_lib::domain::project_service::{
    archive_compliance_evaluation, compare_evaluation_history, create_project,
    get_evaluation_history_detail, get_project_records_detail, list_project_overviews,
    remove_evaluation_history, remove_project, update_project,
};
use universal_compliance_shell_lib::domain::regulation_pack::import_regulation_pack_str;
use universal_compliance_shell_lib::domain::report_service::{
    execute_compliance_check, RegulationSelection,
};
use universal_compliance_shell_lib::domain::sync::{
    compute_sha256_hex, verify_and_apply_downloaded_payload, RemoteCatalogEntry, RemoteManifest,
    RemoteRegulationEntry, SyncState,
};
use universal_compliance_shell_lib::infra::db::{
    catalog::open_and_init_catalog, open_and_init, repo::get_evaluation_result_by_id,
};

const EU_ROHS_JSON: &str = include_str!("../../schemas/regulations/eu_rohs.json");
const CN_ROHS_JSON: &str = include_str!("../../schemas/regulations/cn_rohs.json");

struct TempProjectDb {
    dir: PathBuf,
    db_path: PathBuf,
}

impl TempProjectDb {
    fn create(tag: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("chemshield_proj_test_{tag}_{nanos}"));
        std::fs::create_dir_all(&dir).expect("create temp test dir");
        let db_path = dir.join("compliance.db");
        let mut conn = open_and_init(&db_path).expect("init sqlite");
        import_regulation_pack_str(&mut conn, EU_ROHS_JSON).expect("seed eu_rohs");
        Self { dir, db_path }
    }
}

impl Drop for TempProjectDb {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn project_records_archive_sanitized_snapshots_diff_and_cascade_delete() {
    let tmp = TempProjectDb::create("lifecycle");

    // 1. Create and update project
    let created = create_project(&tmp.db_path, "Alpha Coating", Some("Acme Corp")).expect("create");
    let renamed = update_project(&tmp.db_path, &created.id, "Alpha Waterborne", Some("Acme Global"))
        .expect("update");
    assert_eq!(renamed.name, "Alpha Waterborne");

    // 2. Run initial compliance check containing a FAIL concentration (7440-43-9 @ 150 ppm)
    let v1_rows = vec![CasInputRow {
        row_id: "r1".into(),
        cas_no: "7440-43-9".into(),
        content_raw: Some("150".into()),
        unit: "ppm".into(),
        material_note: Some("Cadmium pigment".into()),
    }];
    let v1_report = execute_compliance_check(&tmp.db_path, None, &v1_rows, RegulationSelection::All)
        .expect("check v1");
    assert_eq!(v1_report.summary.overall_verdict, OverallVerdict::Fail);

    let v1_saved = archive_compliance_evaluation(&tmp.db_path, &created.id, "WP-101", &v1_report)
        .expect("archive v1");
    assert_eq!(v1_saved.overall_verdict, Some(OverallVerdict::Fail));

    // Verify Option B zero raw concentration persisted in SQLite
    let conn = open_and_init(&tmp.db_path).expect("reopen");
    let raw_record = get_evaluation_result_by_id(&conn, &v1_saved.id)
        .expect("query raw record")
        .expect("record exists");
    assert!(
        !raw_record.result_json.contains("150 ppm")
            && !raw_record.result_json.contains("converted_ppm_display")
            && !raw_record.result_json.contains("input_display"),
        "Option B sanitized snapshot leaked concentration fields: {}",
        raw_record.result_json
    );
    drop(conn);

    // 3. Re-check updated formulation without regulated metals (clean solvent 7732-18-5)
    let v2_rows = vec![CasInputRow {
        row_id: "r1".into(),
        cas_no: "7732-18-5".into(),
        content_raw: Some("88.5".into()),
        unit: "%".into(),
        material_note: Some("DI water".into()),
    }];
    let v2_report = execute_compliance_check(&tmp.db_path, None, &v2_rows, RegulationSelection::All)
        .expect("check v2");
    assert_eq!(v2_report.summary.overall_verdict, OverallVerdict::Pass);
    let v2_saved = archive_compliance_evaluation(&tmp.db_path, &created.id, "WP-101", &v2_report)
        .expect("archive v2");

    // 4. Inspect detail, diff, and confirm user data survives subsequent regulation import
    let detail = get_project_records_detail(&tmp.db_path, &created.id).expect("project detail");
    assert_eq!(detail.models.len(), 1);
    assert_eq!(detail.models[0].evaluation_count, 2);
    assert_eq!(detail.history.len(), 2);

    let v2_detail = get_evaluation_history_detail(&tmp.db_path, &v2_saved.id).expect("v2 detail");
    assert!(v2_detail.snapshot.sanitized);

    let diff = compare_evaluation_history(&tmp.db_path, &v1_saved.id, &v2_saved.id).expect("diff");
    assert_eq!(diff.older_verdict, OverallVerdict::Fail);
    assert_eq!(diff.newer_verdict, OverallVerdict::Pass);
    assert!(
        diff.finding_changes
            .iter()
            .any(|f| f.cas_no == "7440-43-9" && f.change_kind == "RESOLVED"),
        "expected resolved cadmium finding in diff"
    );

    // Importing a new regulation pack must preserve all project & history records untouched
    let mut conn = open_and_init(&tmp.db_path).expect("reopen for pack import");
    import_regulation_pack_str(&mut conn, CN_ROHS_JSON).expect("import cn_rohs");
    drop(conn);

    let overviews = list_project_overviews(&tmp.db_path, Some("Waterborne")).expect("list overviews");
    assert_eq!(overviews.len(), 1);
    assert_eq!(overviews[0].model_count, 1);
    assert_eq!(overviews[0].evaluation_count, 2);

    // 5. Delete single evaluation, then cascade-delete project
    remove_evaluation_history(&tmp.db_path, &v1_saved.id).expect("remove v1");
    let after_del = get_project_records_detail(&tmp.db_path, &created.id).expect("detail after del");
    assert_eq!(after_del.history.len(), 1);

    remove_project(&tmp.db_path, &created.id).expect("cascade delete project");
    assert!(list_project_overviews(&tmp.db_path, None)
        .expect("empty list")
        .is_empty());
}

#[test]
fn rule_hot_sync_preserves_user_projects_and_evaluation_history() {
    let tmp = TempProjectDb::create("sync_preserve");
    let catalog_path = tmp.dir.join("cas_catalog.db");

    let proj = create_project(&tmp.db_path, "Customer Beta", Some("Beta Co")).expect("create");
    let rows = vec![CasInputRow {
        row_id: "r1".into(),
        cas_no: "7440-43-9".into(),
        content_raw: Some("50".into()),
        unit: "ppm".into(),
        material_note: None,
    }];
    let report =
        execute_compliance_check(&tmp.db_path, None, &rows, RegulationSelection::All).expect("run");
    let saved =
        archive_compliance_evaluation(&tmp.db_path, &proj.id, "BETA-M1", &report).expect("save");

    // Simulate online hot-sync applying CN_ROHS pack + catalog update
    let pack_bytes = CN_ROHS_JSON.as_bytes().to_vec();
    let pack_sha = compute_sha256_hex(&pack_bytes);
    let cat_bytes = b"7440-43-9\t\xE9\x95\x89\tCadmium\t\tIECSC\n".to_vec();
    let cat_sha = compute_sha256_hex(&cat_bytes);
    let manifest = RemoteManifest {
        schema_version: "1.0".into(),
        generated_at: "2026-12-08T14:20:00Z".into(),
        catalog: RemoteCatalogEntry {
            path: "schemas/catalogs/iecsc_cas_catalog.tsv".into(),
            sha256: cat_sha,
            line_count: 1,
        },
        regulations: vec![RemoteRegulationEntry {
            code: "CN_ROHS".into(),
            name_zh: "中国RoHS".into(),
            version: "GB 26572-2025".into(),
            rule_count: 111,
            path: "schemas/regulations/cn_rohs.json".into(),
            sha256: pack_sha,
        }],
    };
    let mut comp_conn = open_and_init(&tmp.db_path).expect("reopen comp");
    let mut cat_conn = open_and_init_catalog(&catalog_path).expect("open cat");
    let mut sync_state = SyncState::default();
    let (applied, cat_rows) = verify_and_apply_downloaded_payload(
        &mut comp_conn,
        &mut cat_conn,
        &mut sync_state,
        &manifest,
        &[(manifest.regulations[0].clone(), pack_bytes)],
        Some(&cat_bytes),
    )
    .expect("apply hot sync");
    assert_eq!(applied, vec!["CN_ROHS"]);
    assert_eq!(cat_rows, 1);
    drop(comp_conn);
    drop(cat_conn);

    // User project and evaluation snapshot must remain completely intact
    let overviews = list_project_overviews(&tmp.db_path, None).expect("overviews");
    assert_eq!(overviews.len(), 1);
    assert_eq!(overviews[0].id, proj.id);
    assert_eq!(overviews[0].evaluation_count, 1);

    let detail = get_evaluation_history_detail(&tmp.db_path, &saved.id).expect("history intact");
    assert_eq!(detail.model_code, "BETA-M1");
}

#[test]
fn snapshot_diff_keeps_strictest_duplicate_cas_verdict_and_skips_unchanged_pass() {
    let tmp = TempProjectDb::create("diff_edge");
    let mut conn = open_and_init(&tmp.db_path).expect("reopen");
    let whitelist_pack = r#"{
      "schema_version": "1.0",
      "regulation": {
        "code": "WL_TEST",
        "name_zh": "白名单测试法规",
        "name_en": null,
        "country_region": "TEST",
        "industry": "测试",
        "version": "1.0"
      },
      "groups": [
        { "code": "GRP_WL", "name_zh": "准用组", "name_en": null, "kind": "GROUP" }
      ],
      "rules": [
        {
          "group_code": "GRP_WL",
          "cas_no": "7732-18-5",
          "substance_name": "水",
          "rule_mode": "WHITELIST",
          "limit_value": null,
          "limit_unit": "ppm",
          "scope": "溶剂"
        }
      ]
    }"#;
    import_regulation_pack_str(&mut conn, whitelist_pack).expect("import whitelist pack");
    drop(conn);

    let proj = create_project(&tmp.db_path, "Dup Diff Project", None).expect("create project");
    // Older run: duplicate 7440-43-9 (Row 1 = 10 ppm warn, Row 2 = 200 ppm fail) + 7732-18-5 Pass + 64742-95-6 NotWhitelisted
    let older_rows = vec![
        CasInputRow {
            row_id: "r1".into(),
            cas_no: "7440-43-9".into(),
            content_raw: Some("10".into()),
            unit: "ppm".into(),
            material_note: Some("trace".into()),
        },
        CasInputRow {
            row_id: "r2".into(),
            cas_no: "7440-43-9".into(),
            content_raw: Some("200".into()),
            unit: "ppm".into(),
            material_note: Some("main".into()),
        },
        CasInputRow {
            row_id: "r3".into(),
            cas_no: "7732-18-5".into(),
            content_raw: Some("50".into()),
            unit: "%".into(),
            material_note: None,
        },
        CasInputRow {
            row_id: "r4".into(),
            cas_no: "64742-95-6".into(),
            content_raw: Some("10".into()),
            unit: "%".into(),
            material_note: None,
        },
    ];
    let older_rep =
        execute_compliance_check(&tmp.db_path, None, &older_rows, RegulationSelection::All)
            .expect("older eval");
    let older_saved =
        archive_compliance_evaluation(&tmp.db_path, &proj.id, "DUP-M1", &older_rep).expect("save");

    // Newer run: remove 7440-43-9 & 64742-95-6, keep 7732-18-5 Pass
    let newer_rows = vec![CasInputRow {
        row_id: "r3".into(),
        cas_no: "7732-18-5".into(),
        content_raw: Some("99".into()),
        unit: "%".into(),
        material_note: None,
    }];
    let newer_rep =
        execute_compliance_check(&tmp.db_path, None, &newer_rows, RegulationSelection::All)
            .expect("newer eval");
    let newer_saved =
        archive_compliance_evaluation(&tmp.db_path, &proj.id, "DUP-M1", &newer_rep).expect("save");

    let diff = compare_evaluation_history(&tmp.db_path, &older_saved.id, &newer_saved.id)
        .expect("compare diff");
    let wl_change = diff
        .regulation_changes
        .iter()
        .find(|r| r.regulation_code == "WL_TEST")
        .expect("wl regulation change");
    assert_eq!(wl_change.change_kind, "VERDICT_CHANGED");
    assert_eq!(wl_change.older_review_count, 3);
    assert_eq!(wl_change.newer_review_count, 0);

    // Duplicate 7440-43-9 against EU_ROHS must record strictest Fail ("超标") before resolving!
    let rohs_cd = diff
        .finding_changes
        .iter()
        .find(|f| f.cas_no == "7440-43-9" && f.regulation_code == "EU_ROHS")
        .expect("rohs cadmium diff");
    assert_eq!(rohs_cd.older_outcome_label.as_deref(), Some("超标"));
    assert_eq!(rohs_cd.change_kind, "RESOLVED");

    // Unchanged Pass -> Pass (7732-18-5 in WL_TEST) must NOT pollute finding_changes
    assert!(
        !diff
            .finding_changes
            .iter()
            .any(|f| f.cas_no == "7732-18-5" && f.change_kind == "UNCHANGED"),
        "Pass->Pass should be filtered out from finding_changes"
    );
}
