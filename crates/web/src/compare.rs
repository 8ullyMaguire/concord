//! `/compare` — a fixed-schema comparison of projects already in the catalogue.
//!
//! The skeleton had a comparison tray that followed the reader across routes and a
//! query string it did not reliably honour. This page keeps the useful part — a side-by-side
//! decision — and binds it to one route, one GET and a closed list of fields. No JavaScript
//! owns the selection, so a URL can be bookmarked, shared and reloaded.

use axum::{
    extract::{Query, State},
    http::HeaderMap,
    response::Response,
};
use serde::Deserialize;
use sqlx::PgPool;
use std::collections::HashSet;

use crate::empty;
use crate::html::Html;
use crate::{date, error_page, nav_user, render, Page};

const MAX_COMPARE: usize = 4;

#[derive(Debug, Default, Deserialize)]
pub struct CompareQuery {
    #[serde(default)]
    pub projects: String,
}

fn value_or_not_stated(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        "Not stated".to_string()
    } else {
        trimmed.to_string()
    }
}

fn compare_values(project: &concord_db::projects::Project) -> Vec<String> {
    vec![
        crate::humanize_enum(&project.stage),
        crate::humanize_enum(&project.governance_model),
        crate::humanize_enum(&project.visibility),
        crate::humanize_enum(&project.intake_mode),
        project.license.as_deref().map(value_or_not_stated)
            .unwrap_or_else(|| "Not stated".to_string()),
        match project.health_score {
            Some(score) => format!("health {score:.2}"),
            None => "health unmeasured".to_string(),
        },
        match project.newcomer_response_hours {
            Some(hours) if project.newcomer_sample > 0 => format!(
                "{hours:.1} hours from {} reports", project.newcomer_sample
            ),
            Some(hours) => format!("{hours:.1} hours, sample not stated"),
            None => "Not stated".to_string(),
        },
        if project.updated_at > 0.0 { date(project.updated_at) } else { "Not stated".to_string() },
    ]
}

