use anyhow::Error;
use plugin_mesh_core::{context::{Context, InvokeResult}, plugin};

mod input;

use input::{Input, GetCommand, SetCommand, DeleteCommand};

#[plugin]
pub async fn init(input: Vec<u8>, _: Context) -> InvokeResult {

    let Input { command, payload } = serde_json::from_slice(&input)?;

    match command.as_str() {
        "get" => {
            let GetCommand { key } = serde_json::from_value(payload)?;

            let value: String = get_sqlite_conn().await?
                .conn(|conn|
                    conn.query_one("SELECT v FROM kv WHERE k = ?", [key], |row| row.get(0))
                ).await?;

            InvokeResult::Ok(value.as_bytes().to_vec())
        },
        "set" => {
            let SetCommand { key, value } = serde_json::from_value(payload)?;

            let rows_affected = get_sqlite_conn().await?
                .conn(|conn|
                    conn.execute(
                        "INSERT INTO kv (k, v) VALUES (?, ?)
                        ON CONFLICT(k) DO UPDATE SET v = ?",
                        [key, value.clone(), value])
                ).await?;

            InvokeResult::Ok(rows_affected.to_string().as_bytes().to_vec())
        },
        "delete" => {
            let DeleteCommand { key } = serde_json::from_value(payload)?;

            let rows_affected = get_sqlite_conn().await?
                .conn(|conn|
                    conn.execute("DELETE FROM kv WHERE k = ?", [key])
                ).await?;

            InvokeResult::Ok(rows_affected.to_string().as_bytes().to_vec())
        },
        _ => {
            InvokeResult::Err(Error::msg("Invalid command"))
        }
    }
}

async fn get_sqlite_conn() -> anyhow::Result<async_sqlite::Client> {

    let db_path = std::env::home_dir().unwrap().join(".kv.sqlite3");
    let db_exists = tokio::fs::metadata(&db_path).await.is_ok();

    let client = async_sqlite::ClientBuilder::new()
        .path(&db_path)
        .journal_mode(async_sqlite::JournalMode::Wal)
        .open()
        .await?;

    if !db_exists {
        client.conn(|conn| {
            conn.execute_batch("
                CREATE TABLE IF NOT EXISTS kv (
                    k TEXT PRIMARY KEY,
                    v TEXT
                );
            ")
        }).await?;
    }

    Ok(client)
}