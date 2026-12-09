CREATE TABLE IF NOT EXISTS projects (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE,
    customer_name TEXT
);

CREATE TABLE IF NOT EXISTS evaluation_results (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL REFERENCES projects(id),
    model_code TEXT NOT NULL,
    country_region TEXT,
    industry TEXT,
    result_json TEXT NOT NULL,
    evaluated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_evaluation_results_project_id
    ON evaluation_results(project_id);
CREATE INDEX IF NOT EXISTS idx_evaluation_results_model_code
    ON evaluation_results(model_code);
CREATE INDEX IF NOT EXISTS idx_evaluation_results_evaluated_at
    ON evaluation_results(evaluated_at);

CREATE TABLE IF NOT EXISTS regulations (
    id TEXT PRIMARY KEY NOT NULL,
    code TEXT NOT NULL UNIQUE,
    name_zh TEXT NOT NULL,
    name_en TEXT,
    country_region TEXT NOT NULL,
    industry TEXT NOT NULL,
    version TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')),
    profile_json TEXT,
    source_docs_json TEXT
);

CREATE INDEX IF NOT EXISTS idx_regulations_country_region
    ON regulations(country_region);
CREATE INDEX IF NOT EXISTS idx_regulations_industry
    ON regulations(industry);

CREATE TABLE IF NOT EXISTS substance_groups (
    id TEXT PRIMARY KEY NOT NULL,
    code TEXT NOT NULL UNIQUE,
    name_zh TEXT NOT NULL,
    name_en TEXT,
    kind TEXT NOT NULL CHECK (kind IN ('GROUP', 'ELEMENT'))
);

CREATE TABLE IF NOT EXISTS regulation_rules (
    id TEXT PRIMARY KEY NOT NULL,
    regulation_id TEXT NOT NULL REFERENCES regulations(id) ON DELETE CASCADE,
    group_id TEXT REFERENCES substance_groups(id) ON DELETE SET NULL,
    cas_no TEXT NOT NULL,
    substance_name TEXT,
    rule_mode TEXT NOT NULL CHECK (rule_mode IN ('BLACKLIST', 'GROUP_SUM', 'WHITELIST', 'CONDITIONAL')),
    limit_value REAL,
    limit_unit TEXT NOT NULL DEFAULT 'ppm',
    scope TEXT,
    rule_meta_json TEXT
);

CREATE INDEX IF NOT EXISTS idx_regulation_rules_regulation_id
    ON regulation_rules(regulation_id);
CREATE INDEX IF NOT EXISTS idx_regulation_rules_cas_no
    ON regulation_rules(cas_no);
