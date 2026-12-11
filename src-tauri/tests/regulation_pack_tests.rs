use universal_compliance_shell_lib::core::cas::CasInputRow;
use universal_compliance_shell_lib::core::report::{
    evaluate_compliance_report, CheckOutcome, ReportRegulationSpec, ReportRuleSpec,
};
use universal_compliance_shell_lib::domain::regulation_pack::import_regulation_pack_str;
use universal_compliance_shell_lib::infra::db::{
    catalog::{init_catalog_schema, lookup_catalog_batch, sync_catalog_from_tsv_str},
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
const EU_REACH_ANNEX_XVII_JSON: &str = include_str!("../../schemas/regulations/eu_reach_annex_xvii.json");
const AFPS_GS_PAK_JSON: &str = include_str!("../../schemas/regulations/afps_gs_pak.json");
const EU_POPS_JSON: &str = include_str!("../../schemas/regulations/eu_pops.json");
const US_TSCA_PBT_JSON: &str = include_str!("../../schemas/regulations/us_tsca_pbt.json");
const US_CA_PROP65_JSON: &str = include_str!("../../schemas/regulations/us_ca_prop65.json");
const CN_VOC_STANDARDS_JSON: &str = include_str!("../../schemas/regulations/cn_voc_standards.json");
const ZDHC_MRSL_JSON: &str = include_str!("../../schemas/regulations/zdhc_mrsl.json");
const HSF_001_JSON: &str = include_str!("../../schemas/regulations/hsf_001.json");
const CAS_CATALOG_TSV: &str = include_str!("../../schemas/catalogs/iecsc_cas_catalog.tsv");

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

    let eu_regs = query_regulations(&conn, &["欧盟/欧洲"], &["电子电器"]).expect("query EU electronics");
    assert_eq!(eu_regs.len(), 1);
    assert_eq!(eu_regs[0].code, "EU_ROHS");
    assert!(eu_regs[0]
        .profile
        .as_ref()
        .and_then(|p| p.applicable_scenarios.as_deref())
        .is_some());

    let cn_regs = query_regulations(&conn, &["中国"], &["电子电器"]).expect("query CN electronics");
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
    assert_eq!(svhc_summary.groups_upserted, 5);
    assert_eq!(svhc_summary.rules_written, 345);

    // Re-importing EU REACH SVHC must be idempotent and coexist with EU RoHS.
    let svhc_reimport =
        import_regulation_pack_str(&mut conn, EU_REACH_SVHC_JSON).expect("re-import SVHC");
    assert_eq!(svhc_reimport.rules_written, 345);
    assert_eq!(list_substance_groups(&conn).expect("groups").len(), 15);

    let eu_general = query_regulations(&conn, &["欧盟/欧洲"], &["全行业通用"]).expect("query EU general");
    assert_eq!(eu_general.len(), 1);
    assert_eq!(eu_general[0].code, "EU_REACH_SVHC");

    let eu_rohs_only =
        query_regulations(&conn, &["欧盟/欧洲"], &["电子电器"]).expect("query EU electronics");
    assert_eq!(eu_rohs_only.len(), 1);
    assert_eq!(eu_rohs_only[0].code, "EU_ROHS");

    let detail = query_regulation_detail(&conn, &eu_general[0].id, None, None, None)
        .expect("query svhc detail")
        .expect("svhc detail present");
    assert_eq!(detail.groups.len(), 5);
    assert_eq!(detail.rules.len(), 345);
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
                group_kind: None,
                cas_no: r.cas_no,
                substance_name: r.substance_name,
                rule_mode: r.rule_mode,
                limit_value: r.limit_value,
                limit_unit: r.limit_unit,
                limit_text: r.limit_text,
                scope: r.scope,
                control_type: r.control_type,
                applicable_tags: r.applicable_tags,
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
    assert_eq!(list_substance_groups(&conn).expect("groups").len(), 50);

    let bsbl_regs = query_regulations(&conn, &["全球/企业标准"], &["纺织与皮革"]).expect("query BSBL");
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
                group_kind: None,
                cas_no: r.cas_no,
                substance_name: r.substance_name,
                rule_mode: r.rule_mode,
                limit_value: r.limit_value,
                limit_unit: r.limit_unit,
                limit_text: r.limit_text,
                scope: r.scope,
                control_type: r.control_type,
                applicable_tags: r.applicable_tags,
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

#[test]
fn imports_eu_reach_annex_xvii_pack_and_evaluates_waterborne_and_conditional_scenarios() {
    use std::collections::{BTreeSet, HashMap};

    let mut conn = open_in_memory().expect("open sqlite");
    init_schema(&conn).expect("init schema");

    // Import all 5 active L1 packs together to prove coexistence without group/key collisions.
    for pack in [EU_ROHS_JSON, CN_ROHS_JSON, EU_REACH_SVHC_JSON, BSBL_JSON] {
        import_regulation_pack_str(&mut conn, pack).expect("import baseline packs");
    }

    let summary =
        import_regulation_pack_str(&mut conn, EU_REACH_ANNEX_XVII_JSON).expect("import Annex XVII");
    assert_eq!(summary.regulation_code, "EU_REACH_ANNEX_XVII");
    assert_eq!(summary.groups_upserted, 32);
    assert_eq!(summary.rules_written, 3755);

    // Re-importing must stay idempotent.
    let reimport = import_regulation_pack_str(&mut conn, EU_REACH_ANNEX_XVII_JSON)
        .expect("re-import Annex XVII");
    assert_eq!(reimport.rules_written, 3755);

    let regs = query_regulations(&conn, &["欧盟/欧洲"], &["涂料与水性材料"]).expect("query EU coatings");
    assert_eq!(regs.len(), 1);
    assert_eq!(regs[0].code, "EU_REACH_ANNEX_XVII");
    assert!(regs[0]
        .profile
        .as_ref()
        .and_then(|p| p.source_ref.as_deref())
        .is_some_and(|s| s.contains("2026/2593")));

    let detail = query_regulation_detail(&conn, &regs[0].id, None, None, None)
        .expect("query detail")
        .expect("detail exists");
    assert_eq!(detail.groups.len(), 32);
    assert_eq!(detail.rules.len(), 3755);

    let unique_cas: Vec<String> = detail
        .rules
        .iter()
        .map(|r| r.cas_no.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    assert_eq!(unique_cas.len(), 2892);

    // Verify all 2,892 unique CAS numbers resolve non-empty Chinese names in the offline catalog.
    let mut cat_conn = open_in_memory().expect("open catalog");
    init_catalog_schema(&cat_conn).expect("init catalog schema");
    sync_catalog_from_tsv_str(&mut cat_conn, CAS_CATALOG_TSV).expect("sync catalog");
    let resolved = lookup_catalog_batch(&cat_conn, &unique_cas).expect("lookup batch");
    assert_eq!(resolved.len(), 2892);
    assert!(resolved
        .values()
        .all(|meta| meta.name_zh.as_deref().is_some_and(|s| !s.trim().is_empty())));

    let group_kinds: HashMap<String, String> = detail
        .groups
        .iter()
        .map(|g| (g.code.clone(), g.kind.clone()))
        .collect();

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
            .map(|r| {
                let group_kind = r
                    .group_code
                    .as_deref()
                    .and_then(|c| group_kinds.get(c))
                    .cloned();
                ReportRuleSpec {
                    rule_id: r.id,
                    group_code: r.group_code,
                    group_name_zh: r.group_name_zh,
                    group_kind,
                    cas_no: r.cas_no,
                    substance_name: r.substance_name,
                    rule_mode: r.rule_mode,
                    limit_value: r.limit_value,
                    limit_unit: r.limit_unit,
                limit_text: r.limit_text,
                    scope: r.scope,
                    control_type: r.control_type,
                    applicable_tags: r.applicable_tags,
                }
            })
            .collect(),
    };

    // Scenario A: Waterborne formulation checks (CONDITIONAL without bulk limit, training/DNEL conditionals,
    // and multi-substance category GROUP non-aggregation).
    let low_rows = vec![
        // Ammonium nitrate (Entry 58 CONDITIONAL, limit_value=None): must yield ReviewRequired, never Fail.
        CasInputRow {
            row_id: "an".into(),
            cas_no: "6484-52-2".into(),
            content_raw: Some("500".into()),
            unit: "ppm".into(),
            material_note: Some("防闪锈助剂".into()),
        },
        // HDI monomer (Entry 74 CONDITIONAL 1000 ppm): below 1000 ppm -> ReviewRequired.
        CasInputRow {
            row_id: "hdi".into(),
            cas_no: "822-06-0".into(),
            content_raw: Some("0.05".into()),
            unit: "%".into(),
            material_note: Some("水性聚氨酯固化剂单体".into()),
        },
        // NEP cosolvent (Entry 81 CONDITIONAL 3000 ppm): below 3000 ppm -> ReviewRequired.
        CasInputRow {
            row_id: "nep".into(),
            cas_no: "2687-91-4".into(),
            content_raw: Some("2000".into()),
            unit: "ppm".into(),
            material_note: Some("助溶剂".into()),
        },
        // Formaldehyde (Entry 28/72 75ppm/77 None): 50 ppm must not fail Entry 77 or cross-sum with DMAC.
        CasInputRow {
            row_id: "ch2o".into(),
            cas_no: "50-00-0".into(),
            content_raw: Some("50".into()),
            unit: "ppm".into(),
            material_note: None,
        },
        // DMAC (Entry 30/72/80 3000 ppm): shares Entry 72 GRP_AXVII_TEXTILE_CMR with Formaldehyde & 1 ppm Cd.
        CasInputRow {
            row_id: "dmac".into(),
            cas_no: "127-19-5".into(),
            content_raw: Some("50".into()),
            unit: "ppm".into(),
            material_note: None,
        },
    ];
    let low_report = evaluate_compliance_report(&low_rows, std::slice::from_ref(&spec))
        .expect("evaluate waterborne low report");
    assert_eq!(low_report.sections[0].items[0].outcome, CheckOutcome::ReviewRequired);
    assert_eq!(low_report.sections[0].items[1].outcome, CheckOutcome::ReviewRequired);
    assert_eq!(low_report.sections[0].items[2].outcome, CheckOutcome::ReviewRequired);
    assert_eq!(low_report.sections[0].items[3].outcome, CheckOutcome::ReviewRequired);
    assert!(low_report.sections[0].items[3]
        .matched_rules
        .iter()
        .all(|r| r.outcome != CheckOutcome::Fail));
    assert_eq!(low_report.sections[0].items[4].outcome, CheckOutcome::ReviewRequired);
    assert!(low_report.group_warnings.is_empty());

    // Scenario B: Entry 51 phthalate GROUP_SUM (600 + 600 = 1200 > 1000 ppm) + 2024-2026 PFHxA & 2,4-DNT exceedances.
    let exceed_rows = vec![
        CasInputRow {
            row_id: "dehp".into(),
            cas_no: "117-81-7".into(),
            content_raw: Some("600".into()),
            unit: "ppm".into(),
            material_note: None,
        },
        CasInputRow {
            row_id: "dbp".into(),
            cas_no: "84-74-2".into(),
            content_raw: Some("600".into()),
            unit: "ppm".into(),
            material_note: None,
        },
        CasInputRow {
            row_id: "pfhxa".into(),
            cas_no: "307-24-4".into(),
            content_raw: Some("0.05".into()),
            unit: "ppm".into(),
            material_note: None,
        },
        CasInputRow {
            row_id: "dnt".into(),
            cas_no: "121-14-2".into(),
            content_raw: Some("1500".into()),
            unit: "ppm".into(),
            material_note: None,
        },
    ];
    let exceed_report =
        evaluate_compliance_report(&exceed_rows, &[spec]).expect("evaluate exceedances");
    assert_eq!(exceed_report.sections[0].items[0].outcome, CheckOutcome::ReviewRequired);
    assert_eq!(exceed_report.sections[0].items[1].outcome, CheckOutcome::ReviewRequired);
    assert_eq!(exceed_report.sections[0].items[2].outcome, CheckOutcome::Fail);
    assert_eq!(exceed_report.sections[0].items[3].outcome, CheckOutcome::Fail);
    assert_eq!(exceed_report.group_warnings.len(), 1);
    assert_eq!(
        exceed_report.group_warnings[0].aggregation_key,
        "GRP_AXVII_E51_PHTHALATES"
    );
    assert_eq!(exceed_report.group_warnings[0].outcome, CheckOutcome::Fail);
    assert_eq!(exceed_report.group_warnings[0].combined_ppm_display, "1200 ppm");
}

#[test]
fn imports_all_seven_expanded_packs_and_evaluates_cross_industry_scenarios() {
    let mut conn = open_in_memory().expect("open sqlite");
    init_schema(&conn).expect("init schema");

    let all_packs = [
        ("BSBL", BSBL_JSON),
        ("CN_ROHS", CN_ROHS_JSON),
        ("EU_REACH_ANNEX_XVII", EU_REACH_ANNEX_XVII_JSON),
        ("EU_REACH_SVHC", EU_REACH_SVHC_JSON),
        ("EU_ROHS", EU_ROHS_JSON),
        ("AFPS_GS_PAK", AFPS_GS_PAK_JSON),
        ("EU_POPS", EU_POPS_JSON),
        ("US_TSCA_PBT", US_TSCA_PBT_JSON),
        ("US_CA_PROP65", US_CA_PROP65_JSON),
        ("CN_VOC_STANDARDS", CN_VOC_STANDARDS_JSON),
        ("ZDHC_MRSL", ZDHC_MRSL_JSON),
        ("HSF_001", HSF_001_JSON),
    ];

    for (expected_code, json_str) in all_packs {
        let summary = import_regulation_pack_str(&mut conn, json_str)
            .unwrap_or_else(|e| panic!("failed importing {expected_code}: {e}"));
        assert_eq!(summary.regulation_code, expected_code);
        assert!(summary.rules_written > 0);
    }

    let mut cat_conn = open_in_memory().expect("open catalog");
    init_catalog_schema(&cat_conn).expect("init catalog schema");
    sync_catalog_from_tsv_str(&mut cat_conn, CAS_CATALOG_TSV).expect("sync catalog");
    let new_entry = lookup_catalog_batch(&cat_conn, &["541-42-4".into()]).expect("lookup new cas");
    assert!(
        new_entry.contains_key("541-42-4"),
        "expected backfilled CAS 541-42-4 in catalog"
    );

    let us_regs = query_regulations(&conn, &["北美洲"], &[]).expect("query US");
    assert_eq!(us_regs.len(), 2);

    let new_codes = [
        "AFPS_GS_PAK",
        "EU_POPS",
        "US_TSCA_PBT",
        "US_CA_PROP65",
        "CN_VOC_STANDARDS",
        "ZDHC_MRSL",
        "HSF_001",
    ];
    let mut specs = Vec::new();
    for code in new_codes {
        let detail = query_regulation_detail(&conn, code, None, None, None)
            .expect("query detail")
            .unwrap_or_else(|| panic!("missing {code}"));
        specs.push(ReportRegulationSpec {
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
                    group_kind: Some("GROUP".into()),
                    cas_no: r.cas_no,
                    substance_name: r.substance_name,
                    rule_mode: r.rule_mode,
                    limit_value: r.limit_value,
                    limit_unit: r.limit_unit,
                limit_text: r.limit_text,
                    scope: r.scope,
                    control_type: r.control_type,
                    applicable_tags: r.applicable_tags,
                })
                .collect(),
        });
    }

    let test_rows = vec![
        CasInputRow {
            row_id: "bap".into(),
            cas_no: "50-32-8".into(),
            content_raw: Some("1.5".into()),
            unit: "ppm".into(),
            material_note: Some("橡塑部件".into()),
        },
        CasInputRow {
            row_id: "pip".into(),
            cas_no: "68937-41-7".into(),
            content_raw: Some("1500".into()),
            unit: "ppm".into(),
            material_note: Some("磷酸酯阻燃剂".into()),
        },
        CasInputRow {
            row_id: "bz".into(),
            cas_no: "71-43-2".into(),
            content_raw: Some("1200".into()),
            unit: "ppm".into(),
            material_note: Some("溶剂残留".into()),
        },
    ];
    let report = evaluate_compliance_report(&test_rows, &specs).expect("evaluate 7 new packs");
    assert_eq!(report.sections.len(), 7);
    let sec_by_code: std::collections::HashMap<_, _> = report
        .sections
        .iter()
        .map(|s| (s.regulation_code.as_str(), s))
        .collect();
    assert_eq!(sec_by_code["AFPS_GS_PAK"].items[0].outcome, CheckOutcome::Fail);
    assert_eq!(sec_by_code["US_TSCA_PBT"].items[1].outcome, CheckOutcome::Fail);
    assert_eq!(sec_by_code["CN_VOC_STANDARDS"].items[2].outcome, CheckOutcome::Fail);
    assert_eq!(sec_by_code["US_CA_PROP65"].items[0].outcome, CheckOutcome::ReviewRequired);
}