/// `/compare?projects=one,two` — two to four readable projects, one fixed set of fields.
pub async fn compare(
    State(pool): State<PgPool>,
    Query(request): Query<CompareQuery>,
    headers: HeaderMap,
) -> Response {
    let reader = nav_user(&pool, &headers).await;
    let reader_id = reader.as_ref().map(|user| user.id);

    let mut seen = HashSet::new();
    let selected: Vec<String> = request
        .projects
        .split(',')
        .map(str::trim)
        .filter(|slug| !slug.is_empty())
        .map(str::to_string)
        .filter(|slug| seen.insert(slug.clone()))
        .take(MAX_COMPARE)
        .collect();
    let truncated = request
        .projects
        .split(',')
        .map(str::trim)
        .filter(|slug| !slug.is_empty())
        .count()
        > selected.len();

    let mut projects = Vec::new();
    let mut unknown = Vec::new();
    for slug in &selected {
        match concord_db::projects::project_by_slug(&pool, slug).await {
            Ok(Some(project)) => {
                match concord_db::projects::readable_for(&pool, &project, reader_id).await {
                    Ok(true) => projects.push(project),
                    Ok(false) => unknown.push(slug.clone()),
                    Err(error) => {
                        return error_page(&headers, "a project could not be read", &error.to_string())
                    }
                }
            }
            Ok(None) => unknown.push(slug.clone()),
            Err(error) => {
                return error_page(&headers, "a project could not be read", &error.to_string())
            }
        }
    }

    let known = concord_db::projects::list_projects(&pool).await.unwrap_or_default();
    let mut body = Html::new();
    body.open("div", &[("class", "compare-page")]);
    body.open("datalist", &[("id", "compare-slugs")]);
    for project in &known {
        body.void("option", &[("value", &project.slug)]);
    }
    body.close("datalist");
    body.open("div", &[("class", "page-head"), ("data-compare", "")])
        .open("div", &[("class", "page-head-main")])
        .open("span", &[("class", "page-eyebrow")]).text("Decision").close("span")
        .open("h1", &[("class", "page-title-lg")]).text("Compare").close("h1")
        .open("p", &[("class", "page-lede")])
        .text("A fixed comparison of stated fields, not a popularity ranking.")
        .close("p")
        .close("div")
        .close("div");

    body.open("form", &[("method", "get"), ("action", "/compare"), ("class", "compare-form")])
        .open("label", &[("for", "projects")]).text("Project slugs, comma-separated").close("label")
        .void("input", &[("type", "text"), ("id", "projects"), ("name", "projects"),
                        ("value", &selected.join(",")), ("placeholder", "concord,logseq"),
                        ("list", "compare-slugs")])
        .open("button", &[("type", "submit"), ("class", "btn btn-primary")])
        .text("Compare").close("button")
        .close("form");

    body.open("section", &[("class", "compare-tray"), ("data-compare-tray", "")])
        .open("h2", &[]).text("Selection").close("h2");
    if selected.is_empty() {
        empty::empty_state(&mut body, empty::NO_PROJECTS_SELECTED,
                            &[("/projects", "Browse all projects")]);
    }
    for slug in &selected {
        let remaining: Vec<&str> = selected
            .iter()
            .filter(|other| *other != slug)
            .map(String::as_str)
            .collect();
        let href = format!("/compare?projects={}", remaining.join(","));
        body.open("a", &[("class", "compare-chip"), ("href", &href)])
            .text(&format!("Remove {slug}"))
            .close("a");
    }
    if truncated {
        body.open("p", &[("class", "muted")])
            .text(&format!("Only the first {MAX_COMPARE} slugs are shown."))
            .close("p");
    }
    if !unknown.is_empty() {
        body.open("p", &[("class", "muted")])
            .text(&format!("No readable project for: {}.", unknown.join(", ")))
            .close("p");
    }
    body.close("section");

    body.open("p", &[("class", "compare-callout"), ("data-compare-constraint", "")])
        .text("Pricing, alternatives and audience fit are not measured here. This table compares only the fields below. Health is a 0–1 score; the scale is recorded, not a popularity rank.")
        .close("p");

    if projects.is_empty() {
        empty::empty_state(&mut body, empty::NO_COMPARISON,
                            &[("/search", "Search projects"), ("/projects", "Browse all projects")]);
    } else {
        let labels = ["Stage", "Governance", "Visibility", "Intake", "Licence",
                      "Health", "Newcomer response", "Evidence freshness"];
        let columns: Vec<Vec<String>> = projects.iter().map(compare_values).collect();
        body.open("table", &[("class", "compare-table")]);
        body.open("thead", &[]).open("tr", &[]);
        body.open("th", &[]).text("Field").close("th");
        for project in &projects {
            body.open("th", &[]);
            body.open("a", &[("href", &format!("/projects/{}", project.slug))])
                .text(&project.name).close("a");
            body.close("th");
        }
        body.close("tr").close("thead").open("tbody", &[]);
        for (index, label) in labels.iter().enumerate() {
            let values: Vec<&str> = columns.iter().map(|column| column[index].as_str()).collect();
            let differs = values.iter().any(|value| *value != values[0]);
            body.open("tr", &[]);
            let row_label = if differs { format!("{label} — differs") } else { label.to_string() };
            body.open("th", &[("scope", "row")]).text(&row_label).close("th");
            for value in values {
                let class = if differs { "compare-diff" } else { "" };
                body.open("td", &[("class", class)]).text(value).close("td");
            }
            body.close("tr");
        }
        body.close("tbody").close("table");
    }

    let needs_field = projects.iter().any(|project| {
        project.license.as_deref().map_or(true, |value| value.trim().is_empty())
            || project.health_score.is_none()
            || project.newcomer_response_hours.is_none()
    });
    let flip = if needs_field {
        "Flip this decision if your use case depends on a stated licence, a measured health gap or a newcomer response; this table shows the differences, not which one wins."
    } else {
        "Flip this decision if your use case depends on pricing, alternatives or audience fit, which this table does not measure."
    };
    body.open("p", &[("class", "compare-callout"), ("data-flip-condition", "")])
        .text(flip)
        .close("p");

    body.close("div");

    let path = format!("/compare?projects={}", selected.join(","));
    let bootstrap = serde_json::json!({
        "route": "/compare",
        "projects": selected,
        "unknown": unknown,
    });
    render(&headers, Page {
        title: "Compare",
        path: &path,
        description: "A fixed-schema comparison of stated project fields.",
        bootstrap,
    }, body.finish())
}
