use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use universal_compliance_shell_lib::core::cas::CasInputRow;
use universal_compliance_shell_lib::core::report::{CheckOutcome, OverallVerdict};
use universal_compliance_shell_lib::domain::regulation_pack::import_regulation_pack_str;
use universal_compliance_shell_lib::domain::report_service::{
    execute_compliance_check, execute_compliance_check_request, list_available_regulations,
    ComplianceCheckRequest, RegulationSelection,
};
use universal_compliance_shell_lib::infra::db::{
    catalog::{open_and_init_catalog, sync_catalog_from_tsv_str},
    open_and_init,
};

const EU_ROHS_JSON: &str = include_str!("../../schemas/regulations/eu_rohs.json");
const CN_ROHS_JSON: &str = include_str!("../../schemas/regulations/cn_rohs.json");
const EU_REACH_SVHC_JSON: &str = include_str!("../../schemas/regulations/eu_reach_svhc.json");
const BSBL_JSON: &str = include_str!("../../schemas/regulations/bsbl.json");
const EU_REACH_ANNEX_XVII_JSON: &str = include_str!("../../schemas/regulations/eu_reach_annex_xvii.json");
const CAS_CATALOG_TSV: &str = include_str!("../../schemas/catalogs/iecsc_cas_catalog.tsv");

struct TempSeedDbs {
    dir: PathBuf,
    db_path: PathBuf,
    catalog_db_path: PathBuf,
}

impl TempSeedDbs {
    fn create(tag: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("chemshield_api_test_{tag}_{nanos}"));
        std::fs::create_dir_all(&dir).expect("create temp test dir");
        let db_path = dir.join("compliance.db");
        let catalog_db_path = dir.join("cas_catalog.db");

        let mut conn = open_and_init(&db_path).expect("init temp compliance db");
        for pack in [
            BSBL_JSON,
            CN_ROHS_JSON,
            EU_REACH_ANNEX_XVII_JSON,
            EU_REACH_SVHC_JSON,
            EU_ROHS_JSON,
        ] {
            import_regulation_pack_str(&mut conn, pack).expect("import regulation pack");
        }

        let mut cat_conn = open_and_init_catalog(&catalog_db_path).expect("init temp catalog db");
        sync_catalog_from_tsv_str(&mut cat_conn, CAS_CATALOG_TSV).expect("sync catalog");

        Self {
            dir,
            db_path,
            catalog_db_path,
        }
    }
}

impl Drop for TempSeedDbs {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn send_raw_http(addr: &str, request: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(addr).expect("connect to chemshield_api server");
    stream.write_all(request.as_bytes()).expect("write HTTP request");
    stream.flush().expect("flush HTTP request");

    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).expect("read HTTP response");
    let text = String::from_utf8(raw).expect("UTF-8 HTTP response");
    let (head, body) = text.split_once("\r\n\r\n").expect("HTTP header/body separator");
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .expect("HTTP status code");
    (status, body.to_owned())
}

#[test]
fn report_service_evaluates_all_regulations_and_code_selection() {
    let dbs = TempSeedDbs::create("service");
    let regs = list_available_regulations(&dbs.db_path, &[], &[], None).expect("list regs");
    assert_eq!(regs.len(), 5);

    let rows = vec![
        CasInputRow {
            row_id: "1".into(),
            cas_no: "7440-43-9".into(),
            content_raw: Some("150".into()),
            unit: "ppm".into(),
            material_note: None,
        },
        CasInputRow {
            row_id: "2".into(),
            cas_no: "117-81-7".into(),
            content_raw: Some("600".into()),
            unit: "ppm".into(),
            material_note: None,
        },
    ];

    let all_report = execute_compliance_check(
        &dbs.db_path,
        Some(&dbs.catalog_db_path),
        &rows,
        RegulationSelection::All,
    )
    .expect("execute all");
    assert_eq!(all_report.sections.len(), 5);
    assert_eq!(all_report.summary.overall_verdict, OverallVerdict::Fail);
    assert!(
        all_report.input_rows[0]
            .substance_name_zh
            .as_deref()
            .is_some_and(|name| name.contains("镉"))
    );

    // Select single regulation by code (case-insensitive)
    let rohs_only = execute_compliance_check_request(
        &dbs.db_path,
        Some(&dbs.catalog_db_path),
        &ComplianceCheckRequest {
            rows,
            regulations: vec!["eu_rohs".into()],
            all_regulations: false,
            scenario_profile: None,
        },
    )
    .expect("execute rohs by code");
    assert_eq!(rohs_only.sections.len(), 1);
    assert_eq!(rohs_only.sections[0].regulation_code, "EU_ROHS");
    assert_eq!(rohs_only.sections[0].items[0].outcome, CheckOutcome::Fail);
    assert_eq!(rohs_only.sections[0].items[1].outcome, CheckOutcome::RestrictedWarn);

    // Unknown code returns clear error
    let err = execute_compliance_check(
        &dbs.db_path,
        None,
        &[],
        RegulationSelection::Refs(vec!["NON_EXISTENT".into()]),
    )
    .expect_err("unknown regulation should fail");
    assert!(err.contains("NON_EXISTENT"));
}