#[test]
fn stores_and_searches_authoritative_source_docs_and_hsf001_is_decisive() {
    use universal_compliance_shell_lib::infra::db::repo::{
        get_regulation_source_docs_by_code, search_regulation_source_docs,
    };

    let mut conn = open_in_memory().expect("open sqlite");
    init_schema(&conn).expect("init schema");

    import_regulation_pack_str(&mut conn, EU_ROHS_JSON).expect("import EU_ROHS");
    import_regulation_pack_str(&mut conn, HSF_001_JSON).expect("import HSF_001");

    let rohs_docs = get_regulation_source_docs_by_code(&conn, "EU_ROHS").expect("fetch rohs docs");
    assert_eq!(rohs_docs.len(), 1);
    assert!(rohs_docs[0].content_markdown.contains("2011/65/EU"));

    let hits = search_regulation_source_docs(&conn, "6(c)", Some("EU_ROHS"), 5).expect("search docs");
    assert!(!hits.is_empty());
    assert_eq!(hits[0].regulation_code, "EU_ROHS");
    assert!(hits[0].excerpt.contains("铜合金"));

    let hsf_docs = get_regulation_source_docs_by_code(&conn, "HSF_001").expect("fetch hsf docs");
    assert_eq!(hsf_docs.len(), 1);
    assert!(hsf_docs[0].content_markdown.contains("IEC 61249-2-21"));

    // HSF_001 must no longer carry vague boilerplate and must decisively FAIL Cd=150ppm (>100ppm)
    let hsf_reg = query_regulations(&conn, &[], &[])
        .expect("query regs")
        .into_iter()
        .find(|r| r.code == "HSF_001")
        .expect("hsf reg");
    let detail = query_regulation_detail(&conn, &hsf_reg.id, None, None, None)
        .expect("detail")
        .expect("present");
    assert!(detail
        .rules
        .iter()
        .all(|r| !r.scope.as_deref().unwrap_or("").contains("原规范仅提供有害物质清单与分类")));

    let spec = ReportRegulationSpec {
        id: hsf_reg.id,
        code: hsf_reg.code,
        name_zh: hsf_reg.name_zh,
        name_en: hsf_reg.name_en,
        country_region: hsf_reg.country_region,
        industry: hsf_reg.industry,
        version: hsf_reg.version,
        rules: detail
            .rules
            .into_iter()
            .map(|r| ReportRuleSpec {
                rule_id: r.id,
                group_code: r.group_code,
                group_name_zh: r.group_name_zh,
                group_kind: Some("GROUP".into()),
                cas_no: r.cas_no,
                substance_name: r.substance_name,
                rule_mode: r.rule_mode,
                limit_value: r.limit_value,
                limit_unit: r.limit_unit,
                limit_text: r.limit_text,
                scope: r.scope,
                control_type: r.control_type,
                applicable_tags: r.applicable_tags,
            })
            .collect(),
    };
    let rows = vec![CasInputRow {
        row_id: "cd".into(),
        cas_no: "7440-43-9".into(),
        content_raw: Some("150".into()),
        unit: "ppm".into(),
        material_note: None,
    }];
    let rep = evaluate_compliance_report(&rows, &[spec]).expect("eval hsf_001");
    assert_eq!(rep.sections[0].items[0].outcome, CheckOutcome::Fail);
}

