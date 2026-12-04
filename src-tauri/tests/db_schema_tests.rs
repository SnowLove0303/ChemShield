use universal_compliance_shell_lib::infra::db::{
    init_schema, open_in_memory,
    repo::{
        insert_evaluation_result, list_evaluation_results, list_projects,
        list_rules_by_regulation, list_substance_groups, query_regulations, rename_project,
        upsert_project, upsert_regulation, upsert_regulation_rule, upsert_substance_group,
        EvaluationResultRecord, ProjectRecord, RegulationRecord, RegulationRuleRecord,
        SubstanceGroupRecord,
    },
};

#[test]
fn schema_init_is_idempotent_and_contains_exact_five_tables() {
    let conn = open_in_memory().expect("open in-memory sqlite");
    init_schema(&conn).expect("first init");
    init_schema(&conn).expect("second idempotent init");

    let mut stmt = conn
        .prepare(
            "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
        )
        .expect("prepare table list");
    let tables: Vec<String> = stmt
        .query_map([], |row| row.get(0))
        .expect("query tables")
        .map(|r| r.expect("table name"))
        .collect();

    assert_eq!(
        tables,
        vec![
            "evaluation_results",
            "projects",
            "regulation_rules",
            "regulations",
            "substance_groups",
        ]
    );
}

#[test]
fn project_folder_and_evaluation_results_enforce_fk_and_support_lookup() {
    let conn = open_in_memory().expect("open in-memory sqlite");
    init_schema(&conn).expect("init schema");

    // Boundary check: inserting result for non-existent project folder must fail.
    let orphan = EvaluationResultRecord {
        id: "res-orphan".into(),
        project_id: "missing-project".into(),
        model_code: "M-001".into(),
        country_region: Some("COUNTRY_A".into()),
        industry: Some("INDUSTRY_X".into()),
        result_json: r#"{"status":"COMPLIANT"}"#.into(),
        evaluated_at: "2026-12-04T11:00:00+08:00".into(),
    };
    assert!(
        insert_evaluation_result(&conn, &orphan).is_err(),
        "foreign key must reject missing project_id"
    );

    let project = ProjectRecord {
        id: "proj-1".into(),
        name: "Sample Folder A".into(),
        customer_name: Some("Customer X".into()),
    };
    upsert_project(&conn, &project).expect("insert project");
    let updated = rename_project(&conn, "proj-1", "Sample Folder A-Renamed").expect("rename");
    assert_eq!(updated, 1);

    let projects = list_projects(&conn).expect("list projects");
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].name, "Sample Folder A-Renamed");

    let valid = EvaluationResultRecord {
        id: "res-1".into(),
        project_id: "proj-1".into(),
        model_code: "MODEL-101".into(),
        country_region: Some("COUNTRY_A".into()),
        industry: Some("INDUSTRY_X".into()),
        result_json: r#"{"compliant":["REG_1"],"absent_groups":["GRP_1"]}"#.into(),
        evaluated_at: "2026-12-04T11:05:00+08:00".into(),
    };
    insert_evaluation_result(&conn, &valid).expect("insert valid result");

    let by_both =
        list_evaluation_results(&conn, Some("proj-1"), Some("MODEL-101")).expect("query results");
    assert_eq!(by_both.len(), 1);
    assert_eq!(by_both[0].id, "res-1");
}

#[test]
fn regulations_filter_orthogonally_by_country_and_industry_and_validate_checks() {
    let conn = open_in_memory().expect("open in-memory sqlite");
    init_schema(&conn).expect("init schema");

    let reg_a = RegulationRecord {
        id: "reg-a".into(),
        code: "STD_A_1".into(),
        name_zh: "示例标准A".into(),
        name_en: Some("Sample Std A".into()),
        country_region: "REGION_1".into(),
        industry: "SECTOR_COATING".into(),
        version: "2026.1".into(),
    };
    let reg_b = RegulationRecord {
        id: "reg-b".into(),
        code: "STD_B_1".into(),
        name_zh: "示例标准B".into(),
        name_en: None,
        country_region: "REGION_2".into(),
        industry: "SECTOR_TEXTILE".into(),
        version: "2026.2".into(),
    };
    upsert_regulation(&conn, &reg_a).expect("upsert reg_a");
    upsert_regulation(&conn, &reg_b).expect("upsert reg_b");

    let filtered = query_regulations(&conn, &["REGION_1"], &["SECTOR_COATING"]).expect("query");
    assert_eq!(filtered, vec![reg_a.clone()]);

    let grp = SubstanceGroupRecord {
        id: "grp-1".into(),
        code: "GRP_TEST".into(),
        name_zh: "测试组别".into(),
        name_en: Some("Test Group".into()),
        kind: "GROUP".into(),
    };
    upsert_substance_group(&conn, &grp).expect("upsert group");
    assert_eq!(list_substance_groups(&conn).expect("list groups").len(), 1);

    let bad_grp = SubstanceGroupRecord {
        id: "grp-bad".into(),
        code: "GRP_BAD".into(),
        name_zh: "非法类型".into(),
        name_en: None,
        kind: "UNKNOWN_KIND".into(),
    };
    assert!(
        upsert_substance_group(&conn, &bad_grp).is_err(),
        "CHECK constraint must reject invalid kind"
    );

    let rule_1 = RegulationRuleRecord {
        id: "rule-1".into(),
        regulation_id: "reg-a".into(),
        group_id: Some("grp-1".into()),
        cas_no: "0000-00-0".into(),
        rule_mode: "GROUP_SUM".into(),
        limit_ppm: Some(1000.0),
        scope: Some("SUB_SCOPE_1".into()),
    };
    let rule_2 = RegulationRuleRecord {
        id: "rule-2".into(),
        regulation_id: "reg-a".into(),
        group_id: None,
        cas_no: "0000-00-1".into(),
        rule_mode: "WHITELIST".into(),
        limit_ppm: None,
        scope: None,
    };
    upsert_regulation_rule(&conn, &rule_1).expect("upsert rule_1");
    upsert_regulation_rule(&conn, &rule_2).expect("upsert rule_2");

    let bad_rule = RegulationRuleRecord {
        id: "rule-bad".into(),
        regulation_id: "reg-a".into(),
        group_id: None,
        cas_no: "0000-00-2".into(),
        rule_mode: "INVALID_MODE".into(),
        limit_ppm: None,
        scope: None,
    };
    assert!(
        upsert_regulation_rule(&conn, &bad_rule).is_err(),
        "CHECK constraint must reject invalid rule_mode"
    );

    let rules = list_rules_by_regulation(&conn, "reg-a").expect("list rules");
    assert_eq!(rules.len(), 2);
}
