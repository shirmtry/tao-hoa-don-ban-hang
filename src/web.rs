use crate::{Meta, Row, dom::*, export, total};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

thread_local! {
    static ROWS: RefCell<Vec<Row>> = RefCell::new(load("rows",vec![Row{name:"Áo thun".to_owned(),qty:2.,price:120_000.}]));
}

fn metadata() -> Meta {
    Meta {
        shop: value("shop"),
        shopinfo: value("shopinfo"),
        customer: value("customer"),
        date: value("date"),
        note: value("note"),
    }
}

fn render_editor() {
    ROWS.with_borrow(|rows| {
        let controls:String=rows.iter().enumerate().map(|(i,r)|format!(r#"
            <div class="row" style="margin-bottom:8px;flex-wrap:nowrap">
            <input aria-label="Tên hàng" placeholder="Tên hàng" value="{}" data-i="{i}" data-k="name" style="flex:2">
            <input aria-label="Số lượng" type="number" min="0" value="{}" data-i="{i}" data-k="qty" style="flex:.55;min-width:60px">
            <input aria-label="Đơn giá" type="number" min="0" value="{}" data-i="{i}" data-k="price" style="flex:1;min-width:90px">
            <button class="btn sm danger" data-del="{i}" title="Xóa dòng" aria-label="Xóa dòng">✕</button></div>"#,
            escape(&r.name),r.qty,r.price)).collect();
        html("rows",controls);
    });
}

fn render_invoice() {
    let m = metadata();
    let shop = if m.shop.is_empty() {
        "Cửa hàng"
    } else {
        &m.shop
    };
    let customer = if m.customer.is_empty() {
        "Khách lẻ"
    } else {
        &m.customer
    };
    let note = if m.note.is_empty() {
        String::new()
    } else {
        format!(
            r#"<p class="muted" style="text-align:center">{}</p>"#,
            escape(&m.note)
        )
    };
    ROWS.with_borrow(|rows| {
        let detail:String=rows.iter().enumerate().map(|(i,r)| format!("<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            i+1,escape(&r.name),r.qty,vnd(r.price),vnd(r.total()))).collect();
        html("invoice",format!(r#"<div class="inv"><h2>HÓA ĐƠN BÁN HÀNG</h2>
            <div class="spread"><div><b>{}</b><div class="muted">{}</div></div><div class="muted">Ngày: {}</div></div>
            <p><b>Khách hàng:</b> {}</p>
            <table><thead><tr><th>#</th><th>Mặt hàng</th><th>SL</th><th>Đơn giá</th><th>Thành tiền</th></tr></thead><tbody>{detail}</tbody></table>
            <div class="spread" style="margin-top:12px;font-size:20px"><b>TỔNG CỘNG</b><b>{}</b></div>{note}</div>"#,
            escape(shop),escape(&m.shopinfo),escape(&m.date),escape(customer),vnd(total(rows))));
    });
}

fn download() -> Result<(), JsValue> {
    let options = BlobPropertyBag::new();
    options.set_type("text/csv;charset=utf-8");
    let content = ROWS.with_borrow(|rows| export(rows));
    let csv =
        Blob::new_with_str_sequence_and_options(&js_sys::Array::of1(&content.into()), &options)?;
    let link = window()
        .document()
        .unwrap_throw()
        .create_element("a")?
        .dyn_into::<HtmlAnchorElement>()?;
    let url = Url::create_object_url_with_blob(&csv)?;
    link.set_href(&url);
    link.set_download(&metadata().filename());
    link.click();
    let cleanup = Closure::once_into_js(move || {
        let _ = Url::revoke_object_url(&url);
    });
    window()
        .set_timeout_with_callback_and_timeout_and_arguments_0(cleanup.unchecked_ref(), 1500)?;
    Ok(())
}

#[wasm_bindgen(start)]
pub fn start() {
    let m = load("meta", metadata());
    let date = if m.date.is_empty() { today() } else { m.date };
    for (id, field) in [
        ("shop", m.shop),
        ("shopinfo", m.shopinfo),
        ("customer", m.customer),
        ("date", date),
        ("note", m.note),
    ] {
        set_value(id, &field);
        on(id, "input", |_| {
            save("meta", &metadata());
            render_invoice();
        });
    }
    on("rows", "input", |event| {
        let Some(input) = closest(&event, "input[data-k]") else {
            return;
        };
        let Some(i) = input
            .get_attribute("data-i")
            .and_then(|s| s.parse::<usize>().ok())
        else {
            return;
        };
        let Some(key) = input.get_attribute("data-k") else {
            return;
        };
        ROWS.with_borrow_mut(|rows| {
            if let Some(r) = rows.get_mut(i) {
                r.edit(&key, &field_value(&input));
                save("rows", rows);
            }
        });
        // Preserve focus and selection while editing the current line.
        render_invoice();
    });
    on("rows", "click", |event| {
        let Some(i) = data(&event, "del").and_then(|s| s.parse::<usize>().ok()) else {
            return;
        };
        ROWS.with_borrow_mut(|rows| {
            if i < rows.len() {
                rows.remove(i);
                save("rows", rows);
            }
        });
        render_editor();
        render_invoice();
    });
    on("btn-add", "click", |_| {
        ROWS.with_borrow_mut(|rows| {
            rows.push(Row::default());
            save("rows", rows);
        });
        render_editor();
        render_invoice();
        if let Ok(Some(field)) = el("rows").query_selector(".row:last-child [data-k=name]") {
            let _ = field.unchecked_into::<web_sys::HtmlElement>().focus();
        }
    });
    on("btn-print", "click", |_| {
        let _ = window().print();
    });
    on("btn-csv", "click", |_| {
        if download().is_err() {
            toast("Không thể tải CSV. Vui lòng thử lại.");
        }
    });
    render_editor();
    render_invoice();
}