#[test]
fn imports_six_export_waterborne_packs_and_exposes_concrete_prop65_limits() {
    use universal_compliance_shell_lib::domain::report_service::load_report_regulation_spec;
    use universal_compliance_shell_lib::infra::db::repo::get_regulation_source_docs_by_code;

    const EU_BPR_JSON: &str = include_str!("../../schemas/regulations/eu_bpr_clp_biocides.json");
    const EU_VOC_JSON: &str = include_str!("../../schemas/regulations/eu_voc_2004_42.json");
    const US_VOC_JSON: &str = include_str!("../../schemas/regulations/us_voc_epa_scaqmd.json");
    const CA_CEPA_JSON: &str = include_str!("../../schemas/regulations/ca_cepa_prohibition.json");
    const ME_GCC_JSON: &str = include_str!("../../schemas/regulations/me_gcc_saso_chemicals.json");
    const AF_PAINT_JSON: &str = include_str!("../../schemas/regulations/af_paint_chemicals.json");

    let mut conn = open_in_memory().expect("open sqlite");
    init_schema(&conn).expect("init schema");

    for (code, raw) in [
        ("US_CA_PROP65", US_CA_PROP65_JSON),
        ("EU_BPR_CLP_BIOCIDES", EU_BPR_JSON),
        ("EU_VOC_2004_42", EU_VOC_JSON),
        ("US_VOC_EPA_SCAQMD", US_VOC_JSON),
        ("CA_CEPA_PROHIBITION", CA_CEPA_JSON),
        ("ME_GCC_SASO_CHEMICALS", ME_GCC_JSON),
        ("AF_PAINT_CHEMICALS", AF_PAINT_JSON),
    ] {
        let sum = import_regulation_pack_str(&mut conn, raw)
            .unwrap_or_else(|e| panic!("failed importing {code}: {e}"));
        assert_eq!(sum.regulation_code, code);
        let docs = get_regulation_source_docs_by_code(&conn, code).expect("docs");
        assert_eq!(docs.len(), 1, "missing authoritative source doc for {code}");
    }

    assert_eq!(query_regulations(&conn, &["中东"], &[]).expect("me").len(), 1);
    assert_eq!(query_regulations(&conn, &["非洲"], &[]).expect("af").len(), 1);

    let specs: Vec<_> = [
        "US_CA_PROP65",
        "EU_BPR_CLP_BIOCIDES",
        "ME_GCC_SASO_CHEMICALS",
        "AF_PAINT_CHEMICALS",
    ]
    .iter()
    .map(|code| load_report_regulation_spec(&conn, code).expect("load spec"))
    .collect();

    let rows = vec![
        CasInputRow {
            row_id: "dehp".into(),
            cas_no: "117-81-7".into(),
            content_raw: Some("600".into()),
            unit: "ppm".into(),
            material_note: Some("增塑剂".into()),
        },
        CasInputRow {
            row_id: "mit".into(),
            cas_no: "2682-20-4".into(),
            content_raw: Some("50".into()),
            unit: "ppm".into(),
            material_note: Some("水性罐内防腐剂".into()),
        },
        CasInputRow {
            row_id: "pb".into(),
            cas_no: "7439-92-1".into(),
            content_raw: Some("120".into()),
            unit: "ppm".into(),
            material_note: Some("颜料铅杂质".into()),
        },
    ];

    let rep = evaluate_compliance_report(&rows, &specs).expect("evaluate export packs");
    let by_code: std::collections::HashMap<_, _> = rep
        .sections
        .iter()
        .map(|s| (s.regulation_code.as_str(), s))
        .collect();

    // Prop 65 must expose concrete NSRL/MADL numbers directly in limit_display & explanation
    let dehp_prop65 = &by_code["US_CA_PROP65"].items[0];
    assert_eq!(dehp_prop65.outcome, CheckOutcome::ReviewRequired);
    assert!(dehp_prop65.matched_rules[0].limit_display.contains("NSRL 310 ug/day"));
    assert!(dehp_prop65.explanation.contains("NSRL 310 ug/day"));

    // MIT 50 ppm > 15 ppm fails EU BPR/CLP
    assert_eq!(by_code["EU_BPR_CLP_BIOCIDES"].items[1].outcome, CheckOutcome::Fail);

    // Pb 120 ppm > 90 ppm fails Middle East GCC/SASO & Africa paint bans
    assert_eq!(by_code["ME_GCC_SASO_CHEMICALS"].items[2].outcome, CheckOutcome::Fail);
    assert_eq!(by_code["AF_PAINT_CHEMICALS"].items[2].outcome, CheckOutcome::Fail);
}

