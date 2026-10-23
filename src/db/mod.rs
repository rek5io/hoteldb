use sqlx::postgres::PgPool;

pub async fn wipe(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(
        r#"
        DROP SCHEMA public CASCADE;
        CREATE SCHEMA public;
        "#,
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn define(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(include_str!("define.sql"))
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn seed(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(include_str!("seed.sql"))
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn dump(pool: &PgPool) -> Result<serde_json::Value, sqlx::Error> {
    let mut result = serde_json::Map::new();

    let tables: Vec<String> = sqlx::query_scalar(
        r#"
        SELECT tablename FROM pg_tables
        WHERE schemaname = 'public'
        "#,
    )
    .fetch_all(pool)
    .await?;

    for table in tables {
        let query = format!(
            r#"
            SELECT COALESCE(jsonb_agg(to_jsonb(t)), '[]'::jsonb) FROM public."{}" AS t
            "#,
            table.replace('"', "\"\"")
        );

        let value: serde_json::Value = sqlx::query_scalar(sqlx::AssertSqlSafe(query))
            .fetch_one(pool)
            .await?;

        result.insert(table, value);
    }

    Ok(serde_json::Value::Object(result))
}
