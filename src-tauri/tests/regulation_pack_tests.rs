use universal_compliance_shell_lib::core::cas::CasInputRow;
use universal_compliance_shell_lib::core::report::{
    evaluate_compliance_report, CheckOutcome, ReportRegulationSpec, ReportRuleSpec,
};
use universal_compliance_shell_lib::domain::regulation_pack::import_regulation_pack_str;
use universal_compliance_shell_lib::infra::db::{
    init_schema, open_in_memory,
    repo::{
        list_rules_by_regulation, list_substance_groups, query_regulation_detail,
        query_regulations,
    },
};

const EU_ROHS_JSON: &str = include_str!("../../schemas/regulations/eu_rohs.json");
const CN_ROHS_JSON: &str = include_str!("../../schemas/regulations/cn_rohs.json");
const EU_REACH_SVHC_JSON: &str = include_str!("../../schemas/regulations/eu_reach_svhc.json");
const BSBL_JSON: &str = include_str!("../../schemas/regulations/bsbl.json");

#[test]
fn imports_eu_and_cn_rohs_benchmark_packs_idempotently() {
    let mut conn = open_in_memory().expect("open sqlite");
    init_schema(&conn).expect("init schema");

    let eu_summary = import_regulation_pack_str(&mut conn, EU_ROHS_JSON).expect("import EU RoHS");
    assert_eq!(eu_summary.regulation_code, "EU_ROHS");
    assert_eq!(eu_summary.groups_upserted, 10);
    assert_eq!(eu_summary.rules_written, 111);

    let cn_summary = import_regulation_pack_str(&mut conn, CN_ROHS_JSON).expect("import CN RoHS");
    assert_eq!(cn_summary.regulation_code, "CN_ROHS");
    assert_eq!(cn_summary.groups_upserted, 10);
    assert_eq!(cn_summary.rules_written, 111);

    // Re-importing EU RoHS must remain idempotent and keep shared 10 groups.
    let eu_reimport =
        import_regulation_pack_str(&mut conn, EU_ROHS_JSON).expect("re-import EU RoHS");
    assert_eq!(eu_reimport.rules_written, 111);
    assert_eq!(list_substance_groups(&conn).expect("groups").len(), 10);

    let eu_regs = query_regulations(&conn, &["EU"], &["电子电器"]).expect("query EU electronics");
    assert_eq!(eu_regs.len(), 1);
    assert_eq!(eu_regs[0].code, "EU_ROHS");
    assert!(eu_regs[0]
        .profile
        .as_ref()
        .and_then(|p| p.applicable_scenarios.as_deref())
        .is_some());

    let cn_regs = query_regulations(&conn, &["CN"], &["电子电器"]).expect("query CN electronics");
    assert_eq!(cn_regs.len(), 1);
    assert_eq!(cn_regs[0].code, "CN_ROHS");
    assert!(cn_regs[0]
        .profile
        .as_ref()
        .and_then(|p| p.core_requirements.as_deref())
        .is_some());

    let eu_rules = list_rules_by_regulation(&conn, &eu_regs[0].id).expect("EU rules");
    assert_eq!(eu_rules.len(), 111);

    // Lead(II) chromate (7758-97-6) must exist twice: once for Pb and once for Cr(VI).
    let lead_chromate_rules: Vec<_> = eu_rules
        .iter()
        .filter(|r| r.cas_no == "7758-97-6")
        .collect();
    assert_eq!(lead_chromate_rules.len(), 2);

    // Cadmium rules must carry 100.0 ppm limit.
    let cd_metal = eu_rules
        .iter()
        .find(|r| r.cas_no == "7440-43-9")
        .expect("cadmium rule");
    assert_eq!(cd_metal.limit_value, Some(100.0));
    assert_eq!(cd_metal.limit_unit, "ppm");
}

