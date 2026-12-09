use universal_compliance_shell_lib::infra::db::{
    init_schema, open_in_memory,
    repo::{
        insert_evaluation_result, list_evaluation_results, list_projects,
        list_regulation_facets, list_rules_by_regulation, list_substance_groups,
        query_regulation_detail, query_regulation_summaries, query_regulations, rename_project,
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
        profile: None,
    };
    let reg_b = RegulationRecord {
        id: "reg-b".into(),
        code: "STD_B_1".into(),
        name_zh: "示例标准B".into(),
        name_en: None,
        country_region: "REGION_2".into(),
        industry: "SECTOR_TEXTILE".into(),
        version: "2026.2".into(),
        profile: None,
    };
    upsert_regulation(&conn, &reg_a).expect("upsert reg_a");
    upsert_regulation(&conn, &reg_b).expect("upsert reg_b");

    let filtered = query_regulations(&conn, &["REGION_1"], &["SECTOR_COATING"]).expect("query");
    assert_eq!(filtered, vec![reg_a.clone()]);

    // Boundary: partial token must NOT substring-match.
    let partial = query_regulations(&conn, &["REGION_1"], &["SECTOR"]).expect("partial query");
    assert!(partial.is_empty());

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
        substance_name: Some("测试物质".into()),
        rule_mode: "GROUP_SUM".into(),
        limit_value: Some(1000.0),
        limit_unit: "ppm".into(),
        limit_text: None,
        scope: Some("SUB_SCOPE_1".into()),
        control_type: None,
        applicable_tags: Vec::new(),
    };
    let rule_2 = RegulationRuleRecord {
        id: "rule-2".into(),
        regulation_id: "reg-a".into(),
        group_id: None,
        cas_no: "0000-00-1".into(),
        substance_name: Some("条件物质".into()),
        rule_mode: "CONDITIONAL".into(),
        limit_value: None,
        limit_unit: "ppm".into(),
        limit_text: None,
        scope: Some("Entry X".into()),
        control_type: None,
        applicable_tags: Vec::new(),
    };
    upsert_regulation_rule(&conn, &rule_1).expect("upsert rule_1");
    upsert_regulation_rule(&conn, &rule_2).expect("upsert rule_2");

    let bad_rule = RegulationRuleRecord {
        id: "rule-bad".into(),
        regulation_id: "reg-a".into(),
        group_id: None,
        cas_no: "0000-00-2".into(),
        substance_name: None,
        rule_mode: "INVALID_MODE".into(),
        limit_value: None,
        limit_unit: "ppm".into(),
        limit_text: None,
        scope: None,
        control_type: None,
        applicable_tags: Vec::new(),
    };
    assert!(
        upsert_regulation_rule(&conn, &bad_rule).is_err(),
        "CHECK constraint must reject invalid rule_mode"
    );

    let rules = list_rules_by_regulation(&conn, "reg-a").expect("list rules");
    assert_eq!(rules.len(), 2);
}

