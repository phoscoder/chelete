//! Reading an import file into rows of named cells, whatever its format.
//!
//! CSV files are read as-is. JSON is turned into the same shape so the rest of
//! the import (column mapping, preview, duplicate detection, saved mappings)
//! works unchanged:
//!
//! - an array of objects, one per transaction;
//! - an object holding such an array (`transactions`, `data`, `items`, ...);
//! - JSON Lines: one object per line;
//! - Chelete's own JSON export, with account and category ids resolved to names
//!   and amounts converted from cents.
//!
//! Nested objects are flattened into dotted columns (`amount.value`).
use serde_json::{Map, Value};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FileFormat {
    Csv,
    Json,
}

impl FileFormat {
    pub fn label(self) -> &'static str {
        match self {
            FileFormat::Csv => "CSV",
            FileFormat::Json => "JSON",
        }
    }
}

/// A file's records as named columns.
#[derive(Debug, Clone)]
pub struct Table {
    pub format: FileFormat,
    pub headers: Vec<String>,
    pub records: Vec<Vec<String>>,
}

impl Table {
    /// The number a person would use for record `index` (0-based): the line
    /// in a CSV (after the header), the position in a JSON list.
    pub fn row_number(&self, index: usize) -> usize {
        match self.format {
            FileFormat::Csv => index + 2,
            FileFormat::Json => index + 1,
        }
    }
}

/// Keys a JSON wrapper object commonly keeps its list of records under,
/// in order of preference.
const LIST_KEYS: [&str; 8] = ["transactions", "data", "items", "records", "entries", "results", "rows", "operations"];

pub fn read_table(path: &str) -> Result<Table, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Could not read {}: {e}", file_name(path)))?;
    let text = String::from_utf8_lossy(&bytes);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    match detect_format(path, text) {
        FileFormat::Csv => read_csv(text),
        FileFormat::Json => read_json(text),
    }
}

fn file_name(path: &str) -> String {
    Path::new(path).file_name().map_or_else(|| path.to_string(), |n| n.to_string_lossy().into_owned())
}

/// By extension, or for an unknown extension by whether the text starts like JSON.
pub fn detect_format(path: &str, text: &str) -> FileFormat {
    let ext = Path::new(path).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase);
    match ext.as_deref() {
        Some("json" | "jsonl" | "ndjson") => FileFormat::Json,
        Some("csv" | "tsv" | "txt") => FileFormat::Csv,
        _ if matches!(text.trim_start().chars().next(), Some('[' | '{')) => FileFormat::Json,
        _ => FileFormat::Csv,
    }
}

fn read_csv(text: &str) -> Result<Table, String> {
    let mut reader = csv::Reader::from_reader(text.as_bytes());
    let headers: Vec<String> = reader.headers().map_err(|e| e.to_string())?.iter().map(str::to_string).collect();
    let records = reader
        .records()
        .map(|r| r.map(|r| r.iter().map(str::to_string).collect()).map_err(|e| e.to_string()))
        .collect::<Result<_, _>>()?;
    Ok(Table { format: FileFormat::Csv, headers, records })
}

fn read_json(text: &str) -> Result<Table, String> {
    let objects = match serde_json::from_str::<Value>(text) {
        Ok(value) => records_in(value)?,
        Err(whole) => json_lines(text).map_err(|_| format!("This file is not valid JSON: {whole}."))?,
    };
    table_from_objects(objects)
}

/// One JSON object per non-blank line.
fn json_lines(text: &str) -> Result<Vec<Map<String, Value>>, ()> {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if lines.len() < 2 {
        return Err(());
    }
    lines
        .into_iter()
        .map(|line| match serde_json::from_str(line) {
            Ok(Value::Object(map)) => Ok(map),
            _ => Err(()),
        })
        .collect()
}

const NO_LIST: &str = "This JSON has no list of transactions. Expected an array of objects, \
     or an object with a \"transactions\" array.";

