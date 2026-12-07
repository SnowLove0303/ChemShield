use universal_compliance_shell_lib::domain::regulation_pack::import_regulation_pack_str;
use universal_compliance_shell_lib::infra::db::{
    init_schema, open_in_memory,
    repo::{list_rules_by_regulation, list_substance_groups, query_regulations},
};

const EU_ROHS_JSON: &str = include_str!("../../schemas/regulations/eu_rohs.json");
const CN_ROHS_JSON: &str = include_str!("../../schemas/regulations/cn_rohs.json");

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