#[test]
fn imports_orthogonal_non_rohs_pack_without_code_changes() {
    let mut conn = open_in_memory().expect("open sqlite");
    init_schema(&conn).expect("init schema");

    let sample_pack = r#"{
      "schema_version": "1.0",
      "regulation": {
        "code": "ORTHO_TEST_REG",
        "name_zh": "异构测试白名单法规",
        "name_en": null,
        "country_region": "TEST_COUNTRY",
        "industry": "食品接触,涂料",
        "version": "2026.0"
      },
      "groups": [
        { "code": "GRP_ALLOWED", "name_zh": "允许助剂", "name_en": null, "kind": "GROUP" }
      ],
      "rules": [
        {
          "group_code": "GRP_ALLOWED",
          "cas_no": "7732-18-5",
          "substance_name": "水",
          "rule_mode": "WHITELIST",
          "limit_value": null,
          "limit_unit": "pct",
          "scope": "溶剂基质"
        },
        {
          "group_code": null,
          "cas_no": "METRIC:VOC",
          "substance_name": "挥发性有机物",
          "rule_mode": "BLACKLIST",
          "limit_value": 50.0,
          "limit_unit": "g/L",
          "scope": "水基型"
        }
      ]
    }"#;

    let summary = import_regulation_pack_str(&mut conn, sample_pack).expect("import orthogonal");
    assert_eq!(summary.rules_written, 2);

    let queried = query_regulations(&conn, &["TEST_COUNTRY"], &["食品接触"]).expect("query");
    assert_eq!(queried.len(), 1);
    let rules = list_rules_by_regulation(&conn, &queried[0].id).expect("rules");
    assert_eq!(rules.len(), 2);
    let voc_rule = rules
        .iter()
        .find(|r| r.cas_no == "METRIC:VOC")
        .expect("voc metric rule");
    assert_eq!(voc_rule.limit_unit, "g/L");
    let water_rule = rules
        .iter()
        .find(|r| r.cas_no == "7732-18-5")
        .expect("whitelist rule");
    assert_eq!(water_rule.rule_mode, "WHITELIST");
}

#[test]
fn rejects_invalid_cas_and_unknown_group_atomically() {
    let mut conn = open_in_memory().expect("open sqlite");
    init_schema(&conn).expect("init schema");

    let bad_cas_pack = r#"{
      "schema_version": "1.0",
      "regulation": {
        "code": "BAD_CAS_REG",
        "name_zh": "非法CAS测试",
        "country_region": "XX",
        "industry": "通用",
        "version": "1.0"
      },
      "groups": [],
      "rules": [
        { "cas_no": "7439-92-2", "rule_mode": "BLACKLIST", "limit_value": 1000.0 }
      ]
    }"#;
    assert!(import_regulation_pack_str(&mut conn, bad_cas_pack).is_err());
    assert!(query_regulations(&conn, &[], &[]).expect("query").is_empty());

    let bad_group_pack = r#"{
      "schema_version": "1.0",
      "regulation": {
        "code": "BAD_GROUP_REG",
        "name_zh": "缺失组别测试",
        "country_region": "XX",
        "industry": "通用",
        "version": "1.0"
      },
      "groups": [],
      "rules": [
        { "group_code": "MISSING_GRP", "cas_no": "7439-92-1", "rule_mode": "BLACKLIST", "limit_value": 1000.0 }
      ]
    }"#;
    assert!(import_regulation_pack_str(&mut conn, bad_group_pack).is_err());
    assert!(
        query_regulations(&conn, &[], &[]).expect("query").is_empty(),
        "transaction rollback must leave zero partial regulation rows"
    );
}

