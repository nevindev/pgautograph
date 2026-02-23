use std::collections::{HashSet};

mod utils;

fn vertex_table(source_table: &String, _properties: Vec<Option<String>>) -> String {
    let source_table_cap = utils::capitalize(source_table);
    let source_table_cap_singular = utils::singularize(&source_table_cap);

    format!(
        "{source_table_cap} LABEL {source_table_cap_singular} NO PROPERTIES"
    )
}

fn directed_edge_table(
    source_table: &String, 
    target_table: &String,
    entry: (String, String),
) -> String {
    let (_source_column, source_pk) = entry;
    let source_table_cap = utils::capitalize(source_table);
    let source_table_cap_singular = utils::singularize(&source_table_cap);
    let target_table_cap = utils::capitalize(target_table);

    format!(
        "{source_table_cap} AS {target_table_cap}{source_table_cap_singular}
        \t\tSOURCE KEY ( {source_pk} ) REFERENCES {source_table} ( {source_pk} )
        \t\tDESTINATION {target_table_cap} NO PROPERTIES\n"
    )
}

fn undirected_edge_table(
    source_table: &String,
    target_table: &String,
    target_column: &String,
    source_entry: (String, String),
    dest_entry: (String, String),
) -> String {
    let (source_column, _source_pk) = source_entry;
    let (dest_column, _dest_pk) = dest_entry;
    let source_table_cap = utils::capitalize(source_table);
    let source_table_cap_singular = utils::singularize(&source_table_cap);
    let target_table_cap = utils::capitalize(target_table);
    format!(
        "{source_table_cap} AS {target_table_cap}{source_table_cap_singular}
        \t\tSOURCE KEY ( {source_column} ) REFERENCES {target_table} ( {target_column} )
        \t\tDESTINATION KEY ( {dest_column} ) REFERENCES {target_table} ( {target_column} )
        \t\tLABEL between NO PROPERTIES\n"
    )
}

fn create_vertex_table_queries(map: &utils::OuterMap) -> HashSet<String> {
    let mut vertex_table_queries: HashSet<String> = HashSet::new();

    for (source_table, _values) in map.iter() {
        vertex_table_queries.insert(vertex_table(source_table, vec![None]));
    }

    vertex_table_queries
}

fn create_edge_table_queries(map: &utils::OuterMap) -> HashSet<String> {
    let mut edge_table_queries: HashSet<String> = HashSet::new();

    for (source_table, values) in map.iter() {
        for ((target_table, target_column), entries) in values {
            match entries.len() {
                1 => edge_table_queries.insert(directed_edge_table(source_table, target_table, entries[0].clone())),
                2 => edge_table_queries.insert(undirected_edge_table(source_table, target_table, target_column, entries[0].clone(), entries[1].clone())),
                _ => false,
            };
        }
    }

    edge_table_queries
}

pub fn create_property_graph_query(rows: &Vec<utils::Row>) -> String {
    let map = utils::process_rows(rows);
    let vertex_table_queries = create_vertex_table_queries(&map);
    let edge_table_queries = create_edge_table_queries(&map);
    let vertex_tables: String = utils::join_strings(vertex_table_queries, "\n\t\t".to_string());
    let edge_tables: String = utils::join_strings(edge_table_queries, "\n\t\t".to_string());
    format!(
        "
        CREATE PROPERTY GRAPH graph
            VERTEX TABLES (
            \t{vertex_tables}
            )

            EDGE TABLES (
            \t{edge_tables}
            );
        "
    )
}