#[test]
fn stress_test_real_multi_country_industry_regulations_fit_schema() {
    let conn = open_in_memory().expect("open in-memory sqlite");
    init_schema(&conn).expect("init schema");

    let regs = vec![
        RegulationRecord {
            id: "r-rohs".into(),
            code: "EU_ROHS".into(),
            name_zh: "欧盟 RoHS 2.0 限制物质清单".into(),
            name_en: Some("EU RoHS 2.0 (2011/65/EU & (EU) 2015/863)".into()),
            country_region: "EU".into(),
            industry: "电子电气".into(),
            version: "2015/863".into(),
            profile: None,
        },
        RegulationRecord {
            id: "r-ax17".into(),
            code: "REACH_ANNEX_XVII".into(),
            name_zh: "欧盟 REACH 附录 XVII 限制物质清单".into(),
            name_en: Some("REACH Annex XVII".into()),
            country_region: "EU".into(),
            industry: "电子电气, 鞋服纺织, 涂料, 胶粘剂".into(),
            version: "2026".into(),
            profile: None,
        },
        RegulationRecord {
            id: "r-afps".into(),
            code: "AFPS_PAK".into(),
            name_zh: "德国 AfPS GS 2019:01 PAK 多环芳烃限制".into(),
            name_en: Some("AfPS GS 2019:01 PAK".into()),
            country_region: "DE".into(),
            industry: "鞋服纺织,消费品".into(),
            version: "2019:01".into(),
            profile: None,
        },
        RegulationRecord {
            id: "r-gb33372".into(),
            code: "CN_GB_33372_2020".into(),
            name_zh: "中国胶粘剂挥发性有机化合物限量".into(),
            name_en: Some("GB 33372-2020".into()),
            country_region: "CN".into(),
            industry: "胶粘剂".into(),
            version: "2020".into(),
            profile: None,
        },
    ];
    for reg in &regs {
        upsert_regulation(&conn, reg).expect("insert regulation");
    }

    let groups = vec![
        SubstanceGroupRecord {
            id: "g-pb".into(),
            code: "ELM_LEAD".into(),
            name_zh: "铅及化合物 (Pb)".into(),
            name_en: Some("Lead".into()),
            kind: "ELEMENT".into(),
        },
        SubstanceGroupRecord {
            id: "g-phthalates".into(),
            code: "GRP_PHTHALATES".into(),
            name_zh: "邻苯二甲酸酯类".into(),
            name_en: Some("Phthalates".into()),
            kind: "GROUP".into(),
        },
        SubstanceGroupRecord {
            id: "g-pahs".into(),
            code: "GRP_PAHS_15".into(),
            name_zh: "15项多环芳烃 (PAHs)".into(),
            name_en: Some("15 PAHs".into()),
            kind: "GROUP".into(),
        },
    ];
    for grp in &groups {
        upsert_substance_group(&conn, grp).expect("insert group");
    }

    let rules = vec![
        RegulationRuleRecord {
            id: "rl-rohs-pb".into(),
            regulation_id: "r-rohs".into(),
            group_id: Some("g-pb".into()),
            cas_no: "7439-92-1".into(),
            substance_name: Some("铅".into()),
            rule_mode: "BLACKLIST".into(),
            limit_value: Some(1000.0),
            limit_unit: "ppm".into(),
        limit_text: None,
            scope: None,
            control_type: None,
            applicable_tags: Vec::new(),
        },
        RegulationRuleRecord {
            id: "rl-ax17-pb".into(),
            regulation_id: "r-ax17".into(),
            group_id: Some("g-pb".into()),
            cas_no: "7439-92-1".into(),
            substance_name: Some("铅".into()),
            rule_mode: "CONDITIONAL".into(),
            limit_value: None,
            limit_unit: "ppm".into(),
        limit_text: None,
            scope: Some("Entry 63: 消费品及可触及部件限制".into()),
            control_type: None,
            applicable_tags: Vec::new(),
        },
        RegulationRuleRecord {
            id: "rl-ax17-dehp".into(),
            regulation_id: "r-ax17".into(),
            group_id: Some("g-phthalates".into()),
            cas_no: "117-81-7".into(),
            substance_name: Some("邻苯二甲酸二(2-乙基己基)酯 (DEHP)".into()),
            rule_mode: "GROUP_SUM".into(),
            limit_value: Some(1000.0),
            limit_unit: "ppm".into(),
        limit_text: None,
            scope: Some("Entry 51: 四项邻苯总和".into()),
            control_type: None,
            applicable_tags: Vec::new(),
        },
        RegulationRuleRecord {
            id: "rl-afps-bap-cat1".into(),
            regulation_id: "r-afps".into(),
            group_id: Some("g-pahs".into()),
            cas_no: "50-32-8".into(),
            substance_name: Some("苯并[a]芘".into()),
            rule_mode: "BLACKLIST".into(),
            limit_value: Some(0.2),
            limit_unit: "ppm".into(),
        limit_text: None,
            scope: Some("Category 1".into()),
            control_type: None,
            applicable_tags: Vec::new(),
        },
        RegulationRuleRecord {
            id: "rl-afps-bap-sum1".into(),
            regulation_id: "r-afps".into(),
            group_id: Some("g-pahs".into()),
            cas_no: "50-32-8".into(),
            substance_name: Some("苯并[a]芘".into()),
            rule_mode: "GROUP_SUM".into(),
            limit_value: Some(1.0),
            limit_unit: "ppm".into(),
        limit_text: None,
            scope: Some("Category 1 (15 PAH Sum)".into()),
            control_type: None,
            applicable_tags: Vec::new(),
        },
        RegulationRuleRecord {
            id: "rl-gb33372-voc".into(),
            regulation_id: "r-gb33372".into(),
            group_id: None,
            cas_no: "METRIC-VOC".into(),
            substance_name: Some("挥发性有机化合物 (VOC)".into()),
            rule_mode: "BLACKLIST".into(),
            limit_value: Some(50.0),
            limit_unit: "g/L".into(),
        limit_text: None,
            scope: Some("水基型聚氨酯胶粘剂".into()),
            control_type: None,
            applicable_tags: Vec::new(),
        },
    ];
    for rule in &rules {
        upsert_regulation_rule(&conn, rule).expect("insert rule");
    }

    // 1) Multi-industry comma token match for EU + 鞋服纺织 -> only REACH_ANNEX_XVII.
    let eu_textile = query_regulations(&conn, &["EU"], &["鞋服纺织"]).expect("query eu textile");
    assert_eq!(eu_textile.len(), 1);
    assert_eq!(eu_textile[0].code, "REACH_ANNEX_XVII");

    // 2) Substring guard: "鞋服" must not match "鞋服纺织".
    let substring_guard = query_regulations(&conn, &["EU"], &["鞋服"]).expect("substring check");
    assert!(substring_guard.is_empty());

    // 3) CN + 胶粘剂 -> CN_GB_33372_2020 with g/L unit preserved.
    let cn_adh = query_regulations(&conn, &["CN"], &["胶粘剂"]).expect("query cn adhesive");
    assert_eq!(cn_adh.len(), 1);
    let cn_rules = list_rules_by_regulation(&conn, &cn_adh[0].id).expect("list cn rules");
    assert_eq!(cn_rules[0].limit_value, Some(50.0));
    assert_eq!(cn_rules[0].limit_unit, "g/L");

    // 4) AfPS PAK stores both BLACKLIST and GROUP_SUM on the same CAS across scopes.
    let afps_rules = list_rules_by_regulation(&conn, "r-afps").expect("list afps rules");
    assert_eq!(afps_rules.len(), 2);
}

