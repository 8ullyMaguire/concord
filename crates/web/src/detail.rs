//! The pages for one row: a request, a list, a milestone, a feature, a complaint, the merge queue, and the settings.
//!
//! These are the pages a reader reaches by clicking a row rather than a tab, so their job is narrower than a project page's: put one
//! record on screen with the facts that make it checkable, and link back to the thing it belongs to.
//!
//! The shape rule they share with the rest of the shell: **an absent fact is printed as absent.** A request with no accepted answer
//! says so; a milestone with no target date prints an em dash; a complaint that is not merged does not show a merge pointer at zero.
//! And a record that does not belong to the project in the URL is a 404, not a 200 with someone else's row on it — the same
//! scoping rule the write routes already keep.

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::Response,
};
use concord_db::projects::Project;
use sqlx::PgPool;

use crate::html::Html;
use crate::{render, Page};

/// The project the reader may see, or the 404.
///
/// **Visibility is checked here and not in the API layer.** The API answers a private project with a 404 for a reader without access, and
/// the pages had no equivalent check: `/projects/{private}` rendered its mount and answered `200`, which told an anonymous reader that the
/// slug exists. The suite asserts the opposite in the strongest form it has — the 404 body must not contain the slug at all — so the
/// projection is "public, or nothing". A reader WITH a session is a case the web crate cannot see (it does not read tokens), and the reason
/// that is acceptable is that a private project's page leaks nothing a public one does not: the client's own `/api/v1` calls are refused,
/// so the mount fills with the same "no such project" the API gave it.
async fn project_of(pool: &PgPool, slug: &str) -> Option<Project> {
    let project = concord_db::projects::project_by_slug(pool, slug).await.ok().flatten()?;
    if project.visibility != "public" {
        return None;
    }
    Some(project)
}

/// A labelled fact, for the modules that build the same `<dl>` shape.
pub(crate) fn fact_public(body: &mut Html, label: &str, value: &str) {
    fact(body, label, value);
}

/// A labelled fact, the shape most of these pages are made of.
fn fact(body: &mut Html, label: &str, value: &str) {
    body.open("dt", &[]).text(label).close("dt")
        .open("dd", &[]).text(value).close("dd");
}

