//! Tidy CSV output: one row per flattened value.

use super::view::View;

pub fn render(view: &View) -> String {
    let mut rows = vec!["section,table,item,column,value".to_string()];
    for section in &view.sections {
        for (label, value) in &section.fields {
            rows.push(record(&[section.key.as_str(), "fields", "", label, value]));
        }
        for table in &section.tables {
            let table_name = table.title.as_deref().unwrap_or("table");
            for row in &table.rows {
                let item = row.first().map(String::as_str).unwrap_or("");
                if table.columns.len() <= 1 {
                    rows.push(record(&[
                        section.key.as_str(),
                        table_name,
                        item,
                        "value",
                        item,
                    ]));
                    continue;
                }
                for (index, column) in table.columns.iter().enumerate().skip(1) {
                    let value = row.get(index).map(String::as_str).unwrap_or("");
                    rows.push(record(&[
                        section.key.as_str(),
                        table_name,
                        item,
                        column,
                        value,
                    ]));
                }
            }
        }
        for message in &section.messages {
            rows.push(record(&[section.key.as_str(), "message", "", "", message]));
        }
    }
    for note in &view.notes {
        rows.push(record(&["report", "note", "", "", note]));
    }
    let mut output = rows.join("\n");
    output.push('\n');
    output
}

fn record(fields: &[&str]) -> String {
    fields
        .iter()
        .map(|field| escape(field))
        .collect::<Vec<_>>()
        .join(",")
}

fn escape(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') || value.contains('\r') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}