#[test]
fn query_regulation_summaries_aggregates_counts_facets_and_escaped_keywords() {
    let conn = open_in_memory().expect("open in-memory sqlite");
    init_schema(&conn).expect("init schema");

    let regs = vec![
        RegulationRecord {
            id: "reg-1".into(),
            code: "REG_ALPHA".into(),
            name_zh: "玩具通用限值标准 100% 管控".into(),
            name_en: Some("Toy Standard Alpha".into()),
            country_region: "US_CA".into(),
            industry: "玩具, 通用".into(),
            version: "2026.1".into(),
            profile: Some(universal_compliance_shell_lib::infra::db::repo::RegulationProfile {
                authority: Some("Test Authority".into()),
                status: Some("现行有效".into()),
                applicable_scenarios: Some("玩具出口时适用".into()),
                ..Default::default()
            }),
        },
        RegulationRecord {
            id: "reg-2".into(),
            code: "REG_BETA".into(),
            name_zh: "消费品化学规范_Beta".into(),
            name_en: Some("Consumer Beta".into()),
            country_region: "JP, KR".into(),
            industry: "鞋服纺织,通用".into(),
            version: "Rev_2".into(),
            profile: None,
        },
    ];
    for reg in &regs {
        upsert_regulation(&conn, reg).expect("upsert regulation");
    }

    // Only reg-1 receives 2 rules; reg-2 deliberately has 0 rules.
    for idx in 1..=2 {
        upsert_regulation_rule(
            &conn,
            &RegulationRuleRecord {
                id: format!("rl-{idx}"),
                regulation_id: "reg-1".into(),
                group_id: None,
                cas_no: format!("METRIC-TEST-{idx}"),
                substance_name: Some(format!("Indicator {idx}")),
                rule_mode: "BLACKLIST".into(),
                limit_value: Some(100.0),
                limit_unit: "ppm".into(),
        limit_text: None,
                scope: None,
                control_type: None,
                applicable_tags: Vec::new(),
            },
        )
        .expect("insert rule");
    }

    let facets = list_regulation_facets(&conn).expect("facets");
    assert_eq!(facets.countries, vec!["US_CA", "JP", "KR"]);
    assert_eq!(facets.industries, vec!["玩具", "通用", "鞋服纺织"]);

    let all = query_regulation_summaries(&conn, &[], &[], None).expect("all summaries");
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].code, "REG_ALPHA");
    assert_eq!(all[0].rule_count, 2);
    assert_eq!(
        all[0]
            .profile
            .as_ref()
            .and_then(|p| p.applicable_scenarios.as_deref()),
        Some("玩具出口时适用")
    );
    assert_eq!(all[1].code, "REG_BETA");
    assert_eq!(all[1].rule_count, 0);
    assert!(all[1].profile.is_none());

    // Escaped '%' and '_' must match literally, not as SQL wildcards.
    let pct_hits =
        query_regulation_summaries(&conn, &[], &[], Some("100%")).expect("percent keyword");
    assert_eq!(pct_hits.len(), 1);
    assert_eq!(pct_hits[0].code, "REG_ALPHA");

    let underscore_hits =
        query_regulation_summaries(&conn, &[], &[], Some("_Beta")).expect("underscore keyword");
    assert_eq!(underscore_hits.len(), 1);
    assert_eq!(underscore_hits[0].code, "REG_BETA");

    // Combined country + industry + case-insensitive English keyword filter.
    let combined = query_regulation_summaries(&conn, &["JP"], &["通用"], Some("consumer"))
        .expect("combined filter");
    assert_eq!(combined.len(), 1);
    assert_eq!(combined[0].code, "REG_BETA");
    assert!(!combined[0].updated_at.trim().is_empty());
}

