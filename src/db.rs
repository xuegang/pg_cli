use tokio_postgres::{Client, NoTls, Row};
use tokio_postgres::types::Type;
use crate::types::{ConnectionConfig, ColumnInfo, ColumnDef};

/// 根据 PostgreSQL 列类型将值转换为字符串显示。
/// 不同类型的值需要用对应的 Rust 类型提取再转字符串。
fn pg_value_to_string(row: &Row, i: usize) -> String {
    let t = row.columns()[i].type_();
    match *t {
        Type::BOOL => row.try_get::<_, bool>(i).map(|v| v.to_string()).unwrap_or_else(|_| "NULL".into()),
        Type::INT2 => row.try_get::<_, i16>(i).map(|v| v.to_string()).unwrap_or_else(|_| "NULL".into()),
        Type::INT4 => row.try_get::<_, i32>(i).map(|v| v.to_string()).unwrap_or_else(|_| "NULL".into()),
        Type::INT8 => row.try_get::<_, i64>(i).map(|v| v.to_string()).unwrap_or_else(|_| "NULL".into()),
        Type::FLOAT4 => row.try_get::<_, f32>(i).map(|v| v.to_string()).unwrap_or_else(|_| "NULL".into()),
        Type::FLOAT8 => row.try_get::<_, f64>(i).map(|v| v.to_string()).unwrap_or_else(|_| "NULL".into()),
        Type::NUMERIC => row.try_get::<_, String>(i).unwrap_or_else(|_| "NULL".into()),
        Type::TEXT | Type::VARCHAR | Type::BPCHAR | Type::CHAR => {
            match row.try_get::<_, Option<&str>>(i) {
                Ok(Some(v)) => v.to_string(),
                Ok(None) => "NULL".into(),
                Err(_) => row.try_get::<_, String>(i).unwrap_or_else(|_| "NULL".into()),
            }
        }
        Type::JSON | Type::JSONB => row.try_get::<_, String>(i).unwrap_or_else(|_| "NULL".into()),
        Type::DATE => row.try_get::<_, chrono::NaiveDate>(i)
            .map(|v| v.to_string())
            .unwrap_or_else(|_| "NULL".into()),
        Type::TIME => row.try_get::<_, chrono::NaiveTime>(i)
            .map(|v| v.to_string())
            .unwrap_or_else(|_| "NULL".into()),
        Type::TIMESTAMP => row.try_get::<_, chrono::NaiveDateTime>(i)
            .map(|v| v.to_string())
            .unwrap_or_else(|_| "NULL".into()),
        Type::TIMESTAMPTZ => row.try_get::<_, chrono::DateTime<chrono::Utc>>(i)
            .map(|v| v.to_rfc3339())
            .unwrap_or_else(|_| "NULL".into()),
        ref other if other == &Type::BYTEA => {
            row.try_get::<_, Vec<u8>>(i)
                .map(|v| format!("[{} 字节]", v.len()))
                .unwrap_or_else(|_| "NULL".into())
        }
        _ => {
            if let Ok(v) = row.try_get::<_, String>(i) { return v; }
            if let Ok(v) = row.try_get::<_, i32>(i) { return v.to_string(); }
            if let Ok(v) = row.try_get::<_, i64>(i) { return v.to_string(); }
            if let Ok(v) = row.try_get::<_, f64>(i) { return v.to_string(); }
            if let Ok(v) = row.try_get::<_, bool>(i) { return v.to_string(); }
            "NULL".into()
        }
    }
}

pub async fn connect(config: &ConnectionConfig) -> Result<(Client, String), String> {
    let conn_str = format!(
        "host={} port={} user={} dbname={} password={}",
        config.host,
        config.port,
        config.user,
        config.dbname,
        config.password.as_deref().unwrap_or(""),
    );

    let (client, connection) = tokio_postgres::connect(&conn_str, NoTls)
        .await
        .map_err(|e| e.to_string())?;

    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("connection error: {}", e);
        }
    });

    let row = client
        .query_one("SELECT version()", &[])
        .await
        .map_err(|e| e.to_string())?;
    let full_version: String = row.try_get(0).map_err(|e| e.to_string())?;
    let short_version = full_version
        .split(',')
        .next()
        .unwrap_or(&full_version)
        .to_string();

    Ok((client, short_version))
}

