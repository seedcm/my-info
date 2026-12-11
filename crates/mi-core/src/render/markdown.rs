//! Markdown output suitable for reports and issue comments.

use super::view::View;

pub fn render(view: &View) -> String {
    let mut output = String::new();
    if !view.quiet {
        output.push_str(&format!("# {}\n\n", view.title));
        for line in &view.subtitle {
            output.push_str(&format!("_{line}_  \n"));
        }
        if view.lock {
            output.push_str("**🔒 LOCKED / 已锁定**  \n");
        }
        output.push('\n');
    }

    for section in &view.sections {
        if !section.title.is_empty() {
            output.push_str(&format!("## {}\n\n", section.title));
        }
        for (label, value) in &section.fields {
            output.push_str(&format!("- **{label}**: {}\n", escape(value)));
        }
        if !section.fields.is_empty() {
            output.push('\n');
        }
        for table in &section.tables {
            if let Some(title) = &table.title {
                output.push_str(&format!("**{title}**\n\n"));
            }
            if table.rows.is_empty() {
                continue;
            }
            output.push_str(&format!(
                "| {} |\n",
                table
                    .columns
                    .iter()
                    .map(|column| escape(column))
                    .collect::<Vec<_>>()
                    .join(" | ")
            ));
            output.push_str(&format!(
                "|{}|\n",
                vec!["---"; table.columns.len()].join("|")
            ));
            for row in &table.rows {
                let cells: Vec<String> = (0..table.columns.len())
                    .map(|index| escape(row.get(index).map(String::as_str).unwrap_or("")))
                    .collect();
                output.push_str(&format!("| {} |\n", cells.join(" | ")));
            }
            output.push('\n');
        }
        for message in &section.messages {
            output.push_str(&format!("> {}\n\n", escape(message)));
        }
    }

    if !view.notes.is_empty() {
        output.push_str(&format!("## {}\n\n", view.language.label("Notes")));
        for note in &view.notes {
            output.push_str(&format!("- {}\n", escape(note)));
        }
    }
    output
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('|', "\\|")
        .replace('\n', " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_markdown_and_html_metacharacters() {
        assert_eq!(escape("a & <b> | c"), "a &amp; &lt;b&gt; \\| c");
    }
}
