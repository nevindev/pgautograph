use std::collections::{BTreeMap, HashSet};

pub type Row = (String, String, String, String, String);

pub type OuterMap = BTreeMap<String, InnerMap>;
pub type InnerMap = BTreeMap<(String, String), Vec<(String, String)>>;

pub struct GraphRow<'a> {
    source_table: &'a str,
    source_pk: &'a str,
    source_columns: &'a str,
    target_table: &'a str,
    target_column: &'a str,
}

impl<'a> From<&'a Row> for GraphRow<'a> {
    fn from(row: &'a Row) -> Self {
        GraphRow {
            source_table: &row.0,
            source_pk: &row.1,
            source_columns: &row.2,
            target_table: &row.3,
            target_column: &row.4,
        }
    }
}

// impl From<&Row> for GraphRow<'_>{
//     fn from(row: &Row) -> Self {
//         GraphRow {
// source_table: &row.0,
// source_pk: &row.1,
// source_columns: &row.2,
// target_table: &row.3,
// target_column: &row.4,
//         }
//     }
// }

pub fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first_char) => first_char.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

pub fn singularize(word: &str) -> String {
    if let Some(trimmed) = word.strip_suffix("ies") {
        format!("{}y", trimmed)
    } else if let Some(trimmed) = word.strip_suffix("s") {
        trimmed.to_string()
    } else {
        word.to_string()
    }
}

pub fn process_rows(rows: &Vec<Row>) -> OuterMap {
    let mut nested_map: OuterMap = BTreeMap::new();

    for row in rows {
        let gr = GraphRow::from(row);
        add_entry(
            &mut nested_map,
            gr.source_table.to_string(),
            (gr.target_table.to_string(), gr.target_column.to_string()),
            (gr.source_pk.to_string(), gr.source_columns.to_string()),
        )
    }

    nested_map
}

fn add_entry(
    map: &mut OuterMap,
    outerkey: String,
    inner_key: (String, String),
    entry: (String, String),
) {
    let inner_map = map.entry(outerkey).or_insert_with(BTreeMap::new);
    let entries = inner_map.entry(inner_key).or_insert_with(Vec::new);
    entries.push(entry);
}

pub fn join_strings(set: HashSet<String>, join_char: String) -> String {
    set.iter().fold(String::new(), |mut acc, s| {
        if !acc.is_empty() {
            acc.push_str(&join_char);
        }
        acc.push_str(s);
        acc
    })
}