pub async fn load_schemas(client: &Client) -> Result<Vec<String>, String> {
    let rows = client
        .query(
            "SELECT schema_name FROM information_schema.schemata ORDER BY schema_name",
            &[],
        )
        .await
        .map_err(|e| e.to_string())?;

    Ok(rows
        .iter()
        .map(|r| r.try_get::<_, String>(0).unwrap_or_default())
        .collect())
}

pub async fn load_tables(client: &Client, schema: &str) -> Result<Vec<String>, String> {
    let rows = client
        .query(
            "SELECT table_name FROM information_schema.tables WHERE table_schema = $1 ORDER BY table_name",
            &[&schema],
        )
        .await
        .map_err(|e| e.to_string())?;

    Ok(rows
        .iter()
        .map(|r| r.try_get::<_, String>(0).unwrap_or_default())
        .collect())
}

pub async fn load_table_columns(
    client: &Client,
    schema: &str,
    table: &str,
) -> Result<Vec<ColumnInfo>, String> {
    let rows = client
        .query(
            "SELECT
                c.column_name,
                c.data_type,
                c.is_nullable,
                CASE WHEN pk.column_name IS NOT NULL THEN true ELSE false END as is_primary_key,
                c.column_default
            FROM information_schema.columns c
            LEFT JOIN (
                SELECT kcu.column_name
                FROM information_schema.table_constraints tc
                JOIN information_schema.key_column_usage kcu
                    ON tc.constraint_name = kcu.constraint_name
                    AND tc.table_schema = kcu.table_schema
                WHERE tc.constraint_type = 'PRIMARY KEY'
                    AND tc.table_schema = $1
                    AND tc.table_name = $2
            ) pk ON c.column_name = pk.column_name
            WHERE c.table_schema = $1 AND c.table_name = $2
            ORDER BY c.ordinal_position",
            &[&schema, &table],
        )
        .await
        .map_err(|e| e.to_string())?;

    let columns = rows
        .iter()
        .map(|r| {
            ColumnInfo {
                name: r.try_get::<_, String>(0).unwrap_or_default(),
                data_type: r.try_get::<_, String>(1).unwrap_or_default(),
                is_nullable: r.try_get::<_, String>(2).unwrap_or_default() == "YES",
                is_primary_key: r.try_get::<_, bool>(3).unwrap_or(false),
                default_value: r.try_get::<_, Option<String>>(4).unwrap_or(None),
            }
        })
        .collect();

    Ok(columns)
}

pub async fn execute_query(
    client: &Client,
    sql: &str,
) -> Result<(Vec<ColumnDef>, Vec<Vec<String>>, String), String> {
    let start = std::time::Instant::now();
    let rows = client.query(sql, &[]).await.map_err(|e| e.to_string())?;
    let elapsed = start.elapsed();

    let columns: Vec<ColumnDef> = match rows.first() {
        Some(row) => row
            .columns()
            .iter()
            .map(|c| ColumnDef {
                name: c.name().to_string(),
            })
            .collect(),
        None => Vec::new(),
    };

    let data: Vec<Vec<String>> = rows
        .iter()
        .map(|row| {
            (0..columns.len())
                .map(|i| pg_value_to_string(row, i))
                .collect()
        })
        .collect();

    let rows_count = data.len();
    let cols_count = columns.len();
    let status = format!(
        "查询完成: {} 行, {} 列 ({}.{:03} 秒)",
        rows_count,
        cols_count,
        elapsed.as_secs(),
        elapsed.subsec_millis()
    );

    Ok((columns, data, status))
}
