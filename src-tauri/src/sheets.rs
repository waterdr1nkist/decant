//! Spreadsheets and tabular data.

use crate::docs;
use crate::proc::{ext, stem, Ctx, Res, Staging};
use calamine::{Data, Reader};
use serde_json::{Map, Number, Value};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum Cell { Empty, Num(f64), Bool(bool), Text(String) }

impl Cell {
    fn show(&self) -> String {
        match self {
            Cell::Empty => String::new(),
            // Shortest form that reads back to the same number: 3 rather than 3.0.
            Cell::Num(n) => n.to_string(),
            Cell::Bool(b) => if *b { "TRUE" } else { "FALSE" }.into(),
            Cell::Text(t) => t.clone(),
        }
    }
    fn json(&self) -> Value {
        match self {
            Cell::Empty => Value::Null,
            Cell::Num(n) if n.fract() == 0.0 && n.abs() < 9e15 => Value::from(*n as i64),
            Cell::Num(n) => Number::from_f64(*n).map_or(Value::Null, Value::Number),
            Cell::Bool(b) => Value::Bool(*b),
            Cell::Text(t) => Value::String(t.clone()),
        }
    }
}

type Rows = Vec<Vec<Cell>>;

fn text_file(path: &Path) -> Res<String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    Ok(match bytes.as_slice() {
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        [0xFF, 0xFE, rest @ ..] => String::from_utf16_lossy(&rest.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()),
        [0xFE, 0xFF, rest @ ..] => String::from_utf16_lossy(&rest.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect::<Vec<_>>()),
        // Not UTF-8: older Excel exports, where each byte is one Western European character.
        b => std::str::from_utf8(b).map(Into::into).unwrap_or_else(|_| b.iter().map(|&c| c as char).collect()),
    })
}

/// Turns CSV text into a number only when nothing would be lost: ZIP codes, phone numbers
/// and long IDs stay text.
fn guess(s: &str) -> Cell {
    let digits = s.trim_start_matches('-');
    let plain = !digits.is_empty()
        && digits.chars().all(|c| c.is_ascii_digit() || c == '.')
        && digits.chars().filter(char::is_ascii_digit).count() <= 15
        && !(digits.len() > 1 && digits.starts_with('0') && !digits.starts_with("0."));
    match s {
        "" => Cell::Empty,
        _ if plain => s.parse().map_or(Cell::Text(s.into()), Cell::Num),
        _ => Cell::Text(s.into()),
    }
}

/// What stands between the columns, going by the first row. What's inside quotes is part of a name, and so is a line break there.
fn between(text: &str) -> u8 {
    let mut quoted = false;
    let first: Vec<u8> = text.bytes().take_while(|b| { quoted ^= *b == b'"'; quoted || *b != b'\n' }).scan(false, |inside, b| { *inside ^= b == b'"'; Some(if *inside { b' ' } else { b }) }).collect();
    *[b',', b';', b'\t', b'|'].iter().rev().max_by_key(|s| first.iter().filter(|b| b == s).count()).unwrap()
}

fn read(src: &Path) -> Res<Vec<(String, Rows)>> {
    let e = ext(src);
    match e.as_str() {
        "csv" | "tsv" => {
            let text = text_file(src)?;
            let sep = if e == "tsv" { b'\t' } else {
                between(&text)
            };
            let mut rows = vec![];
            for r in csv::ReaderBuilder::new().has_headers(false).flexible(true).delimiter(sep).from_reader(text.as_bytes()).records() {
                rows.push(r.map_err(|e| format!("Couldn't read this table: {e}"))?.iter().map(guess).collect());
            }
            Ok(vec![(stem(src), rows)])
        }
        "json" => from_json(&serde_json::from_str(&text_file(src)?).map_err(|e| format!("This isn't valid JSON: {e}"))?, &stem(src)),
        _ => {
            let bad = |e: calamine::Error| format!("Couldn't open this spreadsheet: {e}");
            let mut book = calamine::open_workbook_auto(src).map_err(bad)?;
            let mut out = vec![];
            for name in book.sheet_names().to_vec() {
                let Ok(range) = book.worksheet_range(&name) else { continue }; // chart sheets hold no cells
                let rows: Rows = range.rows().map(|r| r.iter().map(cell).collect()).collect();
                if !rows.is_empty() { out.push((name, rows)); }
            }
            if out.is_empty() { return Err("This spreadsheet is empty.".into()); }
            Ok(out)
        }
    }
}

