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

/// Applies the idempotent 5-table database schema.
pub fn init_schema(conn: &Connection) -> DbResult<()> {
    conn.execute_batch(SCHEMA_SQL)?;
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