fn records_in(value: Value) -> Result<Vec<Map<String, Value>>, String> {
    match value {
        Value::Array(items) => objects(items),
        Value::Object(mut map) => {
            if is_chelete_export(&map) {
                return Ok(chelete_export_records(&map));
            }
            if let Some(key) = LIST_KEYS.iter().find(|k| matches!(map.get(**k), Some(Value::Array(_)))) {
                let Some(Value::Array(items)) = map.remove(*key) else { unreachable!() };
                return objects(items);
            }
            // Otherwise the one list of objects in the wrapper, if there is exactly one.
            let mut lists = map.into_iter().filter_map(|(_, v)| match v {
                Value::Array(items) if items.first().is_some_and(Value::is_object) => Some(items),
                _ => None,
            });
            match (lists.next(), lists.next()) {
                (Some(items), None) => objects(items),
                _ => Err(NO_LIST.to_string()),
            }
        }
        _ => Err(NO_LIST.to_string()),
    }
}

fn objects(items: Vec<Value>) -> Result<Vec<Map<String, Value>>, String> {
    items
        .into_iter()
        .enumerate()
        .map(|(i, item)| match item {
            Value::Object(map) => Ok(map),
            other => Err(format!(
                "Item {} in the list is {}, not an object with transaction fields.",
                i + 1,
                kind(&other)
            )),
        })
        .collect()
}

fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "true/false",
        Value::Number(_) => "a number",
        Value::String(_) => "text",
        Value::Array(_) => "a list",
        Value::Object(_) => "an object",
    }
}

fn table_from_objects(objects: Vec<Map<String, Value>>) -> Result<Table, String> {
    if objects.is_empty() {
        return Err("The JSON list is empty: there are no transactions to import.".into());
    }
    let flat: Vec<Vec<(String, String)>> = objects
        .into_iter()
        .map(|map| {
            let mut cells = Vec::new();
            flatten("", Value::Object(map), &mut cells);
            cells
        })
        .collect();
    // Columns in the order they are first seen.
    let mut headers: Vec<String> = Vec::new();
    for (key, _) in flat.iter().flatten() {
        if !headers.contains(key) {
            headers.push(key.clone());
        }
    }
    let records = flat
        .into_iter()
        .map(|cells| {
            headers
                .iter()
                .map(|h| cells.iter().find(|(k, _)| k == h).map(|(_, v)| v.clone()).unwrap_or_default())
                .collect()
        })
        .collect();
    Ok(Table { format: FileFormat::Json, headers, records })
}

fn flatten(prefix: &str, value: Value, out: &mut Vec<(String, String)>) {
    match value {
        Value::Object(map) => {
            for (key, value) in map {
                let key = if prefix.is_empty() { key } else { format!("{prefix}.{key}") };
                flatten(&key, value, out);
            }
        }
        Value::Null => out.push((prefix.to_string(), String::new())),
        Value::String(s) => out.push((prefix.to_string(), s)),
        Value::Number(n) => out.push((prefix.to_string(), n.to_string())),
        Value::Bool(b) => out.push((prefix.to_string(), b.to_string())),
        // A list of plain values (tags, say) reads best as one comma-separated cell.
        Value::Array(items) => {
            let text: Vec<String> = items
                .into_iter()
                .map(|v| match v {
                    Value::String(s) => s,
                    other => other.to_string(),
                })
                .collect();
            out.push((prefix.to_string(), text.join(", ")));
        }
    }
}

fn is_chelete_export(map: &Map<String, Value>) -> bool {
    ["transactions", "accounts", "categories"].iter().all(|k| map.get(*k).is_some_and(Value::is_array))
}

