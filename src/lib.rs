#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
mod web;

use serde::{Deserialize, Serialize};
use std::fmt::Write;

#[derive(Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct Meta {
    pub shop: String,
    pub shopinfo: String,
    pub customer: String,
    pub date: String,
    pub note: String,
}

impl Meta {
    pub fn filename(&self) -> String {
        let date = if self.date.is_empty() {
            "hom-nay"
        } else {
            &self.date
        };
        format!("hoa-don-{date}.csv")
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Row {
    pub name: String,
    pub qty: f64,
    pub price: f64,
}

impl Default for Row {
    fn default() -> Self {
        Self {
            name: String::new(),
            qty: 1.,
            price: 0.,
        }
    }
}

impl Row {
    pub fn total(&self) -> f64 {
        self.qty * self.price
    }

    pub fn edit(&mut self, field: &str, input: &str) {
        let number = || {
            input
                .parse::<f64>()
                .ok()
                .filter(|n| n.is_finite())
                .unwrap_or_default()
        };
        match field {
            "name" => self.name = input.to_owned(),
            "qty" => self.qty = number(),
            "price" => self.price = number(),
            _ => (),
        }
    }
}

pub fn total(rows: &[Row]) -> f64 {
    rows.iter().map(Row::total).sum()
}

/// Spreadsheet applications may treat a leading operator as a formula even in
/// a quoted field. Keep such product names as text when exporting to CSV.
pub fn export(rows: &[Row]) -> String {
    let mut csv = String::from("\u{feff}Ten hang,So luong,Don gia,Thanh tien");
    for r in rows {
        let prefix = if r.name.trim_start().starts_with(['=', '+', '-', '@']) {
            "'"
        } else {
            ""
        };
        let name = r.name.replace('"', "\"\"");
        write!(
            csv,
            "\n\"{prefix}{name}\",{},{},{}",
            r.qty,
            r.price,
            r.total()
        )
        .expect("writing to a String");
    }
    csv
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_data_and_fractional_edits_update_total() {
        let mut rows: Vec<Row> =
            serde_json::from_str(r#"[{"name":"Áo thun","qty":2,"price":120000}]"#).unwrap();
        assert_eq!(total(&rows), 240_000.);
        let mut item = Row::default();
        item.edit("qty", "1.5");
        item.edit("price", "10000");
        rows.push(item);
        assert_eq!(total(&rows), 255_000.);
        rows[0].edit("price", "");
        assert_eq!(total(&rows), 15_000.);
        assert_eq!(total(&[]), 0.);
    }
    #[test]
    fn csv_handles_quotes_commas_and_vietnamese_text() {
        let row = Row {
            name: "Áo, \"đỏ\"".into(),
            qty: 2.,
            price: 15_000.,
        };
        assert_eq!(
            export(&[row]),
            "\u{feff}Ten hang,So luong,Don gia,Thanh tien\n\"Áo, \"\"đỏ\"\"\",2,15000,30000"
        );
    }
    #[test]
    fn csv_neutralizes_formula_prefixes_without_changing_the_invoice() {
        let rows = [Row {
            name: "=1+1".into(),
            ..Row::default()
        }];
        assert!(export(&rows).contains("\"'=1+1\""));
        assert_eq!(rows[0].name, "=1+1");
    }
    #[test]
    fn metadata_from_partial_legacy_records_is_accepted() {
        let meta: Meta =
            serde_json::from_str(r#"{"date":"2026-01-01","customer":"Ngọc"}"#).unwrap();
        assert_eq!(meta.filename(), "hoa-don-2026-01-01.csv");
        assert_eq!(Meta::default().filename(), "hoa-don-hom-nay.csv");
    }
}
