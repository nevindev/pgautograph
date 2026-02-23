use pgrx::prelude::*;
use pgrx::spi::SpiResult;
// use pgrx::PgBuiltInOids;
// use pgrx::datum::DatumWithOid;
mod queries;

::pgrx::pg_module_magic!(name, version);

#[pg_extern]
fn list_foreign_keys() -> TableIterator<
    'static,
    (
        name!(source_table, String),
        name!(source_pk, String),
        name!(source_columns, String),
        name!(target_table, String),
        name!(target_column, String),
    ),
> {
    let sql = r#"
SELECT
    rel.relname::text AS source_table,
    (SELECT string_agg(a.attname, ', ')
    FROM pg_index i
    JOIN pg_attribute a ON a.attrelid = i.indrelid AND a.attnum = ANY(i.indkey)
    WHERE i.indrelid = rel.oid AND i.indisprimary) AS source_pk,
    att.attname::text AS source_columns,
    confrel.relname::text AS target_table,
    af.attname::text AS target_column
FROM pg_constraint AS con
JOIN pg_class AS rel ON rel.oid = con.conrelid
JOIN pg_namespace AS ns ON ns.oid = rel.relnamespace
JOIN pg_attribute AS att ON att.attrelid = rel.oid AND att.attnum = ANY(con.conkey)
JOIN pg_class AS confrel ON confrel.oid = con.confrelid
JOIN pg_attribute AS af ON af.attrelid = confrel.oid AND af.attnum = ANY(con.confkey)
WHERE con.contype = 'f' AND ns.nspname = 'public'
ORDER BY source_table, source_columns;
    "#;

    let rows = Spi::connect(|client| {
        client
            .select(sql, None, &[])?
            .map(
                |row| -> SpiResult<(String, String, String, String, String)> {
                    let source_table: Option<String> = row["source_table"].value()?;
                    let source_pk: Option<String> = row["source_pk"].value()?;
                    let source_columns: Option<String> = row["source_columns"].value()?;
                    let target_table: Option<String> = row["target_table"].value()?;
                    let target_column: Option<String> = row["target_column"].value()?;

                    Ok((
                        source_table.expect("null"),
                        source_pk.expect("null"),
                        source_columns.expect("null"),
                        target_table.expect("null"),
                        target_column.expect("null"),
                    ))
                },
            )
            .collect::<SpiResult<Vec<_>>>()
    })
    .expect("SPI failed");

    info!("{}", queries::create_property_graph_query(&rows));

    TableIterator::new(rows.into_iter())
}

#[pg_extern]
fn hello_pgautograph() -> &'static str {
    "Hello, pgautograph!"
}

#[cfg(any(test, feature = "pg_test"))]
#[pg_schema]
mod tests {
    use pgrx::prelude::*;

    #[pg_test]
    fn test_hello_pgautograph() {
        assert_eq!("Hello, pgautograph", crate::hello_pgautograph());
    }
}

/// This module is required by `cargo pgrx test` invocations.
/// It must be visible at the root of your extension crate.
#[cfg(test)]
pub mod pg_test {
    pub fn setup(_options: Vec<&str>) {
        // perform one-off initialization when the pg_test framework starts
    }

    #[must_use]
    pub fn postgresql_conf_options() -> Vec<&'static str> {
        // return any postgresql.conf settings that are required for your tests
        vec![]
    }
}