#[test]
fn imports_five_p0_p1_packs_and_gb30981_2_2025_upgrade() {
    use universal_compliance_shell_lib::domain::report_service::load_report_regulation_spec;
    use universal_compliance_shell_lib::infra::db::repo::get_regulation_source_docs_by_code;

    let mut conn = open_in_memory().expect("open sqlite");
    init_schema(&conn).expect("init schema");

    let packs = [
        ("PPG_RMIR_RSL", include_str!("../../schemas/regulations/ppg_rmir_rsl.json")),
        ("CHEMSEC_SIN_LIST", include_str!("../../schemas/regulations/chemsec_sin_list.json")),
        ("IKEA_IOS_MAT", include_str!("../../schemas/regulations/ikea_ios_mat.json")),
        ("MATTEL_HASBRO_BV", include_str!("../../schemas/regulations/mattel_hasbro_bv.json")),
        ("EU_EN71_3", include_str!("../../schemas/regulations/eu_en71_3.json")),
        ("CN_VOC_STANDARDS", include_str!("../../schemas/regulations/cn_voc_standards.json")),
    ];

    for (code, json_str) in packs {
        let sum = import_regulation_pack_str(&mut conn, json_str)
            .unwrap_or_else(|e| panic!("failed importing {code}: {e}"));
        assert_eq!(sum.regulation_code, code);
        assert!(sum.rules_written >= 60, "expected >= 60 rules for {code}");
        let docs = get_regulation_source_docs_by_code(&conn, code).expect("docs");
        assert_eq!(docs.len(), 1, "missing source doc for {code}");
    }

    let specs: Vec<_> = packs
        .iter()
        .map(|(code, _)| load_report_regulation_spec(&conn, code).expect("load spec"))
        .collect();

    let rows = vec![
        CasInputRow {
            row_id: "pb".into(),
            cas_no: "7439-92-1".into(),
            content_raw: Some("100".into()),
            unit: "ppm".into(),
            material_note: Some("水性工业漆铅杂质".into()),
        },
        CasInputRow {
            row_id: "mit".into(),
            cas_no: "2682-20-4".into(),
            content_raw: Some("40".into()),
            unit: "ppm".into(),
            material_note: Some("罐内防腐剂".into()),
        },
        CasInputRow {
            row_id: "cybutryne".into(),
            cas_no: "28159-98-0".into(),
            content_raw: Some("50".into()),
            unit: "ppm".into(),
            material_note: Some("船舶防污剂".into()),
        },
    ];

    let rep = evaluate_compliance_report(&rows, &specs).expect("evaluate p0/p1 packs");
    let by_code: std::collections::HashMap<_, _> = rep
        .sections
        .iter()
        .map(|s| (s.regulation_code.as_str(), s))
        .collect();

    // Pb 100 ppm fails PPG (<=90), IKEA (<=40), Mattel/Hasbro (<=10), EN 71-3 (<=23)
    assert_eq!(by_code["PPG_RMIR_RSL"].items[0].outcome, CheckOutcome::Fail);
    assert_eq!(by_code["IKEA_IOS_MAT"].items[0].outcome, CheckOutcome::Fail);
    assert_eq!(by_code["MATTEL_HASBRO_BV"].items[0].outcome, CheckOutcome::Fail);
    assert_eq!(by_code["EU_EN71_3"].items[0].outcome, CheckOutcome::Fail);

    // MIT 40 ppm > 15 ppm fails IKEA IOS-MAT-0126/0207
    assert_eq!(by_code["IKEA_IOS_MAT"].items[1].outcome, CheckOutcome::Fail);

    // Cybutryne 50 ppm fails GB 30981.2-2025 ban in CN_VOC_STANDARDS
    assert_eq!(by_code["CN_VOC_STANDARDS"].items[2].outcome, CheckOutcome::Fail);
}