fn cell(d: &Data) -> Cell {
    match d {
        Data::Empty => Cell::Empty,
        Data::Int(i) => Cell::Num(*i as f64),
        Data::Float(f) => Cell::Num(*f),
        Data::Bool(b) => Cell::Bool(*b),
        Data::DateTime(t) if !t.is_duration() => {
            let (y, mo, d, h, mi, s, _) = t.to_ymd_hms_milli();
            let date = format!("{y:04}-{mo:02}-{d:02}");
            Cell::Text(if (h, mi, s) == (0, 0, 0) { date } else { format!("{date} {h:02}:{mi:02}:{s:02}") })
        }
        other => Cell::Text(other.to_string()),
    }
}

fn from_json(v: &Value, name: &str) -> Res<Vec<(String, Rows)>> {
    let to_cell = |v: &Value| match v {
        Value::Null => Cell::Empty,
        Value::Bool(b) => Cell::Bool(*b),
        Value::Number(n) => n.as_f64().map_or(Cell::Empty, Cell::Num),
        Value::String(s) => Cell::Text(s.clone()),
        nested => Cell::Text(nested.to_string()),
    };
    let table = |items: &[Value]| -> Rows {
        if items.iter().all(Value::is_array) {
            return items.iter().map(|r| r.as_array().unwrap().iter().map(to_cell).collect()).collect();
        }
        let mut heads: Vec<&String> = vec![];
        for key in items.iter().filter_map(Value::as_object).flat_map(Map::keys) {
            if !heads.contains(&key) { heads.push(key); }
        }
        if heads.is_empty() { return items.iter().map(|v| vec![to_cell(v)]).collect(); }
        let mut rows = vec![heads.iter().map(|h| Cell::Text(h.to_string())).collect()];
        rows.extend(items.iter().map(|i| heads.iter().map(|h| to_cell(&i[h.as_str()])).collect::<Vec<_>>()));
        rows
    };
    match v {
        Value::Array(a) if !a.is_empty() => Ok(vec![(name.into(), table(a))]),
        // An object whose values are all lists is a workbook: one sheet per key.
        Value::Object(o) if !o.is_empty() && o.values().all(Value::is_array) => Ok(o.iter().map(|(k, a)| (k.clone(), table(a.as_array().unwrap()))).collect()),
        Value::Object(o) if !o.is_empty() => Ok(vec![(name.into(), table(std::slice::from_ref(v)))]),
        _ => Err("This JSON has no rows to put in a table.".into()),
    }
}

fn records(rows: &Rows) -> Value {
    let Some((head, body)) = rows.split_first() else { return Value::Array(vec![]) };
    let mut names: Vec<String> = vec![];
    for (i, h) in head.iter().enumerate() {
        let mut n = h.show();
        if n.is_empty() { n = format!("column{}", i + 1); }
        while names.contains(&n) { n.push('_'); }
        names.push(n);
    }
    body.iter().map(|r| Value::Object(names.iter().enumerate().map(|(i, n)| (n.clone(), r.get(i).unwrap_or(&Cell::Empty).json())).collect())).collect()
}

fn to_html(sheets: &[(String, Rows)]) -> String {
    let mut body = String::new();
    for (name, rows) in sheets {
        if sheets.len() > 1 { body += &format!("<h2>{}</h2>", docs::escape(name)); }
        body += "<table>";
        for (i, row) in rows.iter().enumerate() {
            let tag = if i == 0 { "th" } else { "td" };
            body += "<tr>";
            for c in row {
                let class = if matches!(c, Cell::Num(_)) { " class=n" } else { "" };
                body += &format!("<{tag}{class}>{}</{tag}>", docs::escape(&c.show()));
            }
            body += "</tr>";
        }
        body += "</table>";
    }
    body
}

