use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use laravel::lang;
use laravel::time::today;
use tokio::fs;
use tokio::process::Command;

use crate::billing::money;
use crate::models::{Invoice, Party, Seller};

pub const PAPERS: &[&str] = &["a4", "80", "58"];

pub fn is_valid_paper(paper: &str) -> bool {
    PAPERS.contains(&paper)
}

pub fn render_html(invoice: &Invoice, paper: &str, locale: &str, logo_data_uri: Option<&str>, pdf: bool) -> String {
    let previous_locale = lang::locale();
    lang::set_locale(locale);

    let html = build_html(invoice, paper, locale, logo_data_uri, pdf);

    lang::set_locale(previous_locale);
    html
}

fn build_html(invoice: &Invoice, paper: &str, locale: &str, logo_data_uri: Option<&str>, pdf: bool) -> String {
    let dir = if locale == "ar" { "rtl" } else { "ltr" };
    let receipt = paper != "a4";
    let size = if receipt {
        format!("{paper}mm")
    } else {
        "210mm".to_owned()
    };
    let precision = invoice.precision as u32;
    let paid = invoice.collected();
    let balance = invoice.balance(paid);
    let status = invoice.status(paid, today()).key();
    let status_label = match status {
        "draft" => lang::get!("Draft"),
        "unpaid" => lang::get!("Unpaid"),
        "partial" => lang::get!("Partially paid"),
        "paid" => lang::get!("Paid"),
        "overdue" => lang::get!("Overdue"),
        "cancelled" => lang::get!("Cancelled"),
        _ => lang::get!("Draft"),
    };
    let title = lang::get!("Invoice");
    let number = invoice.number.as_deref().unwrap_or("—");

    let mut out = String::with_capacity(4096);
    let _ = write!(
        out,
        "<!doctype html>\n<html lang=\"{locale}\" dir=\"{dir}\">\n<head>\n\
         <meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'; img-src data:; script-src 'unsafe-inline'; base-uri 'none'\">\n\
         <title>{} {}</title>\n<style>\n\
         @page {{ size: {}; margin: {}; }}\n\
         *{{box-sizing:border-box}}body{{margin:0;background:#eef2f5;color:#17252e;font:{}/1.55 Arial,'Noto Sans Arabic',sans-serif;overflow-wrap:anywhere}}\
         main,nav{{max-width:100%;margin:16px auto;padding:{};width:{size};background:white}}\
         nav{{width:210mm;display:flex;flex-wrap:wrap;gap:8px;padding:12px}}\
         a,button{{font:inherit;border:1px solid #ccd6dd;border-radius:6px;padding:5px 12px;text-decoration:none;color:#153e42;background:white;cursor:pointer}}\
         [aria-current=true],button{{background:#115e59;color:white}}\
         header,section,footer{{border-bottom:1px solid #acbac2;padding-block:10px}}\
         h1,h2,p{{margin:0}}h1{{font-size:1.6em}}h2{{font-size:1.1em}}\
         img{{max-height:16mm;max-width:45%}}\
         table{{width:100%;border-collapse:collapse;table-layout:fixed}}\
         td,th{{padding:7px 0;text-align:end;border-bottom:1px solid #dce3e8}}\
         th:first-child,td:first-child{{text-align:start;width:{}}}\
         tr,.summary,footer{{break-inside:avoid}}\
         section div,.summary div{{display:flex;justify-content:space-between;gap:5px}}\
         .summary{{margin-block:12px;margin-inline-start:auto;max-width:85mm}}\
         .total{{font-size:1.2em;border-block:2px solid;padding-block:5px}}\
         p{{white-space:pre-line}}bdi{{font-variant-numeric:tabular-nums}}small{{display:block}}\n",
        esc(&title),
        esc(number),
        if receipt {
            format!("{size} 297mm")
        } else {
            "A4".to_owned()
        },
        if receipt { "3mm" } else { "14mm" },
        if receipt { "9pt" } else { "11pt" },
        if receipt { "3mm" } else { "12mm" },
        if receipt { "45%" } else { "44%" },
    );

    if !receipt {
        out.push_str(
            "@media(min-width:600px),print{header,section{display:flex;justify-content:space-between;gap:20px}\
             header>article,section>article{flex:1 1 0;min-width:0}\
             header>article:last-child,section>article:last-child{text-align:end;flex:0 1 auto;max-width:50%}\
             header>article p{overflow-wrap:anywhere}}\n",
        );
    }
    out.push_str(
        "@media print{nav{display:none}body,main{background:white;color:black;margin:0;padding:0;width:auto}}\n\
         </style></head><body>\n",
    );

    if !pdf {
        let mm_label = if locale == "ar" { "ملم" } else { "mm" };
        let label_80 = format!("80 {mm_label}");
        let label_58 = format!("58 {mm_label}");
        let _ = write!(out, "<nav aria-label=\"{}\">", esc(&lang::get!("Paper size")));
        for (key, label) in [("a4", "A4"), ("80", label_80.as_str()), ("58", label_58.as_str())] {
            let _ = write!(
                out,
                "<a aria-current=\"{}\" href=\"/invoices/{}/preview?lang={locale}&amp;paper={key}\">{label}</a>",
                if key == paper { "true" } else { "false" },
                invoice.id,
            );
        }
        let other_lang = if locale == "ar" { "en" } else { "ar" };
        let other_label = if locale == "ar" { "English" } else { "العربية" };
        let _ = writeln!(
            out,
            "<a href=\"/invoices/{}/preview?lang={other_lang}&amp;paper={paper}\">{other_label}</a>\
             <a href=\"/invoices/{}/pdf?lang={locale}&amp;paper={paper}\">PDF</a>\
             <button onclick=\"window.print()\">{}</button></nav>",
            invoice.id,
            invoice.id,
            esc(&lang::get!("Print")),
        );
    }

    out.push_str("<main>\n<header><article>");
    if let Some(uri) = logo_data_uri {
        let _ = write!(out, "<img src=\"{}\" alt=\"\">", esc(uri));
    }
    write_seller(&mut out, &invoice.seller);
    let _ = writeln!(
        out,
        "</article><article><h1>{}</h1><bdi>{}</bdi> · {}</article></header>",
        esc(&title),
        esc(number),
        esc(&status_label),
    );

    out.push_str("<section><article>");
    let _ = write!(out, "<small>{}</small>", esc(&lang::get!("Bill to")));
    match &invoice.buyer {
        Some(buyer) => write_buyer(&mut out, buyer),
        None => {
            let _ = write!(out, "<strong>{}</strong>", esc(&lang::get!("Walk-in customer")));
        }
    }
    let _ = write!(
        out,
        "</article><article><div>{} <bdi>{}</bdi></div>",
        esc(&lang::get!("Issue date")),
        invoice.issue_date,
    );
    if let Some(due_date) = invoice.due_date {
        let _ = write!(
            out,
            "<div>{} <bdi>{}</bdi></div>",
            esc(&lang::get!("Due date")),
            due_date,
        );
    }
    out.push_str("</article></section>\n");

    out.push_str("<table><thead><tr>");
    let _ = write!(out, "<th>{}</th>", esc(&lang::get!("Item")));
    if !receipt {
        let _ = write!(
            out,
            "<th>{}</th><th>{}</th>",
            esc(&lang::get!("Quantity")),
            esc(&lang::get!("Unit price")),
        );
    }
    let currency_label = localize_currency(&invoice.currency, locale);
    let _ = writeln!(
        out,
        "<th>{} <bdi>{}</bdi></th></tr></thead><tbody>",
        esc(&lang::get!("Amount")),
        esc(currency_label),
    );

    for item in &invoice.items {
        let qty = money::trim(item.quantity, 3);
        let unit = localize_unit(item.unit.as_deref().unwrap_or(""), locale);
        let price = money::decimal(item.price, precision);
        let amount = money::decimal(item.amount, precision);
        if receipt {
            let _ = writeln!(
                out,
                "<tr><td>{}<small><bdi>{} × {}</bdi> {}</small></td><td><bdi>{}</bdi></td></tr>",
                esc(&item.description),
                esc(&qty),
                esc(&price),
                esc(unit),
                esc(&amount),
            );
        } else {
            let _ = writeln!(
                out,
                "<tr><td>{}</td><td>{} {}</td><td>{}</td><td><bdi>{}</bdi></td></tr>",
                esc(&item.description),
                esc(&qty),
                esc(unit),
                esc(&price),
                esc(&amount),
            );
        }
    }
    out.push_str("</tbody></table>\n<div class=\"summary\">\n");

    let _ = writeln!(
        out,
        "<div>{} <bdi>{}</bdi></div>",
        esc(&lang::get!("Subtotal")),
        money::decimal(invoice.subtotal, precision),
    );
    if invoice.discount > 0 {
        let _ = writeln!(
            out,
            "<div>{} <bdi>-{}</bdi></div>",
            esc(&lang::get!("Discount")),
            money::decimal(invoice.discount, precision),
        );
    }
    if invoice.tax_rate > 0 {
        let _ = writeln!(
            out,
            "<div>{} ({}%) <bdi>{}</bdi></div>",
            esc(&lang::get!("Tax")),
            money::trim(invoice.tax_rate, 2),
            money::decimal(invoice.tax, precision),
        );
    }
    let total_formatted = if invoice.seller.format == "before" {
        format!("{currency_label} {}", money::decimal(invoice.total, precision))
    } else {
        format!("{} {currency_label}", money::decimal(invoice.total, precision))
    };
    let _ = writeln!(
        out,
        "<div class=\"total\"><strong>{}</strong><bdi>{}</bdi></div>",
        esc(&lang::get!("Total")),
        esc(&total_formatted),
    );
    if invoice.cancelled_at.is_some() {
        let _ = writeln!(
            out,
            "<p>{}: {}</p>",
            esc(&lang::get!("Cancellation reason")),
            esc(invoice.cancel_reason.as_deref().unwrap_or("")),
        );
    } else if invoice.number.is_some() {
        let _ = writeln!(
            out,
            "<div>{} <bdi>{}</bdi></div><div>{} <bdi>{}</bdi></div>",
            esc(&lang::get!("Paid")),
            money::decimal(paid, precision),
            esc(&lang::get!("Balance due")),
            money::decimal(balance, precision),
        );
    }
    out.push_str("</div>\n");

    if let Some(terms) = invoice.terms.as_deref().filter(|text| !text.is_empty()) {
        let terms = localize_bilingual(terms, locale);
        let _ = writeln!(out, "<h2>{}</h2><p>{}</p>", esc(&lang::get!("Terms")), esc(terms));
    }
    if let Some(notes) = invoice.notes.as_deref().filter(|text| !text.is_empty()) {
        let notes = localize_bilingual(notes, locale);
        let _ = writeln!(out, "<h2>{}</h2><p>{}</p>", esc(&lang::get!("Notes")), esc(notes));
    }
    if let Some(footer) = invoice.seller.footer.as_deref().filter(|text| !text.is_empty()) {
        let footer = localize_bilingual(footer, locale);
        let _ = writeln!(out, "<footer>{}</footer>", esc(footer));
    }
    out.push_str("</main>\n");

    if receipt {
        let _ = write!(
            out,
            "<script>\nconst style=document.createElement('style');document.head.appendChild(style);\
             function fitReceipt(){{const height=Math.ceil(document.querySelector('main').getBoundingClientRect().height*25.4/96)+9;\
             style.textContent=`@page {{size: {size} ${{Math.min(height,1000)}}mm; margin:3mm}}`;}}\
             document.fonts.ready.then(fitReceipt);window.addEventListener('beforeprint',fitReceipt);\n</script>\n",
        );
    }

    out.push_str("</body></html>\n");
    out
}