#[test]
fn imports_eight_global_expansion_packs_and_evaluates_2025_2026_limits() {
    use universal_compliance_shell_lib::domain::report_service::load_report_regulation_spec;
    use universal_compliance_shell_lib::infra::db::repo::get_regulation_source_docs_by_code;

    let mut conn = open_in_memory().expect("open sqlite");
    init_schema(&conn).expect("init schema");

    let packs = [
        ("GADSL", include_str!("../../schemas/regulations/gadsl.json")),
        ("SONY_SS00259", include_str!("../../schemas/regulations/sony_ss00259.json")),
        ("EU_PPWR_PACKAGING", include_str!("../../schemas/regulations/eu_ppwr_packaging.json")),
        ("CN_GB4806_10_FCM", include_str!("../../schemas/regulations/cn_gb4806_10_fcm.json")),
        ("US_CPSIA_ASTM_F963", include_str!("../../schemas/regulations/us_cpsia_astm_f963.json")),
        ("OEKO_TEX_STANDARD_100", include_str!("../../schemas/regulations/oeko_tex_standard_100.json")),
        ("CN_NEW_POLLUTANTS", include_str!("../../schemas/regulations/cn_new_pollutants.json")),
        ("JP_CSCL_KR_KREACH", include_str!("../../schemas/regulations/jp_cscl_kr_kreach.json")),
    ];

    for (code, json_str) in packs {
        let sum = import_regulation_pack_str(&mut conn, json_str)
            .unwrap_or_else(|e| panic!("failed importing {code}: {e}"));
        assert_eq!(sum.regulation_code, code);
        assert!(sum.rules_written >= 35, "expected >= 35 rules for {code}");
        let docs = get_regulation_source_docs_by_code(&conn, code).expect("docs");
        assert_eq!(docs.len(), 1, "missing authoritative source doc for {code}");
    }

    let specs: Vec<_> = packs
        .iter()
        .map(|(code, _)| load_report_regulation_spec(&conn, code).expect("load spec"))
        .collect();

    let rows = vec![
        CasInputRow {
            row_id: "uv328".into(),
            cas_no: "25973-55-1".into(),
            content_raw: Some("50".into()),
            unit: "ppm".into(),
            material_note: Some("紫外吸收剂 UV-328".into()),
        },
        CasInputRow {
            row_id: "bpa".into(),
            cas_no: "80-05-7".into(),
            content_raw: Some("25".into()),
            unit: "ppm".into(),
            material_note: Some("双酚 A".into()),
        },
        CasInputRow {
            row_id: "pfoa".into(),
            cas_no: "335-67-1".into(),
            content_raw: Some("1".into()),
            unit: "ppm".into(),
            material_note: Some("全氟辛酸 PFOA".into()),
        },
        CasInputRow {
            row_id: "pb".into(),
            cas_no: "7439-92-1".into(),
            content_raw: Some("120".into()),
            unit: "ppm".into(),
            material_note: Some("涂层铅杂质".into()),
        },
        CasInputRow {
            row_id: "mda".into(),
            cas_no: "101-77-9".into(),
            content_raw: Some("5".into()),
            unit: "ppm".into(),
            material_note: Some("芳香族伯胺 MDA".into()),
        },
    ];

    let rep = evaluate_compliance_report(&rows, &specs).expect("evaluate 8 global packs");
    let by_code: std::collections::HashMap<_, _> = rep
        .sections
        .iter()
        .map(|s| (s.regulation_code.as_str(), s))
        .collect();

    // UV-328 50 ppm fails GADSL (<=1), Sony SS-00259 (<=1), and Japan CSCL Class I (ban)
    assert_eq!(by_code["GADSL"].items[0].outcome, CheckOutcome::Fail);
    assert_eq!(by_code["SONY_SS00259"].items[0].outcome, CheckOutcome::Fail);
    assert_eq!(by_code["JP_CSCL_KR_KREACH"].items[0].outcome, CheckOutcome::Fail);

    // BPA 25 ppm fails OEKO-TEX 2025 tightened 10 ppm limit & EU PPWR ban
    assert_eq!(by_code["OEKO_TEX_STANDARD_100"].items[1].outcome, CheckOutcome::Fail);
    assert_eq!(by_code["EU_PPWR_PACKAGING"].items[1].outcome, CheckOutcome::Fail);

    // PFOA 1 ppm fails EU PPWR 25 ppb (0.025 ppm), CN New Pollutants ban, and Japan CSCL ban
    assert_eq!(by_code["EU_PPWR_PACKAGING"].items[2].outcome, CheckOutcome::Fail);
    assert_eq!(by_code["CN_NEW_POLLUTANTS"].items[2].outcome, CheckOutcome::Fail);
    assert_eq!(by_code["JP_CSCL_KR_KREACH"].items[2].outcome, CheckOutcome::Fail);

    // Pb 120 ppm fails US CPSIA/ASTM F963 (90 ppm), Sony (100 ppm), EU PPWR (100 ppm sum)
    assert_eq!(by_code["US_CPSIA_ASTM_F963"].items[3].outcome, CheckOutcome::Fail);
    assert_eq!(by_code["SONY_SS00259"].items[3].outcome, CheckOutcome::Fail);
    assert_eq!(by_code["EU_PPWR_PACKAGING"].items[3].outcome, CheckOutcome::Fail);

    // MDA 5 ppm fails GB 4806.10-2025 PAA ND (0.01 mg/kg)
    assert_eq!(by_code["CN_GB4806_10_FCM"].items[4].outcome, CheckOutcome::Fail);
}

