use rusqlite::{Connection, params};
use sqlite_vec::sqlite3_vec_init;
use std::{error::Error, mem::transmute};

fn register_vec() {
    // SAFETY: sqlite3_vec_init is the sqlite-vec extension entry point; SQLite
    // requires it to be registered process-wide before opening the database.
    unsafe {
        let entry_point: unsafe extern "C" fn(
            *mut rusqlite::ffi::sqlite3,
            *mut *mut i8,
            *const rusqlite::ffi::sqlite3_api_routines,
        ) -> i32 = transmute(sqlite3_vec_init as *const ());
        rusqlite::ffi::sqlite3_auto_extension(Some(entry_point));
    }
}

fn vector_bytes(vector: &[f32]) -> Vec<u8> {
    vector
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: wigolo-sqlite-spike <database-path>")?;
    register_vec();

    let mut db = Connection::open(path)?;
    let journal_mode: String = db.query_row("PRAGMA journal_mode", [], |row| row.get(0))?;
    if !journal_mode.eq_ignore_ascii_case("wal") {
        return Err(format!("expected WAL mode, got {journal_mode}").into());
    }

    let typescript_fts: i64 = db.query_row(
        "SELECT COUNT(*) FROM url_cache_fts WHERE url_cache_fts MATCH 'typescriptspike'",
        [],
        |row| row.get(0),
    )?;
    if typescript_fts != 1 {
        return Err(format!("Rust could not query Node FTS row: {typescript_fts}").into());
    }

    let query = {
        let mut vector = vec![0.0_f32; 384];
        vector[0] = 1.0;
        vector_bytes(&vector)
    };

    let (seed_id, seed_distance): (String, f64) = db.query_row(
        "SELECT m.external_id, vec_distance_L2(d.embedding, ?1) AS distance
         FROM vec_documents d
         JOIN vec_id_map m ON m.rowid = d.rowid
         ORDER BY distance LIMIT 1",
        params![&query],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    if seed_id != "ts-seed" || seed_distance != 0.0 {
        return Err(format!("Rust could not read TS vector: {seed_id} at {seed_distance}").into());
    }

    let mut rust_vector = vec![0.0_f32; 384];
    rust_vector[1] = 1.0;
    let rust_bytes = vector_bytes(&rust_vector);
    let tx = db.transaction()?;
    tx.execute(
        "INSERT INTO vec_id_map (external_id) VALUES (?1)",
        ["rust-write"],
    )?;
    let rowid = tx.last_insert_rowid();
    tx.execute(
        "INSERT INTO vec_documents (rowid, embedding) VALUES (?1, ?2)",
        params![rowid, &rust_bytes],
    )?;
    tx.execute(
        "INSERT INTO vec_metadata
           (rowid, url, content_hash, model_id, created_at, extra_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            rowid,
            "https://synthetic.invalid/rust",
            "synthetic-hash",
            "BGE-small-en-v1.5",
            1_i64,
            r#"{"origin":"rust-spike"}"#
        ],
    )?;
    tx.execute(
        "INSERT INTO url_cache (url, normalized_url, title, markdown, fetched_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            "https://synthetic.invalid/rust-fts",
            "https://synthetic.invalid/rust-fts",
            "Rust FTS spike",
            "rustspike sqlite vector interoperability",
            "2026-01-01T00:00:00.000Z"
        ],
    )?;
    tx.commit()?;

    println!("Rust read Node vector and FTS, wrote a Rust vector and FTS row; WAL={journal_mode}");
    Ok(())
}