#[test]
fn imports_eu_reach_svhc_pack_idempotently_with_rohs_and_evaluates_batch36() {
    let mut conn = open_in_memory().expect("open sqlite");
    init_schema(&conn).expect("init schema");

    let rohs_summary = import_regulation_pack_str(&mut conn, EU_ROHS_JSON).expect("import EU RoHS");
    assert_eq!(rohs_summary.groups_upserted, 10);
    assert_eq!(rohs_summary.rules_written, 111);

    let svhc_summary =
        import_regulation_pack_str(&mut conn, EU_REACH_SVHC_JSON).expect("import EU REACH SVHC");
    assert_eq!(svhc_summary.regulation_code, "EU_REACH_SVHC");
    assert_eq!(svhc_summary.groups_upserted, 4);
    assert_eq!(svhc_summary.rules_written, 344);

    // Re-importing EU REACH SVHC must be idempotent and coexist with EU RoHS.
    let svhc_reimport =
        import_regulation_pack_str(&mut conn, EU_REACH_SVHC_JSON).expect("re-import SVHC");
    assert_eq!(svhc_reimport.rules_written, 344);
    assert_eq!(list_substance_groups(&conn).expect("groups").len(), 14);

    let eu_general = query_regulations(&conn, &["EU"], &["通用"]).expect("query EU general");
    assert_eq!(eu_general.len(), 1);
    assert_eq!(eu_general[0].code, "EU_REACH_SVHC");

    let eu_rohs_only =
        query_regulations(&conn, &["EU"], &["电子电器"]).expect("query EU electronics");
    assert_eq!(eu_rohs_only.len(), 1);
    assert_eq!(eu_rohs_only[0].code, "EU_ROHS");

    let detail = query_regulation_detail(&conn, &eu_general[0].id, None, None, None)
        .expect("query svhc detail")
        .expect("svhc detail present");
    assert_eq!(detail.groups.len(), 4);
    assert_eq!(detail.rules.len(), 344);
    assert!(detail
        .rules
        .iter()
        .all(|r| !r.cas_no.starts_with("METRIC:") && r.rule_mode == "BLACKLIST"));
    assert!(detail
        .rules
        .iter()
        .all(|r| r.limit_value == Some(1000.0) && r.limit_unit == "ppm"));

    let profile = detail
        .regulation
        .profile
        .as_ref()
        .expect("svhc profile present");
    assert!(profile
        .core_requirements
        .as_deref()
        .is_some_and(|s| s.contains("第 33") && s.contains("SCIP")));
    assert!(profile
        .controlled_objects
        .as_deref()
        .is_some_and(|s| s.contains("18 项")));

    let hexane = detail
        .rules
        .iter()
        .find(|r| r.cas_no == "110-54-3")
        .expect("n-hexane rule");
    assert!(hexane
        .substance_name
        .as_deref()
        .is_some_and(|s| s.contains("正己烷")));

    let bpaf = detail
        .rules
        .iter()
        .find(|r| r.cas_no == "1478-61-1")
        .expect("bpaf representative rule");
    assert!(bpaf
        .substance_name
        .as_deref()
        .is_some_and(|s| s.contains("双酚 AF")));

    // Verify L2 evaluation behavior on batch 36 substances (0.05% warn vs 0.2% fail).
    let spec = ReportRegulationSpec {
        id: detail.regulation.id,
        code: detail.regulation.code,
        name_zh: detail.regulation.name_zh,
        name_en: detail.regulation.name_en,
        country_region: detail.regulation.country_region,
        industry: detail.regulation.industry,
        version: detail.regulation.version,
        rules: detail
            .rules
            .into_iter()
            .map(|r| ReportRuleSpec {
                rule_id: r.id,
                group_code: r.group_code,
                group_name_zh: r.group_name_zh,
                cas_no: r.cas_no,
                substance_name: r.substance_name,
                rule_mode: r.rule_mode,
                limit_value: r.limit_value,
                limit_unit: r.limit_unit,
                scope: r.scope,
            })
            .collect(),
    };

    let warn_report = evaluate_compliance_report(
        &[
            CasInputRow {
                row_id: "r1".into(),
                cas_no: "110-54-3".into(),
                content_raw: Some("0.05".into()),
                unit: "%".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "r2".into(),
                cas_no: "1478-61-1".into(),
                content_raw: Some("0.05".into()),
                unit: "%".into(),
                material_note: None,
            },
        ],
        std::slice::from_ref(&spec),
    )
    .expect("evaluate warn report");
    assert_eq!(warn_report.sections[0].summary.warn_count, 2);
    assert!(warn_report.sections[0]
        .items
        .iter()
        .all(|item| item.outcome == CheckOutcome::RestrictedWarn));

    let fail_report = evaluate_compliance_report(
        &[
            CasInputRow {
                row_id: "r1".into(),
                cas_no: "110-54-3".into(),
                content_raw: Some("0.2".into()),
                unit: "%".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "r2".into(),
                cas_no: "1478-61-1".into(),
                content_raw: Some("0.2".into()),
                unit: "%".into(),
                material_note: None,
            },
        ],
        &[spec],
    )
    .expect("evaluate fail report");
    assert_eq!(fail_report.sections[0].summary.fail_count, 2);
    assert!(fail_report.sections[0]
        .items
        .iter()
        .all(|item| item.outcome == CheckOutcome::Fail));
}