#[test]
fn imports_four_wechat_packs_and_two_upgrades_and_evaluates_limits() {
    use universal_compliance_shell_lib::domain::report_service::load_report_regulation_spec;
    use universal_compliance_shell_lib::infra::db::repo::get_regulation_source_docs_by_code;

    const CN_HJ_JSON: &str = include_str!("../../schemas/regulations/cn_hj_ecolabel_coatings.json");
    const CN_THREE_JSON: &str =
        include_str!("../../schemas/regulations/cn_controlled_chemicals_three_lists.json");
    const US_EU_FCM_JSON: &str = include_str!("../../schemas/regulations/us_eu_fcm_coatings.json");
    const TW_TCCSCA_JSON: &str = include_str!("../../schemas/regulations/tw_tccsca_controlled.json");
    const IKEA_JSON: &str = include_str!("../../schemas/regulations/ikea_ios_mat.json");

    let mut conn = open_in_memory().expect("open sqlite");
    init_schema(&conn).expect("init schema");

    let packs = [
        ("CN_HJ_ECOLABEL_COATINGS", CN_HJ_JSON, 60usize),
        ("CN_CONTROLLED_CHEMICALS_THREE_LISTS", CN_THREE_JSON, 100usize),
        ("US_EU_FCM_COATINGS", US_EU_FCM_JSON, 50usize),
        ("TW_TCCSCA_CONTROLLED", TW_TCCSCA_JSON, 50usize),
        ("IKEA_IOS_MAT", IKEA_JSON, 280usize),
        ("EU_REACH_SVHC", EU_REACH_SVHC_JSON, 345usize),
    ];

    for (code, raw, min_rules) in packs {
        let sum = import_regulation_pack_str(&mut conn, raw)
            .unwrap_or_else(|e| panic!("failed importing {code}: {e}"));
        assert_eq!(sum.regulation_code, code);
        assert!(
            sum.rules_written >= min_rules,
            "{code} rules_written={} < {min_rules}",
            sum.rules_written
        );
        let reimport = import_regulation_pack_str(&mut conn, raw).expect("idempotent reimport");
        assert_eq!(reimport.rules_written, sum.rules_written);
        let docs = get_regulation_source_docs_by_code(&conn, code).expect("docs");
        assert_eq!(docs.len(), 1, "missing authoritative source doc for {code}");
    }

    let specs: Vec<_> = packs
        .iter()
        .map(|(code, _, _)| load_report_regulation_spec(&conn, code).expect("load spec"))
        .collect();

    let rows = vec![
        // 1. Formaldehyde 120 ppm -> fails HJ 2537-2014 (50 ppm)
        CasInputRow {
            row_id: "ch2o".into(),
            cas_no: "50-00-0".into(),
            content_raw: Some("120".into()),
            unit: "ppm".into(),
            material_note: Some("游离甲醛".into()),
        },
        // 2. 2-Butoxyethanol (111-76-2) 500 ppm -> fails HJ 2537 (300 ppm) & IKEA 2026-08 amendment ban
        CasInputRow {
            row_id: "bcs".into(),
            cas_no: "111-76-2".into(),
            content_raw: Some("500".into()),
            unit: "ppm".into(),
            material_note: Some("乙二醇丁醚".into()),
        },
        // 3. BPA (80-05-7) 100 ppm -> fails EU 2024/3190 FCM ban
        CasInputRow {
            row_id: "bpa".into(),
            cas_no: "80-05-7".into(),
            content_raw: Some("100".into()),
            unit: "ppm".into(),
            material_note: Some("双酚 A".into()),
        },
        // 4. DEHP (117-81-7) 2000 ppm -> fails TW TCCSCA (1000 ppm) & EU FCM (0.6 ppm)
        CasInputRow {
            row_id: "dehp".into(),
            cas_no: "117-81-7".into(),
            content_raw: Some("2000".into()),
            unit: "ppm".into(),
            material_note: Some("邻苯二甲酸酯 DEHP".into()),
        },
        // 5. Resorcinol (108-46-3) 1500 ppm -> fails EU REACH SVHC 254th potential SVHC (<1000 ppm)
        CasInputRow {
            row_id: "res".into(),
            cas_no: "108-46-3".into(),
            content_raw: Some("1500".into()),
            unit: "ppm".into(),
            material_note: Some("间苯二酚".into()),
        },
        // 6. Piperonal (120-57-0) 500 ppm -> fails CN Class 1 Precursor ban
        CasInputRow {
            row_id: "pip".into(),
            cas_no: "120-57-0".into(),
            content_raw: Some("500".into()),
            unit: "ppm".into(),
            material_note: Some("第一类易制毒前体".into()),
        },
    ];

    let rep = evaluate_compliance_report(&rows, &specs).expect("evaluate 4 new + 2 upgraded packs");
    let by_code: std::collections::HashMap<_, _> = rep
        .sections
        .iter()
        .map(|s| (s.regulation_code.as_str(), s))
        .collect();

    assert_eq!(by_code["CN_HJ_ECOLABEL_COATINGS"].items[0].outcome, CheckOutcome::Fail);
    assert_eq!(by_code["CN_HJ_ECOLABEL_COATINGS"].items[1].outcome, CheckOutcome::Fail);
    assert_eq!(by_code["IKEA_IOS_MAT"].items[1].outcome, CheckOutcome::Fail);
    assert_eq!(by_code["US_EU_FCM_COATINGS"].items[2].outcome, CheckOutcome::Fail);
    assert_eq!(by_code["TW_TCCSCA_CONTROLLED"].items[3].outcome, CheckOutcome::Fail);
    assert_eq!(by_code["EU_REACH_SVHC"].items[4].outcome, CheckOutcome::Fail);
    assert_eq!(
        by_code["CN_CONTROLLED_CHEMICALS_THREE_LISTS"].items[5].outcome,
        CheckOutcome::Fail
    );
}