#[test]
fn updated_at_migrates_legacy_db_and_refreshes_on_rule_mutations_and_detail_query() {
    // Simulate a legacy DB created before regulations.updated_at existed.
    let conn = open_in_memory().expect("open memory");
    conn.execute_batch(
        "CREATE TABLE regulations (
            id TEXT PRIMARY KEY NOT NULL,
            code TEXT NOT NULL UNIQUE,
            name_zh TEXT NOT NULL,
            name_en TEXT,
            country_region TEXT NOT NULL,
            industry TEXT NOT NULL,
            version TEXT NOT NULL
        );
        INSERT INTO regulations (id, code, name_zh, name_en, country_region, industry, version)
        VALUES ('reg-legacy', 'LEGACY_1', '旧库法规', NULL, 'CN', '电子电器', '1.0');",
    )
    .expect("seed legacy table");

    // Idempotent init_schema must add updated_at, backfill it, and install triggers.
    init_schema(&conn).expect("migrate legacy schema");
    let after_migrate = query_regulation_summaries(&conn, &[], &[], None).expect("query migrated");
    assert_eq!(after_migrate.len(), 1);
    assert!(!after_migrate[0].updated_at.trim().is_empty());

    // Set sentinel timestamp to verify SQLite trigger auto-updates on rule insert/update/delete.
    conn.execute(
        "UPDATE regulations SET updated_at = '2000-01-01 00:00:00' WHERE id = 'reg-legacy'",
        [],
    )
    .expect("set sentinel timestamp");

    upsert_substance_group(
        &conn,
        &SubstanceGroupRecord {
            id: "grp-a".into(),
            code: "GRP_A".into(),
            name_zh: "重金属类".into(),
            name_en: None,
            kind: "GROUP".into(),
        },
    )
    .expect("upsert group");

    upsert_regulation_rule(
        &conn,
        &RegulationRuleRecord {
            id: "r-1".into(),
            regulation_id: "reg-legacy".into(),
            group_id: Some("grp-a".into()),
            cas_no: "7439-92-1".into(),
            substance_name: Some("铅".into()),
            rule_mode: "BLACKLIST".into(),
            limit_value: Some(1000.0),
            limit_unit: "ppm".into(),
        limit_text: None,
            scope: Some("电子部件".into()),
            control_type: None,
            applicable_tags: Vec::new(),
        },
    )
    .expect("insert rule 1");

    let after_insert = query_regulation_summaries(&conn, &[], &[], None).expect("after insert");
    assert_ne!(after_insert[0].updated_at, "2000-01-01 00:00:00");

    // Reset sentinel and verify rule deletion also triggers updated_at refresh.
    conn.execute(
        "UPDATE regulations SET updated_at = '2000-01-01 00:00:00' WHERE id = 'reg-legacy'",
        [],
    )
    .expect("reset sentinel");
    upsert_regulation_rule(
        &conn,
        &RegulationRuleRecord {
            id: "r-2".into(),
            regulation_id: "reg-legacy".into(),
            group_id: None,
            cas_no: "METRIC:VOC".into(),
            substance_name: Some("总VOC".into()),
            rule_mode: "CONDITIONAL".into(),
            limit_value: Some(50.0),
            limit_unit: "g/L".into(),
        limit_text: None,
            scope: None,
            control_type: None,
            applicable_tags: Vec::new(),
        },
    )
    .expect("insert rule 2");
    conn.execute("DELETE FROM regulation_rules WHERE id = 'r-2'", [])
        .expect("delete rule 2");
    let after_delete = query_regulation_summaries(&conn, &[], &[], None).expect("after delete");
    assert_ne!(after_delete[0].updated_at, "2000-01-01 00:00:00");

    // Re-insert ungrouped rule and verify detail query joins groups & filters cleanly.
    upsert_regulation_rule(
        &conn,
        &RegulationRuleRecord {
            id: "r-2".into(),
            regulation_id: "reg-legacy".into(),
            group_id: None,
            cas_no: "METRIC:VOC".into(),
            substance_name: Some("总VOC".into()),
            rule_mode: "CONDITIONAL".into(),
            limit_value: Some(50.0),
            limit_unit: "g/L".into(),
        limit_text: None,
            scope: None,
            control_type: None,
            applicable_tags: Vec::new(),
        },
    )
    .expect("reinsert rule 2");

    let full_detail = query_regulation_detail(&conn, "reg-legacy", None, None, None)
        .expect("detail")
        .expect("some detail");
    assert_eq!(full_detail.regulation.rule_count, 2);
    assert_eq!(full_detail.groups.len(), 1);
    assert_eq!(full_detail.rule_modes, vec!["BLACKLIST", "CONDITIONAL"]);
    assert_eq!(full_detail.rules.len(), 2);

    let filtered = query_regulation_detail(&conn, "reg-legacy", Some("GRP_A"), None, Some("7439"))
        .expect("filtered detail")
        .expect("some filtered");
    assert_eq!(filtered.rules.len(), 1);
    assert_eq!(filtered.rules[0].group_name_zh.as_deref(), Some("重金属类"));

    assert!(query_regulation_detail(&conn, "missing-reg", None, None, None)
        .expect("missing detail")
        .is_none());
}