fn localize_currency<'a>(code: &'a str, locale: &str) -> &'a str {
    if locale != "ar" {
        return code;
    }
    match code {
        "YER" => "ر.ي",
        "SAR" => "ر.س",
        "USD" => "$",
        _ => code,
    }
}

fn localize_unit<'a>(unit: &'a str, locale: &str) -> &'a str {
    if locale != "ar" {
        return unit;
    }
    match unit.trim().to_ascii_lowercase().as_str() {
        "pc" | "pcs" | "piece" | "pieces" => "قطعة",
        "unit" | "units" => "وحدة",
        "hr" | "hrs" | "hour" | "hours" => "ساعة",
        "day" | "days" => "يوم",
        "month" | "months" => "شهر",
        "year" | "years" => "سنة",
        "service" | "services" => "خدمة",
        "item" | "items" => "بند",
        "job" => "عمل",
        "session" => "جلسة",
        "project" => "مشروع",
        "box" | "boxes" => "صندوق",
        "set" => "طقم",
        "kg" => "كجم",
        "g" => "جم",
        "liter" | "litre" | "l" => "لتر",
        "meter" | "metre" | "m" => "متر",
        _ => unit,
    }
}

fn has_arabic(text: &str) -> bool {
    text.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c))
}

/// For bilingual values separated by ` · ` (such as seeded terms/footer),
/// returns only the half matching the active locale.
fn localize_bilingual<'a>(text: &'a str, locale: &str) -> &'a str {
    let Some((left, right)) = text.split_once(" · ") else {
        return text;
    };
    let left_ar = has_arabic(left);
    let right_ar = has_arabic(right);
    if left_ar == right_ar {
        return text;
    }
    let pick_ar = locale == "ar";
    if left_ar == pick_ar {
        left.trim()
    } else {
        right.trim()
    }
}