#[test]
fn refined_control_type_taxonomy_imports_cleanly_and_preserves_legacy_compatibility() {
    use universal_compliance_shell_lib::domain::report_service::load_report_regulation_spec;

    let mut conn = open_in_memory().expect("open sqlite");
    init_schema(&conn).expect("init schema");

    for raw in [
        include_str!("../../schemas/regulations/cn_controlled_chemicals_three_lists.json"),
        include_str!("../../schemas/regulations/tw_tccsca_controlled.json"),
        include_str!("../../schemas/regulations/us_voc_epa_scaqmd.json"),
        include_str!("../../schemas/regulations/eu_reach_annex_xvii.json"),
    ] {
        import_regulation_pack_str(&mut conn, raw).expect("import refined pack");
    }

    for code in [
        "CN_CONTROLLED_CHEMICALS_THREE_LISTS",
        "TW_TCCSCA_CONTROLLED",
        "US_VOC_EPA_SCAQMD",
        "EU_REACH_ANNEX_XVII",
    ] {
        let spec = load_report_regulation_spec(&conn, code).expect("load refined spec");
        assert!(
            spec.rules
                .iter()
                .all(|r| r.control_type.as_deref() != Some("TRAINING_OR_PROCESS")),
            "unexpected legacy TRAINING_OR_PROCESS in {code}"
        );
    }

    let cn_spec = load_report_regulation_spec(&conn, "CN_CONTROLLED_CHEMICALS_THREE_LISTS")
        .expect("cn spec");
    let acetone = cn_spec
        .rules
        .iter()
        .find(|r| r.cas_no == "67-64-1")
        .expect("acetone rule");
    assert_eq!(acetone.control_type.as_deref(), Some("PERMIT_AND_FILING"));

    let us_spec = load_report_regulation_spec(&conn, "US_VOC_EPA_SCAQMD").expect("us spec");
    let nmp = us_spec
        .rules
        .iter()
        .find(|r| r.cas_no == "872-50-4")
        .expect("nmp rule");
    assert_eq!(nmp.control_type.as_deref(), Some("OCCUPATIONAL_CONTROL"));

    let reach_spec = load_report_regulation_spec(&conn, "EU_REACH_ANNEX_XVII").expect("reach spec");
    assert!(reach_spec
        .rules
        .iter()
        .any(|r| r.cas_no == "101-68-8" && r.control_type.as_deref() == Some("LABEL_AND_USE")));

    // Legacy pack compatibility check
    let legacy_pack = r#"{
      "schema_version": "1.0",
      "regulation": {
        "code": "LEGACY_CT_PACK",
        "name_zh": "旧分类兼容测试包",
        "name_en": null,
        "country_region": "TEST",
        "industry": "测试",
        "version": "1.0"
      },
      "rules": [
        {
          "cas_no": "101-68-8",
          "substance_name": "MDI",
          "rule_mode": "CONDITIONAL",
          "limit_value": 1000.0,
          "limit_unit": "ppm",
          "control_type": "TRAINING_OR_PROCESS"
        }
      ]
    }"#;
    let legacy_sum = import_regulation_pack_str(&mut conn, legacy_pack).expect("import legacy pack");
    assert_eq!(legacy_sum.rules_written, 1);
}