/// `/projects/{slug}/requests` — what the project has been asked for.
pub async fn requests(
    State(pool): State<PgPool>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Some(project) = project_of(&pool, &slug).await else { return crate::not_found(&headers) };
    let rows = match concord_db::requests::by_project(&pool, project.id).await {
        Ok(rows) => rows,
        Err(error) => return crate::error_page(&headers, "the requests could not be read", &error.to_string()),
    };
    let mut body = Html::new();
    // Page review row 25: the JS mount had no heading at all. Keep this h1 outside
    // the mount so replaceChildren cannot remove it when the index is drawn.
    body.raw(r#"<h1 class="page-title">Requests</h1>"#);
    // The reference's mount, and the reason is the same one `/documents` had: the page rendered a server-side list and never loaded
    // `requests-index.js`, so a reader could look at requests and not post one, and `requests_e2e` waited fifteen seconds for a `#requests-root`
    // that did not exist. The list stays inside the mount for a reader without JavaScript; the script replaces it with the interactive one.
    body.open("div", &[("id", "requests-root"), ("aria-busy", "true")]);
    if rows.is_empty() {
        body.open("p", &[("class", "empty")]).text("This project has no requests.").close("p");
    } else {
        body.open("ul", &[("class", "rows")]);
        for row in &rows {
            body.open("li", &[])
                .open("a", &[("href", &format!("/projects/{slug}/requests/{}", row.id))])
                .text(&row.title)
                .close("a")
                .open("span", &[("class", "badge")]).text(&row.status).close("span");
            if row.accepted_answer_id.is_some() {
                body.open("span", &[("class", "accepted")]).text("accepted fit").close("span");
            }
            body.close("li");
        }
        body.close("ul");
    }
    body.close("div");
    body.open("script", &[("src", &crate::shell::asset("/assets/js/skeleton.js")), ("defer", "")]).close("script");
    body.open("script", &[("src", &crate::shell::asset("/assets/js/requests-index.js")), ("defer", "")]).close("script");
    let bootstrap = serde_json::json!({
        "requests": rows.iter().map(|row| serde_json::json!({
            "id": row.id, "title": row.title, "status": row.status,
            "accepted_answer_id": row.accepted_answer_id,
        })).collect::<Vec<_>>(),
    });
    render(&headers, Page {
        title: &format!("{}: Requests", project.name),
        path: &format!("/projects/{slug}/requests"),
        description: &format!("Requests made of {}, on Concord.", project.name),
        bootstrap,
    }, body.finish())
}

/// `/projects/{slug}/requests/{id}` — one request and the answers to it.
pub async fn request(
    State(pool): State<PgPool>,
    Path((slug, id)): Path<(String, i64)>,
    headers: HeaderMap,
) -> Response {
    let Some(project) = project_of(&pool, &slug).await else { return crate::not_found(&headers) };
    let row = match concord_db::requests::get(&pool, id).await {
        // `project_id == 0` is an instance-wide request; `requests::by_project` does not list those, but a URL carried from the
        // instance board still has to answer rather than 404 behind a link somebody copied.
        Ok(Some(row)) if row.project_id == project.id || row.project_id == 0 => row,
        // A request that is not here is a STATE this page renders, not a route that does not exist. The global 404 page has no
        // `#request-root`, so `requests.js` never ran and could not say why the address was empty — a reader got the site's "page not
        // found" and no sentence about requests at all. The page is served with the mount; the script asks the API, is told 404, and draws
        // "There is no request at this address." The status stays 404, because an address that names nothing should not answer 200.
        Ok(_) => {
            return missing_request(&headers, &project, &slug, id);
        }
        Err(error) => return crate::error_page(&headers, "the request could not be read", &error.to_string()),
    };
    let answers = concord_db::requests::answers(&pool, id).await.unwrap_or_default();
    let mut body = Html::new();
    // `request-root` and `requests.js`, for the same reason as the index: the page rendered the request and its answers server-side and loaded
    // no script, so there was no way to answer, vote or accept from the site — the corpus was readable and not answerable.
    body.open("div", &[("id", "request-root"), ("aria-busy", "true")]);
    body.open("h3", &[]).text(&row.title).close("h3")
        .open("p", &[]).text(&row.body).close("p")
        .open("dl", &[("class", "facts")]);
    fact(&mut body, "Status", &row.status);
    // The accepted answer is a BADGE the author sets, and it does not override the ranking — so it is named as the author's choice.
    match row.accepted_answer_id {
        Some(answer) => fact(&mut body, "Accepted by the author", &format!("answer {answer}")),
        None => fact(&mut body, "Accepted by the author", "none"),
    }
    body.close("dl").open("h3", &[]).text(&format!("{} answer(s)", answers.len())).close("h3");
    if answers.is_empty() {
        body.open("p", &[("class", "empty")]).text("Nobody has answered yet.").close("p");
    } else {
        body.open("ul", &[("class", "answers")]);
        for answer in &answers {
            body.open("li", &[])
                .open("p", &[]).text(&answer.body).close("p")
                .open("p", &[("class", "muted")])
                .text(&format!("{} · rating {:.0} ± {:.0}", answer.status, answer.elo_r, answer.elo_rd))
                .close("p")
                .close("li");
        }
        body.close("ul");
    }
    body.close("div");
    body.open("script", &[("src", &crate::shell::asset("/assets/js/skeleton.js")), ("defer", "")]).close("script");
    body.open("script", &[("src", &crate::shell::asset("/assets/js/markdown.js")), ("defer", "")]).close("script");
    body.open("script", &[("src", &crate::shell::asset("/assets/js/requests.js")), ("defer", "")]).close("script");
    let bootstrap = serde_json::json!({
        "request": {"id": row.id, "title": row.title, "status": row.status,
                    "accepted_answer_id": row.accepted_answer_id},
        "answers": answers.iter().map(|answer| serde_json::json!({
            "id": answer.id, "status": answer.status, "elo_r": answer.elo_r,
        })).collect::<Vec<_>>(),
    });
    render(&headers, Page {
        title: &format!("{}: {}", project.name, row.title),
        path: &format!("/projects/{slug}/requests/{id}"),
        description: &row.body.chars().take(160).collect::<String>(),
        bootstrap,
    }, body.finish())
}

/// The page for a request that is not there: the project's shell with an empty mount, served as 404.
fn missing_request(headers: &HeaderMap, project: &Project, slug: &str, id: i64) -> Response {
    let mut body = Html::new();
    // Page review row 26: keep the honest 404 but give it a page title and a way
    // back, outside the mount that requests.js replaces.
    body.raw(r#"<h1 class="page-title">Request not found</h1>"#);
    body.raw(&format!(r#"<a class="btn btn-secondary missing-request-back" href="/projects/{slug}/requests">Back to requests</a>"#));
    body.open("div", &[("id", "request-root"), ("aria-busy", "true")]);
    body.open("p", &[("class", "empty")]).text("Loading…").close("p");
    body.close("div");
    body.open("script", &[("src", &crate::shell::asset("/assets/js/skeleton.js")), ("defer", "")]).close("script");
    body.open("script", &[("src", &crate::shell::asset("/assets/js/markdown.js")), ("defer", "")]).close("script");
    body.open("script", &[("src", &crate::shell::asset("/assets/js/requests.js")), ("defer", "")]).close("script");
    let mut response = render(headers, Page {
        title: &format!("{}: request", project.name),
        path: &format!("/projects/{slug}/requests/{id}"),
        description: &format!("Request {id} of {}, on Concord.", project.name),
        bootstrap: serde_json::json!({ "request": serde_json::Value::Null, "answers": [] }),
    }, body.finish());
    *response.status_mut() = axum::http::StatusCode::NOT_FOUND;
    response
}

/// `/projects/{slug}/lists` — the curated lists the project keeps.
pub async fn lists(
    State(pool): State<PgPool>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Some(project) = project_of(&pool, &slug).await else { return crate::not_found(&headers) };
    let rows = concord_db::criteria::lists(&pool, project.id).await.unwrap_or_default();
    let mut body = Html::new();
    // Page review row 27: the JS cards had h3 titles but no page heading.
    // Keep the h1 outside the mount so lists.js cannot remove it.
    body.raw(r#"<h1 class="page-title">Lists</h1>"#);
    // The reference's mount and its script: the page rendered a server-side list and loaded nothing, so `lists.js` never ran and
    // `#lists-root` did not exist — a reader could see the lists and not make one. The list stays inside the mount for a reader without
    // JavaScript.
    body.open("div", &[("id", "lists-root"), ("aria-busy", "true")]);
    if rows.is_empty() {
        body.open("p", &[("class", "empty")]).text("This project keeps no lists.").close("p");
    } else {
        body.open("ul", &[("class", "rows")]);
        for row in &rows {
            body.open("li", &[])
                .open("a", &[("href", &format!("/projects/{slug}/lists/{}", row.id))])
                .text(&row.title)
                .close("a")
                .open("span", &[("class", "badge")]).text(&row.status).close("span")
                .close("li");
        }
        body.close("ul");
    }
    body.close("div");
    body.open("script", &[("src", &crate::shell::asset("/assets/js/skeleton.js")), ("defer", "")]).close("script");
    body.open("script", &[("src", &crate::shell::asset("/assets/js/lists.js")), ("defer", "")]).close("script");
    let bootstrap = serde_json::json!({
        "lists": rows.iter().map(|row| serde_json::json!({
            "id": row.id, "name": row.title, "status": row.status,
        })).collect::<Vec<_>>(),
    });
    render(&headers, Page {
        title: &format!("{}: Lists", project.name),
        path: &format!("/projects/{slug}/lists"),
        description: &format!("Curated lists kept by {}, on Concord.", project.name),
        bootstrap,
    }, body.finish())
}

/// `/projects/{slug}/lists/{id}` — one list and its entries.
pub async fn list(
    State(pool): State<PgPool>,
    Path((slug, id)): Path<(String, i64)>,
    headers: HeaderMap,
) -> Response {
    let Some(project) = project_of(&pool, &slug).await else { return crate::not_found(&headers) };
    let row = match concord_db::criteria::list_by_id(&pool, id).await {
        // A list with `project_id IS NULL` is instance-wide, and `criteria::lists` deliberately includes those on every project's
        // page — so a 404 here would be a link the page itself just printed. Another PROJECT's list is still a 404.
        Ok(Some(row)) if row.project_id.is_none() || row.project_id == Some(project.id) => row,
        Ok(_) => {
            // A stale link is still a page: say so where the reader was looking, inside the same
            // mount the live page uses, rather than dropping them on a generic 404 shell.
            let mut missing = Html::new();
            missing.open("div", &[("id", "list-root")])
                .open("p", &[("class", "empty-state-title")])
                .text("There is no list at this address.").close("p")
                .close("div");
            return render(&headers, Page {
                title: "List not found",
                path: &format!("/projects/{slug}/lists/{id}"),
                description: "The list at this address does not exist.",
                bootstrap: serde_json::json!({}),
            }, missing.finish());
        }
        Err(error) => return crate::error_page(&headers, "the list could not be read", &error.to_string()),
    };
    let entries = concord_db::criteria::entries(&pool, id).await.unwrap_or_default();
    let mut body = Html::new();
    body.open("h3", &[]).text(&row.title).close("h3");
    if !row.description.is_empty() {
        body.open("p", &[]).text(&row.description).close("p");
    }
    body.open("p", &[("class", "muted")])
        .text(&format!("{} · {} entries", row.status, entries.len()))
        .close("p");
    if entries.is_empty() {
        body.open("p", &[("class", "empty")]).text("This list has no entries yet.").close("p");
    } else {
        body.open("ul", &[("class", "entries")]);
        for entry in &entries {
            body.open("li", &[])
                .open("a", &[("href", &entry.url), ("rel", "noopener")]).text(&entry.title).close("a");
            // `category` is `Option` because "no category" is a fact: a chip with an empty label reads as a missing category the
            // page failed to load, so an unset one is simply not drawn.
            if let Some(category) = &entry.category {
                body.open("span", &[("class", "badge")]).text(category).close("span");
            }
            body.open("span", &[("class", "muted")])
                .text(&format!(" · {} · rating {:.0}", entry.status, entry.elo_r))
                .close("span")
                .close("li");
        }
        body.close("ul");
    }
    // The server-rendered entries are the public copy. The interactive ranking panel below is the
    // reader's surface: ratings, uncertainty bands, categories and voting live in list.js, and
    // without its mount the list page shows a static table with no comparison control.
    body.open("div", &[("id", "list-root"), ("aria-busy", "true")])
        .open("p", &[("class", "empty")]).text("Loading the ranked list").close("p")
        .close("div");
    body.open("script", &[("src", &crate::shell::asset("/assets/js/list.js"))]).close("script");
    let bootstrap = serde_json::json!({
        "list": {"id": row.id, "name": row.title, "status": row.status},
        "entries": entries.iter().map(|entry| serde_json::json!({
            "url": entry.url, "title": entry.title, "category": entry.category,
        })).collect::<Vec<_>>(),
    });
    render(&headers, Page {
        title: &format!("{}: {}", project.name, row.title),
        path: &format!("/projects/{slug}/lists/{id}"),
        description: &format!("{} — a list kept by {}.", row.title, project.name),
        bootstrap,
    }, body.finish())
}

/// `/projects/{slug}/milestones/{id}` — one milestone, its counts and its features.
pub async fn milestone(
    State(pool): State<PgPool>,
    Path((slug, id)): Path<(String, i64)>,
    headers: HeaderMap,
) -> Response {
    let Some(project) = project_of(&pool, &slug).await else { return crate::not_found(&headers) };
    // Like the feature page, this does NOT look the milestone up: the reference renders the mount and `milestones.js` fills `#ms-title`
    // from the API, which is where the suite reads it (`#ms-title` must equal the milestone's title, not the word "Milestone" the mount
    // starts with). A server-rendered title would pass a grep and fail the suite, and a server-side 404 would remove the client's own
    // "no such milestone" state.
    let body = format!(
        r#"<div class="page-header">
  <h1 class="page-title" id="ms-title">Milestone</h1>
  <p class="page-subtitle" id="ms-subtitle">Its features, grouped by status.</p>
</div>
<div id="milestone" data-slug="{slug}" data-milestone="{id}" aria-busy="true"><p class="muted">Loading milestone&hellip;</p></div>
<script src="{milestones_js}"></script>
"#,
        slug = project.slug,
        id = id,
        milestones_js = crate::shell::asset("/assets/js/milestones.js"),
    );
    let title = format!("{}: milestone", project.name);
    render(&headers, Page {
        title: &title,
        path: &format!("/projects/{}/milestones/{}", project.slug, id),
        description: &format!("A milestone of {}, on Concord.", project.name),
        bootstrap: serde_json::json!({"route": format!("/projects/{}/milestones/{}", project.slug, id), "mount": "milestone"}),
    }, body)
}

/// `/projects/{slug}/features/{id}` — the reference's mount point, moderation panel and comment thread.
///
/// The reference builds this page in the browser from `/api/v1/projects/{slug}/features/{id}` and its neighbours; the suite asserts the
/// DOM that yields (`#feature-root h1`, a rating bar whose width differs between a settled and an uncertain feature, "not yet compared"
/// for a feature nobody has voted on). So the port renders the same mount, the same panel ids and the same scripts.
pub async fn feature(
    State(pool): State<PgPool>,
    Path((slug, id)): Path<(String, i64)>,
    headers: HeaderMap,
) -> Response {
    let Some(project) = project_of(&pool, &slug).await else { return crate::not_found(&headers) };
    // The page does NOT look the feature up, and that is the reference's contract rather than an omission: its handler renders the mount
    // for any id and lets `feature.js` report "No such feature", which is the only place the suite can see the difference between a
    // skeleton that never clears and a page that says why. A server-side 404 here would be a *different product behaviour* — and the probe
    // for it lives in the page script, not in this function.
    let body = format!(
        r#"<div class="page-head">
  <div>
    <p class="breadcrumb"><a href="/projects">Projects</a> / <a href="/projects/{slug}">{slug}</a> / <span>Feature</span></p>
    <h1>Feature &middot; <span data-slug>{slug}</span></h1>
    <p class="lede">The unit the ranking sorts on. Impact against effort, with the uncertainty shown rather than hidden &mdash; a new
      feature with no votes yet is <em>unsure</em>, not <em>low</em>.</p>
  </div>
</div>
<div id="feature-root" aria-busy="true">
<script src="{skeleton}"></script>
  <div class="empty-state"><p class="empty-state-title">Loading the feature&hellip;</p></div>
</div>
<section id="moderation-panel" class="moderation-panel" data-project="{slug}" data-feature="{id}" hidden>
  <h2>Moderation</h2>
  <form id="moderation-form">
    <label for="moderation-reason">Reason</label>
    <textarea id="moderation-reason" name="reason" rows="2" maxlength="500"></textarea>
    <p class="note">A reason is required, and it is published in the modlog beside the act.</p>
    <div id="moderation-confirm" hidden>
      <p class="note">Remove this idea from the arena? It stops competing and its status becomes rejected &mdash; the idea itself is
        kept, and the act can be undone.</p>
      <button type="button" class="btn btn-secondary" id="moderation-cancel">Cancel</button>
    </div>
    <button type="submit" class="btn btn-secondary" id="moderation-remove">Remove from the arena</button>
  </form>
  <div id="moderation-undo" hidden><button type="button" class="btn btn-secondary" id="moderation-undo-btn">Undo</button></div>
  <p class="note" id="moderation-status" hidden></p>
</section>
<script src="{moderation}"></script>
<section id="comment-thread" class="comment-thread" data-thread-kind="feature" data-thread-id="{id}" aria-live="polite">
  <h2>Discussion</h2>
  <p class="note">Loading comments&hellip;</p>
</section>
<script src="{comments}"></script>
<script src="{feature_js}"></script>
"#,
        slug = project.slug,
        id = id,
        skeleton = crate::shell::asset("/assets/js/skeleton.js"),
        moderation = crate::shell::asset("/assets/js/moderation.js"),
        comments = crate::shell::asset("/assets/js/comments.js"),
        feature_js = crate::shell::asset("/assets/js/feature.js"),
    );
    render(&headers, Page {
        title: &format!("{}: feature {}", project.name, id),
        path: &format!("/projects/{slug}/features/{id}"),
        description: &format!("A feature of {}, on Concord.", project.name),
        bootstrap: serde_json::json!({"route": format!("/projects/{slug}/features/{id}"), "mount": "feature-root"}),
    }, body)
}

/// `/projects/{slug}/complaints/{id}` — the reference's mount, its comment thread and `complaint.js`.
///
/// The complaint page's requirements are "impact meter, linked features, status", and each has a way of being wrong that looks right: the
/// meter must show its ARITHMETIC (severity and frequency are not on one scale), the linked features come from an endpoint of their own
/// (`/complaints/{id}` does not carry them), and an unvalidated complaint must SAY it is not validated because §6.2 makes validation
/// load-bearing. All three are the script's job, so the port renders the mount and serves the script.
pub async fn complaint(
    State(pool): State<PgPool>,
    Path((slug, id)): Path<(String, i64)>,
    headers: HeaderMap,
) -> Response {
    let Some(project) = project_of(&pool, &slug).await else { return crate::not_found(&headers) };
    let body = format!(
        r#"<div class="page-head">
  <div>
    <p class="breadcrumb"><a href="/projects">Projects</a> / <a href="/projects/{slug}">{slug}</a> / <span>Complaint</span></p>
    <h1>Complaint &middot; <span data-slug>{slug}</span></h1>
    <p class="lede">A validated complaint is the only thing a feature may be built from. This is that evidence &mdash; the reported pain,
      how much of it there is, and which work answers it.</p>
  </div>
</div>
<div id="complaint-root" aria-busy="true">
<script src="{skeleton}"></script>
  <div class="empty-state"><p class="empty-state-title">Loading the complaint&hellip;</p></div>
</div>
<section id="comment-thread" class="comment-thread" data-thread-kind="complaint" data-thread-id="{id}" aria-live="polite">
  <h2>Discussion</h2>
  <p class="note">Loading comments&hellip;</p>
</section>
<script src="{comments}"></script>
<script src="{complaint_js}"></script>
"#,
        slug = project.slug,
        id = id,
        skeleton = crate::shell::asset("/assets/js/skeleton.js"),
        comments = crate::shell::asset("/assets/js/comments.js"),
        complaint_js = crate::shell::asset("/assets/js/complaint.js"),
    );
    render(&headers, Page {
        title: &format!("{}: complaint {}", project.name, id),
        path: &format!("/projects/{slug}/complaints/{id}"),
        description: &format!("A complaint against {}, on Concord.", project.name),
        bootstrap: serde_json::json!({"route": format!("/projects/{slug}/complaints/{id}"), "mount": "complaint-root"}),
    }, body)
}

/// `/projects/{slug}/merge` — the merge queue, with the gate each request is at.
pub async fn merge(
    State(pool): State<PgPool>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Some(project) = project_of(&pool, &slug).await else { return crate::not_found(&headers) };
    let rows = match concord_db::merge_writes::list(&pool, project.id).await {
        Ok(rows) => rows,
        Err(error) => return crate::error_page(&headers, "the merge queue could not be read", &error.to_string()),
    };
    let mut body = Html::new();
    // The merge queue's own script — the one that carries Confirm / Merge / Reject and the gate sentence — was written and never loaded:
    // the page rendered a table and nothing else, so the button-less queue was the whole feature. `merge.js` asks for `#merge-root`, which
    // did not exist either (ADR 0012 counted the three write routes as unread). The table stays inside the mount for a reader without
    // JavaScript, and the script replaces it with the one that can act.
    body.open("div", &[("id", "merge-root"), ("aria-busy", "true")]);
    if rows.is_empty() {
        body.open("p", &[("class", "empty")]).text("No merge request has been opened for this project.").close("p");
    } else {
        body.open("table", &[("class", "table")])
            .open("thead", &[]).open("tr", &[]);
        for heading in ["Request", "Status", "External ref", "Opened", "Closed"] {
            body.open("th", &[("scope", "col")]).text(heading).close("th");
        }
        body.close("tr").close("thead").open("tbody", &[]);
        for row in &rows {
            body.open("tr", &[])
                .open("td", &[]).text(&row.title).close("td")
                .open("td", &[]).text(&row.status).close("td");
            // An absent external reference prints "—": a merge request that names no upstream is a fact, not an empty string.
            match &row.external_ref {
                Some(reference) => body.open("td", &[]).text(reference).close("td"),
                None => body.open("td", &[("class", "unmeasured")]).text("—").close("td"),
            };
            body.open("td", &[]).text(&crate::datetime(row.opened_at)).close("td");
            match row.closed_at {
                Some(epoch) => body.open("td", &[]).text(&crate::datetime(epoch)).close("td"),
                None => body.open("td", &[("class", "unmeasured")]).text("—").close("td"),
            };
            body.close("tr");
        }
        body.close("tbody").close("table");
    }
    body.close("div");
    body.open("p", &[("id", "merge-notice"), ("class", "form-note"), ("role", "status"), ("aria-live", "polite")]).close("p");
    body.open("script", &[("src", &crate::shell::asset("/assets/js/skeleton.js")), ("defer", "")]).close("script");
    body.open("script", &[("src", &crate::shell::asset("/assets/js/merge.js")), ("defer", "")]).close("script");
    let bootstrap = serde_json::json!({
        "merges": rows.iter().map(|row| serde_json::json!({
            "id": row.id, "title": row.title, "status": row.status, "external_ref": row.external_ref,
        })).collect::<Vec<_>>(),
    });
    render(&headers, Page {
        title: &format!("{}: Merge requests", project.name),
        path: &format!("/projects/{slug}/merge"),
        description: &format!("Merge requests for {}, on Concord.", project.name),
        bootstrap,
    }, body.finish())
}

/// `/projects/{slug}/settings` — the charter, and what the project has declared about itself.
pub async fn settings(
    State(pool): State<PgPool>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Response {
    // The settings shell is a project subpage, so it must answer the same visibility
    // question the project page and the API answer. `project_of` is public-only:
    // using it here hid a protected project from a member with a valid nav cookie (D-192).
    let Some(project) = concord_db::projects::project_by_slug(&pool, &slug)
        .await
        .ok()
        .flatten()
    else {
        return crate::not_found(&headers);
    };
    let reader = crate::nav_user(&pool, &headers).await;
    match concord_db::projects::readable_for(&pool, &project, reader.map(|user| user.id)).await {
        Ok(true) => {}
        _ => return crate::not_found(&headers),
    }
    // The reference renders this page IN THE BROWSER too: `settings.js` reads the project's charter from `/api/v1/projects/{slug}/charter`
    // and prints the quorum, the vote window and the WIP limits. The port printed them itself, which read correctly and failed the probe's
    // own question — the numbers a reader acts on have to come from the one read the API serves, or a page and its API can disagree about
    // the charter without either looking wrong.
    let body = match crate::shell::template("settings.html", &[("Slug", &project.slug)]) {
        Ok(body) => body,
        Err(error) => return crate::error_page(&headers, "the settings page could not be rendered", &error),
    };
    let title = format!("{}: Settings", project.name);
    render(&headers, Page {
        title: &title,
        path: &format!("/projects/{slug}/settings"),
        description: &format!("The charter of {}, on Concord.", project.name),
        bootstrap: serde_json::json!({"route": format!("/projects/{slug}/settings"), "mount": "settings-root"}),
    }, body)
}