fn write_seller(out: &mut String, seller: &Seller) {
    let _ = write!(out, "<h2>{}</h2>", esc(&seller.name));
    write_party_fields(
        out,
        seller.address.as_deref(),
        seller.phone.as_deref(),
        seller.email.as_deref(),
        seller.tax_id.as_deref(),
    );
}

fn write_buyer(out: &mut String, buyer: &Party) {
    let _ = write!(out, "<strong>{}</strong>", esc(&buyer.name));
    write_party_fields(
        out,
        buyer.address.as_deref(),
        buyer.phone.as_deref(),
        buyer.email.as_deref(),
        buyer.tax_id.as_deref(),
    );
}

fn write_party_fields(
    out: &mut String,
    address: Option<&str>,
    phone: Option<&str>,
    email: Option<&str>,
    tax_id: Option<&str>,
) {
    for value in [address, phone, email].into_iter().flatten() {
        if !value.is_empty() {
            let _ = write!(out, "<p><bdi>{}</bdi></p>", esc(value));
        }
    }
    if let Some(tax_id) = tax_id.filter(|value| !value.is_empty()) {
        let _ = write!(out, "<p>{}: <bdi>{}</bdi></p>", esc(&lang::get!("Tax ID")), esc(tax_id),);
    }
}

pub fn esc(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

/// Reads a seller logo stored under `storage/app/private/logos/` and returns a safe `data:` URI.
pub async fn load_logo_data_uri(relative: Option<&str>) -> Option<String> {
    let path = relative?;
    if path.contains("..") || !path.starts_with("logos/") {
        return None;
    }
    let filename = path.strip_prefix("logos/")?;
    if !filename
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return None;
    }
    let lower = filename.to_ascii_lowercase();
    let mime = if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg"
    } else {
        return None;
    };

    let full = Path::new("storage/app/private").join(path);
    let bytes = fs::read(full).await.ok()?;
    Some(format!("data:{mime};base64,{}", encode_base64(&bytes)))
}