pub fn convert(src: &Path, target: &str, st: &Staging, ctx: &Ctx) -> Res<Vec<PathBuf>> {
    ctx.progress(None, "Reading table");
    let sheets = read(src)?;
    ctx.check()?;
    ctx.progress(None, "Writing table");
    let name = stem(src);
    let out = st.path(format!("{name}.{target}"));
    let io = |e: std::io::Error| e.to_string();
    match target {
        "xlsx" => {
            let err = |e: rust_xlsxwriter::XlsxError| format!("Couldn't write the spreadsheet: {e}");
            let mut book = rust_xlsxwriter::Workbook::new();
            let bold = rust_xlsxwriter::Format::new().set_bold();
            for (i, (title, rows)) in sheets.iter().enumerate() {
                let ws = book.add_worksheet();
                let safe: String = title.chars().filter(|c| !r"[]:*?/\".contains(*c)).take(31).collect();
                if ws.set_name(&safe).is_err() { ws.set_name(format!("Sheet{}", i + 1)).map_err(err)?; }
                for (r, row) in rows.iter().enumerate() {
                    for (c, v) in row.iter().enumerate() {
                        let (r32, c16) = (r as u32, u16::try_from(c).map_err(|_| "This table has too many columns for Excel.")?);
                        match v {
                            Cell::Empty => continue,
                            Cell::Num(n) => ws.write_number(r32, c16, *n),
                            Cell::Bool(b) => ws.write_boolean(r32, c16, *b),
                            Cell::Text(t) if r == 0 => ws.write_string_with_format(r32, c16, t, &bold),
                            Cell::Text(t) => ws.write_string(r32, c16, t),
                        }.map_err(err)?;
                    }
                }
                ws.autofit();
            }
            book.save(&out).map_err(err)?;
        }
        "csv" | "tsv" => {
            let mut made = vec![];
            for (title, rows) in &sheets {
                let clean: String = title.chars().map(|c| if r#"<>:"/\|?*"#.contains(c) { '_' } else { c }).collect();
                let path = if sheets.len() == 1 { out.clone() } else { st.path(format!("{name} - {clean}.{target}")) };
                let mut w = csv::WriterBuilder::new().flexible(true).delimiter(if target == "tsv" { b'\t' } else { b',' }).from_writer(vec![]);
                for r in rows { w.write_record(r.iter().map(Cell::show)).map_err(|e| e.to_string())?; }
                let mut bytes = w.into_inner().map_err(|e| e.to_string())?;
                // Without this mark Excel misreads accented letters.
                if !bytes.is_ascii() { bytes.splice(0..0, [0xEF, 0xBB, 0xBF]); }
                std::fs::write(&path, bytes).map_err(io)?;
                made.push(path);
            }
            return Ok(made);
        }
        "json" => {
            let v = if sheets.len() == 1 { records(&sheets[0].1) } else { Value::Object(sheets.iter().map(|(n, r)| (n.clone(), records(r))).collect()) };
            std::fs::write(&out, serde_json::to_string_pretty(&v).unwrap()).map_err(io)?;
        }
        "html" => std::fs::write(&out, docs::page(&name, &to_html(&sheets))).map_err(io)?,
        "pdf" => docs::print(&docs::page(&name, &to_html(&sheets)), &out, st, ctx)?,
        _ => return Err(format!("Can't convert a spreadsheet to {}.", target.to_uppercase())),
    }
    Ok(vec![out])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_from_other_programs_are_understood() {
        assert_eq!(between("\"Name, first\";\"Name, last\";Age\n1,2,3,4,5"), b';');
        assert_eq!(between("\"Two\nlines, a, b\"\tc\n"), b'\t');
        assert_eq!(between("\"Say \"\"hi;;;\"\"\",b\n"), b',');
        assert_eq!((between("one"), between("")), (b',', b','));
        let d = tempfile::tempdir().unwrap();
        let words = "Stadt;Größe\nKöln;405";
        for (name, mark, big) in [("be.csv", [0xFE, 0xFF], true), ("le.csv", [0xFF, 0xFE], false)] {
            let p = d.path().join(name);
            std::fs::write(&p, mark.into_iter().chain(words.encode_utf16().flat_map(|u| if big { u.to_be_bytes() } else { u.to_le_bytes() })).collect::<Vec<u8>>()).unwrap();
            let rows = &read(&p).unwrap()[0].1;
            assert_eq!(rows[0], [Cell::Text("Stadt".into()), Cell::Text("Größe".into())], "{name}");
            assert_eq!(rows[1], [Cell::Text("Köln".into()), Cell::Num(405.0)], "{name}");
        }
    }

    #[test]
    fn numbers_are_only_guessed_when_lossless() {
        assert_eq!(guess("42"), Cell::Num(42.0));
        assert_eq!(guess("-0.5"), Cell::Num(-0.5));
        for keep in ["007", "02134", "12345678901234567890", "1.2.3", "1e5", "+44", "-"] {
            assert_eq!(guess(keep), Cell::Text(keep.into()), "{keep}");
        }
    }
}