#[test]
fn chemshield_api_cli_and_http_serve_execute_end_to_end() {
    let dbs = TempSeedDbs::create("bin");
    let bin_path = env!("CARGO_BIN_EXE_chemshield_api");

    // 1. CLI `regulations`
    let regs_out = Command::new(bin_path)
        .args(["regulations", "--db"])
        .arg(&dbs.db_path)
        .output()
        .expect("run chemshield_api regulations");
    assert!(regs_out.status.success(), "{:?}", regs_out);
    let regs_json: serde_json::Value =
        serde_json::from_slice(&regs_out.stdout).expect("parse regulations json");
    assert_eq!(regs_json["ok"], true);
    assert_eq!(regs_json["count"], 5);

    // 2. CLI `check --all`
    let payload = serde_json::json!([
        {"row_id": "1", "cas_no": "7440-43-9", "content_raw": "150", "unit": "ppm"},
        {"row_id": "2", "cas_no": "117-81-7", "content_raw": "600", "unit": "ppm"}
    ])
    .to_string();
    let check_out = Command::new(bin_path)
        .args(["check", "--db"])
        .arg(&dbs.db_path)
        .args(["--catalog-db"])
        .arg(&dbs.catalog_db_path)
        .args(["--all", "--rows-json", &payload])
        .output()
        .expect("run chemshield_api check");
    assert!(check_out.status.success(), "{:?}", check_out);
    let check_json: serde_json::Value =
        serde_json::from_slice(&check_out.stdout).expect("parse check json");
    assert_eq!(check_json["ok"], true);
    assert_eq!(check_json["report"]["summary"]["regulation_count"], 5);

    // 3. HTTP REST `serve --port 0`
    let mut child = Command::new(bin_path)
        .args(["serve", "--host", "127.0.0.1", "--port", "0", "--db"])
        .arg(&dbs.db_path)
        .args(["--catalog-db"])
        .arg(&dbs.catalog_db_path)
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn chemshield_api serve");

    let mut ready_line = String::new();
    {
        let stdout = child.stdout.as_mut().expect("child stdout");
        let mut reader = BufReader::new(stdout);
        reader.read_line(&mut ready_line).expect("read ready line");
    }
    let ready_val: serde_json::Value =
        serde_json::from_str(&ready_line).expect("parse server ready JSON");
    let listening = ready_val["listening"].as_str().expect("listening URL");
    let addr = listening.strip_prefix("http://").expect("http prefix");

    let (health_status, health_body) =
        send_raw_http(addr, "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert_eq!(health_status, 200);
    assert!(health_body.contains("\"ok\":true"));

    let (list_status, list_body) =
        send_raw_http(addr, "GET /api/regulations HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert_eq!(list_status, 200);
    let list_json: serde_json::Value = serde_json::from_str(&list_body).expect("parse list body");
    assert_eq!(list_json["count"], 5);

    let req_body = serde_json::json!({
        "all_regulations": true,
        "rows": [
            {"row_id": "1", "cas_no": "7440-43-9", "content_raw": "150", "unit": "ppm"},
            {"row_id": "2", "cas_no": "117-81-7", "content_raw": "600", "unit": "ppm"}
        ]
    })
    .to_string();
    let http_post = format!(
        "POST /api/check HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        req_body.len(),
        req_body
    );
    let (post_status, post_body) = send_raw_http(addr, &http_post);
    assert_eq!(post_status, 200);
    let post_json: serde_json::Value = serde_json::from_str(&post_body).expect("parse post body");
    assert_eq!(post_json["ok"], true);
    assert_eq!(post_json["report"]["summary"]["regulation_count"], 5);
    assert_eq!(post_json["report"]["summary"]["overall_verdict"], "FAIL");

    let _ = child.kill();
    let _ = child.wait();
}

#[test]
fn undisclosed_cas_placeholders_evaluate_as_missing_cas_while_numeric_typo_still_fails() {
    let dbs = TempSeedDbs::create("undisclosed");

    let rows = vec![
        CasInputRow {
            row_id: "r1".to_owned(),
            cas_no: "商业机密".to_owned(),
            content_raw: Some("35-45".to_owned()),
            unit: "%".to_owned(),
            material_note: Some("封闭型脂肪族聚异氰酸酯".to_owned()),
        },
        CasInputRow {
            row_id: "r2".to_owned(),
            cas_no: "CBI".to_owned(),
            content_raw: Some("5-10".to_owned()),
            unit: "%".to_owned(),
            material_note: Some("保密助剂".to_owned()),
        },
        CasInputRow {
            row_id: "r3".to_owned(),
            cas_no: "67-64-1".to_owned(),
            content_raw: Some("0.1-1".to_owned()),
            unit: "%".to_owned(),
            material_note: Some("丙酮".to_owned()),
        },
    ];

    let report = execute_compliance_check(
        &dbs.db_path,
        Some(&dbs.catalog_db_path),
        &rows,
        RegulationSelection::All,
    )
    .expect("generate compliance report with undisclosed CAS");

    assert_eq!(report.sections.len(), 5);
    assert_eq!(report.summary.missing_cas_count, 2 * report.sections.len());
    assert_ne!(report.summary.overall_verdict, OverallVerdict::Pass);
    assert!(report.sections.iter().all(|sec| sec.summary.missing_cas_count == 2));
    assert!(report.sections[0]
        .items
        .iter()
        .take(2)
        .all(|item| item.outcome == CheckOutcome::MissingCas));

    let validation = universal_compliance_shell_lib::core::cas::validate_cas_batch_with_tokens(
        &[
            CasInputRow {
                row_id: "bad-1".to_owned(),
                cas_no: "7439-92-2".to_owned(),
                content_raw: Some("10".to_owned()),
                unit: "ppm".to_owned(),
                material_note: None,
            },
            CasInputRow {
                row_id: "cbi-punct-1".to_owned(),
                cas_no: "Trade-Secret".to_owned(),
                content_raw: Some("30".to_owned()),
                unit: "%".to_owned(),
                material_note: None,
            },
            CasInputRow {
                row_id: "cbi-punct-2".to_owned(),
                cas_no: "(商业机密)".to_owned(),
                content_raw: Some("20".to_owned()),
                unit: "%".to_owned(),
                material_note: None,
            },
            CasInputRow {
                row_id: "cbi-punct-3".to_owned(),
                cas_no: "Confidential.".to_owned(),
                content_raw: Some("10".to_owned()),
                unit: "%".to_owned(),
                material_note: None,
            },
        ],
        universal_compliance_shell_lib::domain::undisclosed_tokens::get_undisclosed_cas_tokens(),
    );
    assert_eq!(validation.error_count, 1);
    assert_eq!(validation.valid_count, 3);
    assert_eq!(validation.duplicate_count, 0);
    assert_eq!(
        validation.rows[0].status,
        universal_compliance_shell_lib::core::cas::ValidationSeverity::Error
    );
    assert_eq!(
        validation.rows[1].subject_kind,
        universal_compliance_shell_lib::core::cas::CasSubjectKind::Undisclosed
    );
    assert_eq!(
        validation.rows[2].subject_kind,
        universal_compliance_shell_lib::core::cas::CasSubjectKind::Undisclosed
    );
    assert_eq!(
        validation.rows[3].subject_kind,
        universal_compliance_shell_lib::core::cas::CasSubjectKind::Undisclosed
    );
}

#[test]
fn chemshield_api_serves_web_validation_names_facets_static_spa_and_guards_traversal() {
    let dbs = TempSeedDbs::create("web_spa");
    let web_dir = dbs.dir.join("dist-web");
    let assets_dir = web_dir.join("assets");
    std::fs::create_dir_all(&assets_dir).expect("create web assets dir");
    std::fs::write(web_dir.join("index.html"), "<!doctype html><html><body>ChemShield Web</body></html>")
        .expect("write index.html");
    std::fs::write(assets_dir.join("app.js"), "console.log('chemshield-web');")
        .expect("write app.js");

    let bin_path = env!("CARGO_BIN_EXE_chemshield_api");
    let mut child = Command::new(bin_path)
        .args(["serve", "--host", "127.0.0.1", "--port", "0", "--db"])
        .arg(&dbs.db_path)
        .args(["--catalog-db"])
        .arg(&dbs.catalog_db_path)
        .args(["--web-dir"])
        .arg(&web_dir)
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn chemshield_api serve with web-dir");

    let mut ready_line = String::new();
    {
        let stdout = child.stdout.as_mut().expect("child stdout");
        let mut reader = BufReader::new(stdout);
        reader.read_line(&mut ready_line).expect("read ready line");
    }
    let ready_val: serde_json::Value =
        serde_json::from_str(&ready_line).expect("parse ready JSON");
    let listening = ready_val["listening"].as_str().expect("listening URL");
    let addr = listening.strip_prefix("http://").expect("http prefix");

    // 1. Regulations includes facets
    let (reg_status, reg_body) =
        send_raw_http(addr, "GET /api/regulations HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert_eq!(reg_status, 200);
    let reg_json: serde_json::Value = serde_json::from_str(&reg_body).expect("parse reg JSON");
    assert_eq!(reg_json["count"], 5);
    assert!(reg_json["facets"]["countries"].is_array());
    assert!(reg_json["facets"]["industries"].is_array());

    // 2. POST /api/cas/validate supports undisclosed tokens and rejects check-digit errors
    let val_req = serde_json::json!({
        "rows": [
            {"row_id": "1", "cas_no": "商业机密", "content_raw": "35-45", "unit": "%"},
            {"row_id": "2", "cas_no": "7440-43-9", "content_raw": "10", "unit": "ppm"},
            {"row_id": "3", "cas_no": "7439-92-2", "content_raw": "5", "unit": "ppm"}
        ]
    })
    .to_string();
    let val_http = format!(
        "POST /api/cas/validate HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        val_req.len(),
        val_req
    );
    let (val_status, val_body) = send_raw_http(addr, &val_http);
    assert_eq!(val_status, 200);
    let val_json: serde_json::Value = serde_json::from_str(&val_body).expect("parse validate JSON");
    assert_eq!(val_json["validation"]["valid_count"], 2);
    assert_eq!(val_json["validation"]["error_count"], 1);
    assert_eq!(val_json["validation"]["can_run_check"], false);

    // 3. POST /api/cas/resolve-names returns catalog entries read-only
    let name_req = serde_json::json!({"cas_numbers": ["7440-43-9"]}).to_string();
    let name_http = format!(
        "POST /api/cas/resolve-names HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        name_req.len(),
        name_req
    );
    let (name_status, name_body) = send_raw_http(addr, &name_http);
    assert_eq!(name_status, 200);
    assert!(name_body.contains("7440-43-9"));

    // 4. Static SPA serving + SPA fallback + missing asset 404 + path traversal 403
    let (root_status, root_body) = send_raw_http(addr, "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert_eq!(root_status, 200);
    assert!(root_body.contains("ChemShield Web"));

    let (js_status, js_body) =
        send_raw_http(addr, "GET /assets/app.js HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert_eq!(js_status, 200);
    assert!(js_body.contains("chemshield-web"));

    let (spa_status, spa_body) =
        send_raw_http(addr, "GET /screening/workspace HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert_eq!(spa_status, 200);
    assert!(spa_body.contains("ChemShield Web"));

    let (miss_status, _) =
        send_raw_http(addr, "GET /assets/missing.js HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert_eq!(miss_status, 404);

    let (trav_status, _) =
        send_raw_http(addr, "GET /../../Cargo.toml HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert_eq!(trav_status, 403);

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dbs.dir);
}

#[test]
fn embedded_web_server_controller_starts_serves_stops_and_releases_port() {
    use universal_compliance_shell_lib::domain::web_server::{WebServerController, WebServerPaths};

    let dbs = TempSeedDbs::create("web_ctrl");
    let web_dir = dbs.dir.join("web");
    std::fs::create_dir_all(&web_dir).expect("create web dir");
    std::fs::write(web_dir.join("index.html"), "<html><body>Embedded Web</body></html>")
        .expect("write index.html");

    let mut ctrl = WebServerController::default();

    // Reject privileged port
    assert!(ctrl
        .start(
            80,
            false,
            WebServerPaths {
                db_path: dbs.db_path.clone(),
                catalog_db_path: Some(dbs.catalog_db_path.clone()),
                web_dir: Some(web_dir.clone()),
            },
            &dbs.dir,
        )
        .is_err());

    let started = ctrl
        .start(
            0,
            false,
            WebServerPaths {
                db_path: dbs.db_path.clone(),
                catalog_db_path: Some(dbs.catalog_db_path.clone()),
                web_dir: Some(web_dir.clone()),
            },
            &dbs.dir,
        )
        .expect("start embedded web server");
    assert!(started.running);
    let url = started.local_url.expect("local_url present");
    let addr = url.strip_prefix("http://").expect("http prefix");

    let (health_status, health_body) =
        send_raw_http(addr, "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert_eq!(health_status, 200);
    assert!(health_body.contains("\"ok\":true"));

    let (html_status, html_body) = send_raw_http(addr, "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert_eq!(html_status, 200);
    assert!(html_body.contains("Embedded Web"));

    let stopped = ctrl.stop(Some(&web_dir), &dbs.dir);
    assert!(!stopped.running);

    // Port must be cleanly released immediately after stop
    let rebound = std::net::TcpListener::bind(("127.0.0.1", started.port));
    assert!(rebound.is_ok(), "port {} should be released after stop", started.port);
    drop(rebound);

    let _ = std::fs::remove_dir_all(&dbs.dir);
}