/// Renders HTML to PDF bytes using headless Chromium configured via `CHROME_PATH`.
pub async fn render_pdf(html: &str) -> laravel::Result<Vec<u8>> {
    let chrome = std::env::var("CHROME_PATH").unwrap_or_default();
    if chrome.trim().is_empty() {
        tracing::warn!("Chromium PDF failed: CHROME_PATH is not configured");
        return Err(laravel::abort(503));
    }

    let dir: PathBuf = Path::new("storage/app/private").join(format!("print-{}", laravel::str::uuid()));
    fs::create_dir_all(&dir).await.map_err(|_| laravel::abort(503))?;

    let result = run_chromium(&chrome, &dir, html).await;
    let _ = fs::remove_dir_all(&dir).await;
    result
}

async fn run_chromium(chrome: &str, dir: &Path, html: &str) -> laravel::Result<Vec<u8>> {
    let html_path = dir.join("document.html");
    let pdf_path = dir.join("document.pdf");
    let profile_path = dir.join("profile");

    fs::write(&html_path, html).await.map_err(|_| laravel::abort(503))?;

    let file_url = format!("file://{}", html_path.canonicalize().unwrap_or(html_path).display());
    let output = tokio::time::timeout(
        Duration::from_secs(35),
        Command::new(chrome)
            .arg("--headless")
            .arg("--disable-gpu")
            .arg("--disable-dev-shm-usage")
            .arg("--no-first-run")
            .arg("--disable-background-networking")
            .arg("--disable-extensions")
            .arg("--no-pdf-header-footer")
            .arg(format!("--user-data-dir={}", profile_path.display()))
            .arg(format!("--print-to-pdf={}", pdf_path.display()))
            .arg(file_url)
            .output(),
    )
    .await;

    let output = match output {
        Ok(Ok(output)) if output.status.success() => output,
        Ok(Ok(output)) => {
            tracing::warn!(exit = ?output.status.code(), "Chromium PDF failed");
            return Err(laravel::abort(503));
        }
        Ok(Err(error)) => {
            tracing::warn!(%error, "Chromium PDF failed to spawn");
            return Err(laravel::abort(503));
        }
        Err(_) => {
            tracing::warn!("Chromium PDF timed out");
            return Err(laravel::abort(503));
        }
    };
    let _ = output;

    fs::read(&pdf_path).await.map_err(|_| laravel::abort(503))
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);

    for chunk in input.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;

        out.push(TABLE[b0 >> 2] as char);
        out.push(TABLE[((b0 & 0x03) << 4) | (b1 >> 4)] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((b1 & 0x0f) << 2) | (b2 >> 6)] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 { TABLE[b2 & 0x3f] as char } else { '=' });
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_html_and_encodes_base64() {
        assert_eq!(esc("<script>\"'&"), "&lt;script&gt;&quot;&#39;&amp;");
        assert_eq!(encode_base64(b"hi"), "aGk=");
        assert_eq!(encode_base64(b"Saree"), "U2FyZWU=");
    }
}
