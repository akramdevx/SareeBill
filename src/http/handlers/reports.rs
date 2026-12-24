use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::billing::report::{self, Kind, Report};

#[laravel::query]
pub struct ReportQuery {
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub from: Option<Date>,
    pub to: Option<Date>,
}

fn build_report(query: &ReportQuery) -> laravel::Result<Report> {
    let kind = match query.kind.as_deref().unwrap_or("sales") {
        "sales" => Kind::Sales,
        "paid" => Kind::Paid,
        "open" => Kind::Open,
        "balances" => Kind::Balances,
        "payments" => Kind::Payments,
        _ => invalid!(type => laravel::lang::get!("Invalid report type.")),
    };

    if let (Some(from), Some(to)) = (query.from, query.to)
        && from > to
    {
        invalid!(to => laravel::lang::get!("The end date must be on or after the start date."));
    }

    Ok(Report {
        kind,
        from: query.from,
        to: query.to,
    })
}

pub async fn index(Query(query): Query<ReportQuery>) -> laravel::Result<Page> {
    let report = build_report(&query)?;
    let page = report.page().await?;

    Ok(inertia::render(
        "reports/Index",
        props! {
            title => report.title(),
            headings => report.headings(),
            rows => page,
            types => Kind::all().into_iter().map(|kind| {
                let value = match kind {
                    Kind::Sales => "sales",
                    Kind::Paid => "paid",
                    Kind::Open => "open",
                    Kind::Balances => "balances",
                    Kind::Payments => "payments",
                };
                serde_json::json!({
                    "value": value,
                    "label": Report { kind, from: None, to: None }.title(),
                })
            }).collect::<Vec<_>>(),
            filters => serde_json::json!({
                "type": query.kind.as_deref().unwrap_or("sales"),
                "from": query.from.map(|date| date.to_string()),
                "to": query.to.map(|date| date.to_string()),
            }),
        },
    ))
}

pub async fn csv(Query(query): Query<ReportQuery>) -> laravel::Result<Response> {
    let report = match build_report(&query) {
        Ok(report) => report,
        Err(_) => return Ok(Redirect::to("/reports").into_response()),
    };

    let headings = report.headings();
    let rows = report.rows().await?;
    let body = report::csv(&headings, &rows);
    let kind_name = query.kind.as_deref().unwrap_or("sales");
    let filename = format!("attachment; filename=\"report-{kind_name}.csv\"");

    Ok(body
        .into_response()
        .with_header("content-type", "text/csv; charset=utf-8")
        .with_header("content-disposition", filename)
        .with_header("cache-control", "private, no-store")
        .with_header("x-content-type-options", "nosniff"))
}