#[test]
fn imports_bsbl_pack_idempotently_with_all_regulations_and_evaluates_scenarios() {
    let mut conn = open_in_memory().expect("open sqlite");
    init_schema(&conn).expect("init schema");

    import_regulation_pack_str(&mut conn, EU_ROHS_JSON).expect("import EU RoHS");
    import_regulation_pack_str(&mut conn, CN_ROHS_JSON).expect("import CN RoHS");
    import_regulation_pack_str(&mut conn, EU_REACH_SVHC_JSON).expect("import EU REACH SVHC");

    let bsbl_summary = import_regulation_pack_str(&mut conn, BSBL_JSON).expect("import BSBL");
    assert_eq!(bsbl_summary.regulation_code, "BSBL");
    assert_eq!(bsbl_summary.groups_upserted, 35);
    assert_eq!(bsbl_summary.rules_written, 1403);

    // Re-importing BSBL must remain idempotent and keep all 49 shared groups across 4 regulations.
    let bsbl_reimport = import_regulation_pack_str(&mut conn, BSBL_JSON).expect("re-import BSBL");
    assert_eq!(bsbl_reimport.rules_written, 1403);
    assert_eq!(list_substance_groups(&conn).expect("groups").len(), 49);

    let bsbl_regs = query_regulations(&conn, &["GLOBAL"], &["纺织皮革"]).expect("query BSBL");
    assert_eq!(bsbl_regs.len(), 1);
    assert_eq!(bsbl_regs[0].code, "BSBL");

    let detail = query_regulation_detail(&conn, &bsbl_regs[0].id, None, None, None)
        .expect("query bsbl detail")
        .expect("bsbl detail present");
    assert_eq!(detail.groups.len(), 35);
    assert_eq!(detail.rules.len(), 1403);
    assert!(detail
        .groups
        .iter()
        .all(|g| !g.name_zh.contains("(续)") && !g.name_zh.contains("（续）") && !g.name_zh.contains("开始")));
    assert!(detail
        .rules
        .iter()
        .all(|r| !r.cas_no.starts_with("METRIC:") && r.limit_unit == "ppm"));

    let profile = detail
        .regulation
        .profile
        .as_ref()
        .expect("bsbl profile present");
    assert!(profile
        .controlled_objects
        .as_deref()
        .is_some_and(|s| s.contains("466-490-7")));

    // Multi-scenario preservation: AEEA (111-41-1) has both 10 ppm monomer and 100 ppm condensation rules.
    let aeea_limits: Vec<f64> = detail
        .rules
        .iter()
        .filter(|r| r.cas_no == "111-41-1")
        .filter_map(|r| r.limit_value)
        .collect();
    assert_eq!(aeea_limits.len(), 2);
    assert!(aeea_limits.contains(&10.0));
    assert!(aeea_limits.contains(&100.0));

    // Excel date-corrupted CAS repairs, recovered group member CAS, & EC exclusion check.
    assert!(detail.rules.iter().any(|r| r.cas_no == "60-11-7"));
    assert!(detail.rules.iter().any(|r| r.cas_no == "75-12-7"));
    assert!(detail.rules.iter().any(|r| r.cas_no == "68-12-2"));
    assert!(detail.rules.iter().any(|r| r.cas_no == "95-54-5"));
    assert!(!detail.rules.iter().any(|r| r.cas_no == "466-490-7"));

    // ug/kg -> ppm conversion check (250 ug/kg -> 0.25 ppm, 1.0 ug/kg -> 0.001 ppm).
    let tcdd = detail
        .rules
        .iter()
        .filter(|r| r.cas_no == "1746-01-6")
        .filter_map(|r| r.limit_value)
        .collect::<Vec<_>>();
    assert!(tcdd.contains(&0.001));
    assert!(tcdd.contains(&0.005));

    let pfba = detail
        .rules
        .iter()
        .find(|r| r.cas_no == "375-22-4")
        .expect("PFBA rule");
    assert_eq!(pfba.limit_value, Some(0.25));

    // Monitoring rule (EDTA 60-00-4) mapped to CONDITIONAL with 1000.0 ppm.
    let edta = detail
        .rules
        .iter()
        .find(|r| r.cas_no == "60-00-4")
        .expect("EDTA rule");
    assert_eq!(edta.rule_mode, "CONDITIONAL");
    assert_eq!(edta.limit_value, Some(1000.0));

    let spec = ReportRegulationSpec {
        id: detail.regulation.id,
        code: detail.regulation.code,
        name_zh: detail.regulation.name_zh,
        name_en: detail.regulation.name_en,
        country_region: detail.regulation.country_region,
        industry: detail.regulation.industry,
        version: detail.regulation.version,
        rules: detail
            .rules
            .into_iter()
            .map(|r| ReportRuleSpec {
                rule_id: r.id,
                group_code: r.group_code,
                group_name_zh: r.group_name_zh,
                cas_no: r.cas_no,
                substance_name: r.substance_name,
                rule_mode: r.rule_mode,
                limit_value: r.limit_value,
                limit_unit: r.limit_unit,
                scope: r.scope,
            })
            .collect(),
    };

    let low_report = evaluate_compliance_report(
        &[
            CasInputRow {
                row_id: "r1".into(),
                cas_no: "60-00-4".into(),
                content_raw: Some("500".into()),
                unit: "ppm".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "r2".into(),
                cas_no: "375-22-4".into(),
                content_raw: Some("0.1".into()),
                unit: "ppm".into(),
                material_note: None,
            },
        ],
        std::slice::from_ref(&spec),
    )
    .expect("evaluate low report");
    assert_eq!(low_report.sections[0].items[0].outcome, CheckOutcome::ReviewRequired);
    assert_eq!(low_report.sections[0].items[1].outcome, CheckOutcome::RestrictedWarn);

    let high_report = evaluate_compliance_report(
        &[
            CasInputRow {
                row_id: "r1".into(),
                cas_no: "60-00-4".into(),
                content_raw: Some("0.2".into()),
                unit: "%".into(),
                material_note: None,
            },
            CasInputRow {
                row_id: "r2".into(),
                cas_no: "375-22-4".into(),
                content_raw: Some("0.5".into()),
                unit: "ppm".into(),
                material_note: None,
            },
        ],
        &[spec],
    )
    .expect("evaluate high report");
    assert_eq!(high_report.sections[0].summary.fail_count, 2);
}