/// Chelete's export stores ids and cents; the importer matches names and reads decimal amounts.
fn chelete_export_records(map: &Map<String, Value>) -> Vec<Map<String, Value>> {
    let names = |key: &str| -> std::collections::HashMap<String, String> {
        map.get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|v| Some((v.get("id")?.as_str()?.to_string(), v.get("name")?.as_str()?.to_string())))
            .collect()
    };
    let accounts = names("accounts");
    let categories = names("categories");
    let text = |t: &Value, key: &str| t.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
    map.get("transactions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|t| {
            let cents = t.get("amount").and_then(Value::as_i64).unwrap_or_default();
            let account = text(t, "account_id");
            let category = text(t, "category_id");
            let mut row = Map::new();
            row.insert("Date".into(), text(t, "transaction_date").into());
            row.insert("Description".into(), text(t, "description").into());
            row.insert("Merchant".into(), text(t, "merchant").into());
            row.insert("Type".into(), text(t, "transaction_type").into());
            row.insert("Amount".into(), format!("{:.2}", cents as f64 / 100.0).into());
            row.insert("Currency".into(), text(t, "currency").into());
            row.insert("Account".into(), accounts.get(&account).cloned().unwrap_or(account).into());
            row.insert("Category".into(), categories.get(&category).cloned().unwrap_or(category).into());
            row.insert("Notes".into(), text(t, "notes").into());
            row
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json(text: &str) -> Table {
        read_json(text).unwrap()
    }

    fn cell<'a>(t: &'a Table, row: usize, header: &str) -> &'a str {
        let col = t.headers.iter().position(|h| h == header).unwrap_or_else(|| panic!("no column {header}: {:?}", t.headers));
        &t.records[row][col]
    }

    #[test]
    fn detects_json_by_extension_or_content() {
        assert_eq!(detect_format("a.json", ""), FileFormat::Json);
        assert_eq!(detect_format("a.JSONL", ""), FileFormat::Json);
        assert_eq!(detect_format("a.csv", "[1]"), FileFormat::Csv);
        assert_eq!(detect_format("export", "  [{\"a\":1}]"), FileFormat::Json);
        assert_eq!(detect_format("export", "Date,Amount"), FileFormat::Csv);
    }

    #[test]
    fn reads_an_array_of_objects_with_columns_in_first_seen_order() {
        let t = json(r#"[{"date":"2026-03-01","amount":-12.5,"payee":"Cafe"},{"date":"2026-03-02","amount":40,"notes":"refund"}]"#);
        assert_eq!(t.format, FileFormat::Json);
        assert_eq!(t.headers, ["date", "amount", "payee", "notes"]);
        assert_eq!(cell(&t, 0, "amount"), "-12.5");
        assert_eq!(cell(&t, 1, "payee"), "", "missing keys are blank");
        assert_eq!(cell(&t, 1, "notes"), "refund");
        assert_eq!(t.row_number(0), 1);
    }

    #[test]
    fn finds_the_list_inside_a_wrapper_object() {
        let t = json(r#"{"account":"x","data":[{"date":"2026-01-01"}]}"#);
        assert_eq!(cell(&t, 0, "date"), "2026-01-01");
        let t = json(r#"{"meta":{"page":1},"booked":[{"date":"2026-01-02"}]}"#);
        assert_eq!(cell(&t, 0, "date"), "2026-01-02", "the only list of objects");
    }

    #[test]
    fn flattens_nested_objects_and_lists() {
        let t = json(r#"[{"amount":{"value":"9.99","currency":"EUR"},"tags":["food","work"],"cleared":true,"memo":null}]"#);
        assert_eq!(cell(&t, 0, "amount.value"), "9.99");
        assert_eq!(cell(&t, 0, "amount.currency"), "EUR");
        assert_eq!(cell(&t, 0, "tags"), "food, work");
        assert_eq!(cell(&t, 0, "cleared"), "true");
        assert_eq!(cell(&t, 0, "memo"), "");
    }

    #[test]
    fn reads_json_lines() {
        let t = json("{\"date\":\"2026-01-01\"}\n\n{\"date\":\"2026-01-02\"}\n");
        assert_eq!(t.records.len(), 2);
        assert_eq!(cell(&t, 1, "date"), "2026-01-02");
    }

    #[test]
    fn explains_what_is_wrong_with_unusable_json() {
        assert!(read_json("{not json").unwrap_err().contains("not valid JSON"));
        assert!(read_json(r#"{"a":1}"#).unwrap_err().contains("no list of transactions"));
        assert!(read_json("[1,2]").unwrap_err().contains("Item 1"));
        assert!(read_json("[]").unwrap_err().contains("empty"));
    }

    #[test]
    fn resolves_ids_and_cents_in_a_chelete_export() {
        let t = json(
            r#"{"accounts":[{"id":"a1","name":"Wallet"}],"categories":[{"id":"c1","name":"Food"}],"subscriptions":[],
                "transactions":[{"id":"t","account_id":"a1","category_id":"c1","transaction_type":"expense","amount":-1205,
                "currency":"USD","description":"Lunch","merchant":null,"notes":null,"transaction_date":"2026-03-04"}]}"#,
        );
        assert_eq!(cell(&t, 0, "Account"), "Wallet");
        assert_eq!(cell(&t, 0, "Category"), "Food");
        assert_eq!(cell(&t, 0, "Amount"), "-12.05");
        assert_eq!(cell(&t, 0, "Date"), "2026-03-04");
    }
}
