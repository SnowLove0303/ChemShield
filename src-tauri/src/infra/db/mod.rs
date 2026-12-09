pub mod catalog;
pub mod repo;

use std::path::Path;
use rusqlite::Connection;
use thiserror::Error;

/// L1 SQLite persistence errors.
#[derive(Debug, Error)]
pub enum DbError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub type DbResult<T> = Result<T, DbError>;

const SCHEMA_SQL: &str = include_str!("schema.sql");

/// Applies the idempotent 5-table database schema, column migrations, and triggers.
pub fn init_schema(conn: &Connection) -> DbResult<()> {
    conn.execute_batch(SCHEMA_SQL)?;
    migrate_regulations_columns(conn)?;
    migrate_regulation_rules_columns(conn)?;
    ensure_regulation_triggers(conn)?;
    Ok(())
}

fn migrate_regulations_columns(conn: &Connection) -> DbResult<()> {
    let mut stmt = conn.prepare("PRAGMA table_info(regulations)")?;
    let columns = stmt.query_map([], |row| row.get::<_, String>(1))?;
    let mut has_updated_at = false;
    let mut has_profile_json = false;
    let mut has_source_docs_json = false;
    for col in columns {
        match col?.as_str() {
            "updated_at" => has_updated_at = true,
            "profile_json" => has_profile_json = true,
            "source_docs_json" => has_source_docs_json = true,
            _ => {}
        }
    }

    if !has_updated_at {
        conn.execute_batch(
            "ALTER TABLE regulations ADD COLUMN updated_at TEXT NOT NULL DEFAULT '';\n\
             UPDATE regulations\n\
             SET updated_at = strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')\n\
             WHERE updated_at = '';",
        )?;
    } else {
        conn.execute(
            "UPDATE regulations
             SET updated_at = strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')
             WHERE TRIM(updated_at) = ''",
            [],
        )?;
    }

    if !has_profile_json {
        conn.execute("ALTER TABLE regulations ADD COLUMN profile_json TEXT", [])?;
    }
    if !has_source_docs_json {
        conn.execute("ALTER TABLE regulations ADD COLUMN source_docs_json TEXT", [])?;
    }
    Ok(())
}

fn migrate_regulation_rules_columns(conn: &Connection) -> DbResult<()> {
    let mut stmt = conn.prepare("PRAGMA table_info(regulation_rules)")?;
    let columns = stmt.query_map([], |row| row.get::<_, String>(1))?;
    let mut has_rule_meta_json = false;
    for col in columns {
        if col?.as_str() == "rule_meta_json" {
            has_rule_meta_json = true;
        }
    }
    if !has_rule_meta_json {
        conn.execute(
            "ALTER TABLE regulation_rules ADD COLUMN rule_meta_json TEXT",
            [],
        )?;
    }
    Ok(())
}

fn ensure_regulation_triggers(conn: &Connection) -> DbResult<()> {
    conn.execute_batch(
        "CREATE TRIGGER IF NOT EXISTS trg_regulation_rules_touch_insert
         AFTER INSERT ON regulation_rules
         BEGIN
             UPDATE regulations
             SET updated_at = strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')
             WHERE id = NEW.regulation_id;
         END;

         CREATE TRIGGER IF NOT EXISTS trg_regulation_rules_touch_update
         AFTER UPDATE ON regulation_rules
         BEGIN
             UPDATE regulations
             SET updated_at = strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')
             WHERE id = NEW.regulation_id;
             UPDATE regulations
             SET updated_at = strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')
             WHERE id = OLD.regulation_id AND OLD.regulation_id != NEW.regulation_id;
         END;

         CREATE TRIGGER IF NOT EXISTS trg_regulation_rules_touch_delete
         AFTER DELETE ON regulation_rules
         BEGIN
             UPDATE regulations
             SET updated_at = strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')
             WHERE id = OLD.regulation_id;
         END;",
    )?;
    Ok(())
}

/// Opens a file-backed SQLite connection, configures pragmas, and initializes schema.
pub fn open_and_init(path: &Path) -> DbResult<Connection> {
    let conn = open_connection(path)?;
    init_schema(&conn)?;
    Ok(conn)
}

/// Opens a file-backed SQLite connection with foreign keys enabled.
pub fn open_connection(path: &Path) -> DbResult<Connection> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let conn = Connection::open(path)?;
    configure_connection(&conn)?;
    Ok(conn)
}

/// Opens an in-memory SQLite connection with foreign keys enabled.
pub fn open_in_memory() -> DbResult<Connection> {
    let conn = Connection::open_in_memory()?;
    configure_connection(&conn)?;
    Ok(conn)
}

fn configure_connection(conn: &Connection) -> DbResult<()> {
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;\n\
         PRAGMA journal_mode = WAL;\n\
         PRAGMA busy_timeout = 5000;",
    )?;
    Ok(())
}
