use std::path::PathBuf;
use std::process;

use universal_compliance_shell_lib::domain::regulation_pack::import_regulation_pack_file;
use universal_compliance_shell_lib::infra::db::open_and_init;

fn main() {
    let mut args = std::env::args_os().skip(1);
    let Some(db_arg) = args.next() else {
        eprintln!("Usage: import_packs <sqlite_db_path> <pack_json>...");
        process::exit(2);
    };
    let pack_paths: Vec<PathBuf> = args.map(PathBuf::from).collect();
    if pack_paths.is_empty() {
        eprintln!("Usage: import_packs <sqlite_db_path> <pack_json>...");
        process::exit(2);
    }

    let db_path = PathBuf::from(db_arg);
    let mut conn = match open_and_init(&db_path) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("Failed to open sqlite db '{}': {err}", db_path.display());
            process::exit(1);
        }
    };

    for path in pack_paths {
        match import_regulation_pack_file(&mut conn, &path) {
            Ok(summary) => {
                println!(
                    "Imported {}: groups={}, rules={}",
                    summary.regulation_code, summary.groups_upserted, summary.rules_written
                );
            }
            Err(err) => {
                eprintln!("Failed importing '{}': {err}", path.display());
                process::exit(1);
            }
        }
    }
}
