//! The last eight pages: the ranking loop's two halves, the contribution feed, curation, notifications, and the two auth forms.
//!
//! The two ranking pages are the ones with a contract written down in the reference's own tests, and it is worth restating because both
//! halves are easy to get wrong in a way that looks fine:
//!
//! * **`/rank` offers a PAIR and five outcomes**, and posts the vote. It is the half of the loop that produces data.
//! * **`/ranking` presents the order the API already returned**, showing `pain_score`, `strategic_weight`, `priority_score` and
//!   `elo_rd` — the components and the uncertainty. It must NOT re-sort: the score already folds in pain and strategic weight, so a
//!   client-side sort by rating would show an order the forge never concluded. `priorities::feature_priorities` returns them in the
//!   API's order and this module does not touch that order.
//!
//! The auth pages are forms and nothing else — they post to the API's own routes, because a second place that knows how to log someone in
//! is a second place that can get it wrong.

use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    response::Response,
};
use serde::Deserialize;
use sqlx::PgPool;

use crate::html::Html;
use crate::{render, Page};

/// The five outcomes a vote can carry, in the order the reference offers them. `skip` and `neither` are not the same act: one says
/// "I cannot judge this pair", the other says "neither is what we should do", and the store records them differently.
pub const OUTCOMES: [(&str, &str); 5] = [
    ("a", "A"),
    ("b", "B"),
    ("both", "Both"),
    ("neither", "Neither"),
    ("skip", "Skip — I cannot judge this"),
];

/// `/projects/{slug}/rank` — one pair, five outcomes.
pub async fn rank(
    State(pool): State<PgPool>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Some(project) = readable_project(&pool, &slug).await else { return crate::not_found(&headers) };
    // `rank.js` fetches a pair and draws `.rank-card`s; the suite asserts two of them, that each card's link names THAT card's feature id,
    // and that a vote posted from beside the link still records. None of that is visible to a server-rendered page, and the server-rendered
    // version this replaces passed `probe_pages.py` while every one of those assertions failed.
    let body = format!(
        r#"<div class="page-head">
  <div>
    <p class="breadcrumb"><a href="/projects">Projects</a> / <span data-slug>{slug}</span></p>
    <h1>Rank features &middot; <span data-slug>{slug}</span></h1>
    <p class="lede">One pair at a time. Comparing three or more at once is a different and much worse question &mdash; people can hold a
      preference between two things and have no meaningful ordering among seven.</p>
  </div>
  <a class="btn" href="/projects/{slug}/ranking">See the ranking</a>
</div>
<div id="rank-root" aria-busy="true">
<script src="{skeleton}"></script>
  <div class="empty-state"><p class="empty-state-title">Loading a comparison&hellip;</p></div>
</div>
<div id="rank-progress" class="rank-progress" hidden>
  <p><strong data-cast>0</strong> comparisons cast. <span data-remaining></span></p>
</div>
<script src="{rank_js}"></script>
"#,
        slug = project.slug,
        skeleton = crate::shell::asset("/assets/js/skeleton.js"),
        rank_js = crate::shell::asset("/assets/js/rank.js"),
    );
    let title = format!("{}: rank features", project.name);
    render(&headers, Page {
        title: &title,
        path: &format!("/projects/{}/rank", project.slug),
        description: &format!("Compare features of {}, one pair at a time.", project.name),
        bootstrap: serde_json::json!({"route": format!("/projects/{}/rank", project.slug), "mount": "rank-root"}),
    }, body)
}

/// `/projects/{slug}/ranking` — the reference's ranking mount, with standing decided on the SERVER.
///
/// `data-can-moderate` is the whole reason this page needs a session: `ranking.js` emits a "Moderate" link only when the attribute says
/// true, and the suite asserts both directions (an anonymous reader gets no control, a reviewer gets one on every row). Deciding it here
/// from the same pair of axes the routes enforce — instance trust OR the project's reviewer role — is what keeps the page from offering a
/// control the API would refuse.
pub async fn ranking(
    State(pool): State<PgPool>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Some(project) = readable_project(&pool, &slug).await else { return crate::not_found(&headers) };
    let can_moderate = match crate::nav_user(&pool, &headers).await {
        Some(user) => concord_db::moderation::may_moderate(&pool, project.id, user.id, moderation_trust_min())
            .await
            .unwrap_or(false),
        None => false,
    };
    let body = format!(
        r#"<div class="page-head">
  <div>
    <p class="breadcrumb"><a href="/projects">Projects</a> / <span data-slug>{slug}</span></p>
    <h1>Ranking &middot; <span data-slug>{slug}</span></h1>
    <p class="lede">The order below is what the forge concluded, and it is public. Reading it needs no account; casting the votes that
      produced it does.</p>
  </div>
  <a class="btn btn-primary" href="/projects/{slug}/rank">Cast more votes</a>
</div>
<p class="table-scroll-hint">The ranking table scrolls sideways on narrow screens.</p>
<div id="ranking-root" aria-busy="true" data-can-moderate="{can_moderate}">
<script src="{skeleton}"></script>
  <div class="empty-state"><p class="empty-state-title">Loading the ranking&hellip;</p></div>
</div>
<script src="{ranking_js}"></script>
"#,
        slug = project.slug,
        can_moderate = if can_moderate { "true" } else { "false" },
        skeleton = crate::shell::asset("/assets/js/skeleton.js"),
        ranking_js = crate::shell::asset("/assets/js/ranking.js"),
    );
    let title = format!("{}: ranking", project.name);
    render(&headers, Page {
        title: &title,
        path: &format!("/projects/{}/ranking", project.slug),
        description: &format!("The feature ranking of {}, on Concord.", project.name),
        bootstrap: serde_json::json!({
            "route": format!("/projects/{}/ranking", project.slug),
            "mount": "ranking-root",
            "can_moderate": can_moderate,
        }),
    }, body)
}

/// The project a page may show: public, or nothing.
async fn readable_project(pool: &PgPool, slug: &str) -> Option<concord_db::projects::Project> {
    let project = concord_db::projects::project_by_slug(pool, slug).await.ok().flatten()?;
    if project.visibility != "public" {
        return None;
    }
    Some(project)
}

/// `CONCORD_MOD_TRUST_MIN`, default 1 — the same threshold the API's moderation routes read.
fn moderation_trust_min() -> i32 {
    std::env::var("CONCORD_MOD_TRUST_MIN")
        .ok()
        .and_then(|raw| raw.parse().ok())
        .unwrap_or(1)
}


/// `/contribute` — the contributor queue: claimable work ranked by usefulness to more people.
///
/// The page and `GET /api/v1/contribute/queue` call the same ranking function, so a signed-out
/// reader and the API cannot disagree. A signed-in reader's active leases are hidden; when one
/// expires the item returns with a "you picked this before" note.
pub async fn contribute(State(pool): State<PgPool>, headers: HeaderMap) -> Response {
    let viewer = crate::nav_user(&pool, &headers).await;
    let (items, pool_size) = match concord_db::contributor_queue::queue(&pool, viewer.as_ref().map(|user| user.id), 50).await {
        Ok(result) => result,
        Err(error) => return crate::error_page(&headers, "the contributor queue could not be read", &error.to_string()),
    };
    let signed_in = viewer.is_some();
    let leases = match viewer.as_ref() {
        Some(user) => match concord_db::contributor_queue::active_leases(&pool, user.id).await {
            Ok(leases) => leases,
            Err(error) => return crate::error_page(&headers, "your active leases could not be read", &error.to_string()),
        },
        None => Vec::new(),
    };
    let prefs = match viewer.as_ref() {
        Some(user) => concord_db::contributor_queue::preferences(&pool, user.id).await.unwrap_or_default(),
        None => concord_db::contributor_queue::Preferences::default(),
    };
    let report = concord_db::contributor_queue::retention(&pool).await.ok();
    let mut body = Html::new();
    body.open("div", &[("class", "page-head")])
        .open("div", &[("class", "page-head-main")])
        .open("span", &[("class", "page-eyebrow")]).text("Help out").close("span")
        .open("h1", &[("class", "page-title-lg")]).text("Contribute").close("h1")
        .open("p", &[("class", "page-lede")])
        .text("Open work ranked by who it helps most. Pick an issue and it leaves your list for its lease period; if you forget, the lease expires and it comes back.")
        .close("p")
        .close("div")
        .close("div");
    if let Some(report) = report {
        if report.claims_total > 0 {
            body.open("p", &[("class", "muted small"), ("data-queue-retention", "1")])
                .text(&format!(
                    "Claim outcomes: {} claim(s), {} active, {} shipped, {} expired unused.",
                    report.claims_total, report.active, report.converted, report.expired_unused
                ))
                .close("p");
        }
    }
    if signed_in && !leases.is_empty() {
        body.open("h2", &[("class", "section-title")]).text("Your active leases").close("h2");
        body.open("div", &[("class", "rows"), ("id", "active-leases")]);
        for lease in &leases {
            let key = format!("{}:{}", lease.project_slug, lease.id);
            let id_text = lease.id.to_string();
            let renew_attrs = [
                ("type", "button"),
                ("class", "btn"),
                ("data-lease-renew", "1"),
                ("data-lease-kind", lease.kind.as_str()),
                ("data-lease-project", lease.project_slug.as_str()),
                ("data-lease-id", id_text.as_str()),
            ];
            let release_attrs = [
                ("type", "button"),
                ("class", "btn btn-ghost"),
                ("data-lease-release", "1"),
                ("data-lease-kind", lease.kind.as_str()),
                ("data-lease-project", lease.project_slug.as_str()),
                ("data-lease-id", id_text.as_str()),
            ];
            body.open("div", &[("class", "card"), ("data-lease-card", &key)]);
            body.open("div", &[("class", "card-title")]).text(lease.title.as_str()).close("div");
            body.open("p", &[("class", "muted small")]).text(&format!(
                "{} — {} — ends {}",
                lease.project_name, lease.kind,
                crate::datetime(lease.expires_at)
            )).close("p");
            body.open("button", &renew_attrs).text("Renew").close("button");
            body.open("button", &release_attrs).text("Release").close("button");
            body.open("span", &[("class", "meta-item"), ("data-lease-status", &key)]).close("span");
            body.close("div");
        }
        body.close("div");
    }
    if signed_in {
        let interests_value = prefs.interests.join(", ");
        let languages_value = prefs.languages.join(", ");
        body.open("form", &[("class", "card"), ("id", "contributor-preferences")])
            .open("h2", &[("class", "section-title")]).text("What do you want to see?").close("h2")
            .open("label", &[("for", "pref-interests")]).text("Interests (project tags, comma separated)").close("label")
            .open("input", &[("id", "pref-interests"), ("name", "interests"), ("value", &interests_value), ("placeholder", "rust, cli, testing")]).close("input")
            .open("label", &[("for", "pref-languages")]).text("Languages (comma separated)").close("label")
            .open("input", &[("id", "pref-languages"), ("name", "languages"), ("value", &languages_value), ("placeholder", "rust, python")]).close("input")
            .open("button", &[("type", "submit"), ("class", "btn")]).text("Save preferences").close("button")
            .open("span", &[("class", "meta-item"), ("data-prefs-status", "1")]).close("span")
            .close("form");
    }
    if items.is_empty() {
        body.open("p", &[("class", "empty")])
            .text("No project is offering work right now. Items appear when a project moves a feature to ready or in progress and nobody holds its lease.")
            .close("p");
    } else {
        body.open("p", &[("class", "muted small")])
            .text(&format!(
                "{} ranked items from {} open candidates{}.",
                items.len(),
                pool_size,
                if signed_in { "; your active claims are hidden" } else { "" }
            ))
            .close("p");
        body.open("div", &[("id", "queue-items"), ("class", "grid-responsive-2 rows")]);
        for (index, item) in items.iter().enumerate() {
            body.open("div", &[("class", "card"), ("data-queue-item", &item.id.to_string())]);
            body.open("div", &[("class", "pill-row")])
                .open("span", &[("class", "badge badge-slate")]).text(&format!("#{}", index + 1)).close("span")
                .open("span", &[("class", "badge badge-indigo")]).text(item.project_name.as_str()).close("span")
                .open("span", &[("class", "badge badge-amber")]).text(item.status.as_str()).close("span");
            if !item.difficulty.is_empty() {
                body.open("span", &[("class", "badge badge-purple")]).text(&format!("difficulty {}", item.difficulty)).close("span");
            }
            if let Some(minutes) = item.time_budget_minutes {
                body.open("span", &[("class", "badge badge-slate")]).text(&format!("{minutes} min")).close("span");
            }
            if item.needs_mentor {
                body.open("span", &[("class", "badge badge-emerald")]).text("mentor offered").close("span");
            }
            body.close("div");
            body.open("div", &[("class", "card-title")]);
            if item.kind == "complaint" {
                body.open("a", &[("href", &format!("/projects/{}#complaints", item.project_slug))])
                    .text(item.title.as_str()).close("a");
            } else {
                body.open("a", &[("href", &format!("/projects/{}/features/{}", item.project_slug, item.id))])
                    .text(item.title.as_str()).close("a");
            }
            body.close("div");
            body.open("p", &[("class", "muted small")]).text(item.why.as_str()).close("p");
            if item.previously_claimed {
                body.open("p", &[("class", "small")])
                    .text("You picked this before — its lease ended, so it is available again.")
                    .close("p");
            }
            if signed_in {
                body.open("button", &[
                    ("type", "button"),
                    ("class", "btn"),
                    ("data-queue-claim", &item.id.to_string()),
                    ("data-queue-kind", item.kind.as_str()),
                    ("data-queue-project", item.project_slug.as_str()),
                ]).text(&format!("Claim for {} days", item.lease_days)).close("button");
                body.open("span", &[("class", "meta-item"), ("data-queue-status", &item.id.to_string())]).close("span");
            } else {
                body.open("a", &[("class", "btn"), ("href", "/login")]).text("Sign in to claim").close("a");
            }
            body.close("div");
        }
        body.close("div");
    }
    if !signed_in {
        body.open("p", &[("class", "muted")])
            .text("Sign in to claim work; a claim is a 14-day lease and does not change the board.")
            .close("p");
    }
    let scripts = format!(
        r#"<script src="{}" defer></script>"#,
        crate::shell::asset("/assets/js/contribute-queue.js")
    );
    body.raw(&scripts);
    let bootstrap = serde_json::json!({
        "route": "/contribute",
        "queue": items.iter().map(|item| serde_json::json!({
            "project": item.project_slug,
            "project_name": item.project_name,
            "id": item.id,
            "title": item.title,
            "score": item.score,
            "project_relevance": item.project_relevance,
            "issue_relevance": item.issue_relevance,
            "previously_claimed": item.previously_claimed,
        })).collect::<Vec<_>>(),
    });
    render(&headers, Page {
        title: "Contribute",
        path: "/contribute",
        description: "Work you could pick up, ranked by who it helps most.",
        bootstrap,
    }, body.finish())
}

/// `/curation` — the moderation queue, which is empty for a reader who is not a curator.
pub async fn curation(State(pool): State<PgPool>, headers: HeaderMap) -> Response {
    let filter = concord_db::curation::Filter::default();
    let page = match concord_db::curation::list(&pool, &filter).await {
        Ok(page) => page,
        Err(error) => return crate::error_page(&headers, "the curation queue could not be read", &error.to_string()),
    };
    let mut body = Html::new();
    // Page review row 12: the page had no h1 and mislabelled an all-states read as pending work
    // while the loaded cards were applied acts. Name the log for what it is.
    body.open("div", &[("class", "page-head")])
        .open("div", &[("class", "page-head-main")])
        .open("span", &[("class", "page-eyebrow")]).text("Review").close("span")
        .open("h1", &[("class", "page-title-lg")]).text("Curation").close("h1")
        .open("p", &[("class", "page-lede")])
        .text("The curation log. Filters and votes are for signed-in curators; the list opens on work you have not acted on.")
        .close("p")
        .close("div")
        .close("div");
    // Anonymous callers see the queue's size and no rows: the read is what a curator uses, and a page that shows proposed deletions to
    // everyone is a page that turns a queue into a rumour.
    // `curation::list` is cursor-paginated: it answers a page of items and whether there is more, not a total. The page prints what it
    // actually knows — "at least this many, and whether another page follows" — rather than inventing a count the read cannot give.
    body.open("p", &[("class", "muted")])
        .text(&match (page.items.len(), !page.next_cursor.is_empty()) {
            (0, _) => "Nothing is in the curation log.".to_string(),
            (shown, false) => format!("{} {} in the curation log.", shown, if shown == 1 { "item" } else { "items" }),
            (shown, true) => format!("{} {} shown, and more follow.", shown, if shown == 1 { "item" } else { "items" }),
        })
        .close("p");
    if page.items.is_empty() {
        body.open("p", &[("class", "empty")]).text("The queue is empty.").close("p");
    }
    // The readable queue above is a server-rendered public notice. The interactive queue below is
    // the curator's surface: without its mount and script a reader can see the count but cannot
    // filter, consent, or undo. The script fetches the same projection the count came from.
    body.open("div", &[("id", "curation-root"), ("aria-busy", "true")])
        .open("div", &[("class", "curation-filters")])
        .open("label", &[("for", "curation-kind")]).text("Kind ").close("label")
        .open("select", &[("id", "curation-kind")])
        .open("option", &[("value", "")]).text("All kinds").close("option")
        .open("option", &[("value", "taxonomy")]).text("Taxonomy").close("option")
        .open("option", &[("value", "strategy")]).text("Strategy").close("option")
        .open("option", &[("value", "act")]).text("Moderation acts").close("option")
        .close("select")
        .open("label", &[("for", "curation-state")]).text("State ").close("label")
        .open("select", &[("id", "curation-state")])
        .open("option", &[("value", "")]).text("Open queue").close("option")
        .open("option", &[("value", "pending")]).text("Waiting for review").close("option")
        .open("option", &[("value", "ratified")]).text("Ratified").close("option")
        .open("option", &[("value", "all")]).text("All states").close("option")
        .close("select")
        .close("div")
        .open("label", &[("for", "curation-unvoted")]).text("Hide my own work and votes ").close("label")
        .open("input", &[("type", "checkbox"), ("id", "curation-unvoted"), ("checked", "checked")]).close("input")
.open("input", &[("type", "search"), ("id", "curation-q"), ("placeholder", "Search the queue")]).close("input")
        .open("ul", &[("id", "curation-list"), ("class", "curation-list")]).close("ul")
        .open("button", &[("id", "curation-more"), ("type", "button"), ("hidden", "hidden")])
        .text("Show more").close("button")
        .open("p", &[("id", "curation-status"), ("class", "muted"), ("aria-live", "polite")]).close("p")
        .close("div");
    body.open("script", &[("src", &crate::shell::asset("/assets/js/curation.js"))]).close("script");
    let bootstrap = serde_json::json!({
        "route": "/curation",
        "shown": page.items.len(),
        "more": !page.next_cursor.is_empty(),
    });
    render(&headers, Page {
        title: "Curation",
        path: "/curation",
        description: "The moderation queue.",
        bootstrap,
    }, body.finish())
}

/// `/notifications` — the reader's own inbox, and a page that must say "sign in" rather than pretend it is empty.
pub async fn notifications(State(pool): State<PgPool>, headers: HeaderMap) -> Response {
    let reader = crate::nav_user(&pool, &headers).await;
    let unread = match &reader {
        Some(user) => concord_db::notifications::count_unread(&pool, user.id).await.ok().filter(|n| *n > 0),
        None => None,
    };
    let body = if reader.is_none() {
        // An inbox is not public. Say so rather than printing an empty list that looks like "you have no notifications".
        // Page review row 4: the old gate was 61 characters of main text with no h1 and a bare
        // text link. Name the only two kinds the spec permits (feature_removed,
        // complaint_rejected) instead of inventing activity the product does not produce.
        let mut anonymous = Html::new();
        anonymous.open("div", &[("class", "page-head")])
            .open("div", &[])
            .open("p", &[("class", "breadcrumb")]).text("Your inbox").close("p")
            .open("h1", &[]).text("Notifications").close("h1")
            .open("p", &[("class", "lede")]).text("Decisions on your contributions, in one place.").close("p")
            .close("div")
            .close("div")
            .open("div", &[("class", "empty-state")])
            .open("p", &[("class", "empty-state-title")]).text("This inbox is private.").close("p")
            .open("p", &[("class", "muted")])
            .text("Sign in to see the only two notices Concord sends: an idea removed by a moderator, or a complaint rejected. Each carries the reason. Looking never marks them read — only the control does.")
            .close("p")
            .open("p", &[]).open("a", &[("href", "/login"), ("class", "btn btn-primary")]).text("Sign in").close("a").close("p")
            .close("div");
        anonymous.finish()
    } else {
        format!(r#"<div class="page-head"><div>
  <p class="breadcrumb">Your inbox</p>
  <h1>Notifications</h1>
  <p class="lede">Decisions on your contributions. Looking does not mark them read; only the control does.</p>
</div></div>
<div id="notifications-root" aria-busy="true">
<script src="{skeleton}"></script>
  <div class="empty-state"><p class="empty-state-title">Loading your inbox&hellip;</p></div>
</div>
<script src="{js}"></script>
"#,
            skeleton = crate::shell::asset("/assets/js/skeleton.js"),
            js = crate::shell::asset("/assets/js/notifications.js"))
    };
    let bootstrap = serde_json::json!({"route": "/notifications", "mount": "notifications-root"});
    crate::render_with_unread(&headers, Page {
        title: "Notifications",
        path: "/notifications",
        description: "Your notifications.",
        bootstrap,
    }, body, unread)
}

/// `/login?next=…`
#[derive(Debug, Default, Deserialize)]
pub struct LoginQuery {
    #[serde(default)]
    pub next: String,
}

/// `/projects/new` — the intent first, the form second.
///
/// Every other creation surface on the internet starts with the form, and the note this roadmap follows names the cost: a blank
/// repository form invites a 74th project that duplicates the 12th. So this page asks the question in the order the problem exists —
/// *what are you trying to build?* — and answers it from the catalogue before the name and slug fields are reached.
///
/// Two decisions worth stating:
///
/// * **The answer is not written on the server.** `GET /api/v1/similar/project` is the shipped semantic route (embedder, score bands,
///   `has_duplicate`); re-deriving an answer here would be the second implementation of one rule this port has removed twice already.
///   The page renders the question and the mount, and `new-project.js` fills it.
/// * **An empty answer is a sentence, not a suggestion.** When nothing matches, the page says so and names how many projects were looked
///   at. An intent router that always produces a "closest" project teaches people to trust a wrong answer, so the client refuses to
///   invent one — and there is a browser test for exactly that.
pub async fn new_project(headers: HeaderMap) -> Response {
    let mut html = Html::new();
    // Page review row 9: this is a form for a project that does not exist yet, so it must not
    // inherit the tab strip of a project slug called "new".
    html.open("h1", &[]).text("Start a project").close("h1")
        .open("p", &[("class", "muted")])
        .text("Say what you are trying to build. Concord tells you what is already here before you make another one.")
        .close("p")
        .open("div", &[("class", "card mb-6")])
        .open("label", &[("for", "intent")]).text("What are you trying to build?").close("label")
        .void("input", &[("type", "text"), ("id", "intent"), ("name", "intent"),
                         ("placeholder", "A CLI tool that converts CSV files to Parquet"),
                         ("autocomplete", "off")])
        // `aria-live` because the answer arrives while the reader is typing: a region that changes silently is invisible to a screen
        // reader, and this one is the page's whole point.
        .open("div", &[("id", "intent-results"), ("aria-live", "polite")]).close("div")
        .close("div")
        .open("form", &[("id", "create-form"), ("class", "auth-form")])
        .open("label", &[("class", "auth-label"), ("for", "name")]).text("Name").close("label")
        .void("input", &[("class", "auth-input"), ("type", "text"), ("id", "name"), ("name", "name"), ("required", "required")])
        .open("label", &[("class", "auth-label"), ("for", "slug")]).text("Slug").close("label")
        .void("input", &[("class", "auth-input"), ("type", "text"), ("id", "slug"), ("name", "slug"),
                         ("placeholder", "lowercase-with-dashes"), ("required", "required")])
        .open("label", &[("class", "auth-label"), ("for", "description")]).text("One line about it").close("label")
        .void("input", &[("class", "auth-input"), ("type", "text"), ("id", "description"), ("name", "description")])
        .open("button", &[("type", "submit"), ("class", "btn btn-primary auth-submit")]).text("Create project").close("button")
        .close("form")
        .open("p", &[("id", "create-status"), ("class", "muted"), ("aria-live", "polite")]).close("p");
    // The script goes after the markup it fills, and by URL rather than inline: `shell::asset` is what puts the content hash on it, so a
    // changed script is a changed URL and no reader is served a cached one.
    let body = format!(r#"{html}<script src="{}"></script>"#,
                       crate::shell::asset("/assets/js/new-project.js"), html = html.finish());
    render(&headers, Page {
        title: "Start a project",
        path: "/projects/new",
        description: "Start a project on Concord — after seeing what already exists.",
        bootstrap: serde_json::json!({"route": "/projects/new", "mount": "intent-results"}),
    }, body)
}

/// `/login` — the form, and the reason every failure answers the same way.
pub async fn login(Query(request): Query<LoginQuery>, headers: HeaderMap) -> Response {
    let next = if request.next.starts_with('/') { request.next.as_str() } else { "/" };
    let mut body = Html::new();
    // Page review row 2: the auth stylesheet was shipped but every selector in it was
    // dead — this handler emitted a bare h2, labels, inputs and button. Wire the
    // existing classes instead of writing a second form style. The candidate DOM,
    // injected into the live page, took the input 1120x21 -> 350x46 and the submit
    // button from flat grey 1120x21 to filled indigo 350x37.
    body.open("div", &[("class", "auth-page")])
        .open("div", &[("class", "auth-card")])
        .open("h1", &[("class", "auth-title")]).text("Sign in").close("h1")
        .open("form", &[("id", "login-form"), ("method", "post"), ("action", "/api/v1/auth/login"), ("class", "auth-form")])
        .void("input", &[("type", "hidden"), ("name", "next"), ("value", next)])
        .open("label", &[("class", "auth-label"), ("for", "login-username")]).text("Username").close("label")
        .void("input", &[("class", "auth-input"), ("type", "text"), ("id", "login-username"), ("name", "username"), ("autocomplete", "username")])
        .open("label", &[("class", "auth-label"), ("for", "login-password")]).text("Password").close("label")
        .void("input", &[("class", "auth-input"), ("type", "password"), ("id", "login-password"), ("name", "password"),
                         ("autocomplete", "current-password")])
        .open("button", &[("class", "btn btn-primary auth-submit"), ("type", "submit")]).text("Sign in").close("button")
        // auth.js writes its one message here; without this node a refused login looks like a dead button.
        .open("p", &[("id", "auth-error"), ("class", "auth-error"), ("role", "alert"), ("hidden", "hidden")]).close("p")
        .close("form")
        // The single message is the point: "no such user" and "wrong password" answer identically, so the form cannot be used to
        // discover which usernames exist. The page says so out loud rather than leaving a reader to wonder why the error is vague.
        .open("p", &[("class", "muted auth-hint")])
        .text("A wrong password and an unknown account produce the same message — that is deliberate.")
        .close("p")
        .open("p", &[("class", "auth-alt")]).open("a", &[("href", "/register")]).text("Create an account").close("a").close("p")
        .close("div")
        .close("div");
    body.open("script", &[("src", &crate::shell::asset("/assets/js/auth.js"))]).close("script");
    let bootstrap = serde_json::json!({"route": "/login", "next": next});
    render(&headers, Page {
        title: "Sign in",
        path: "/login",
        description: "Sign in to Concord.",
        bootstrap,
    }, body.finish())
}

/// `/register` — the form that turns a guest into an account, in place.
pub async fn register(headers: HeaderMap) -> Response {
    let mut body = Html::new();
    // Page review row 3: same dead auth stylesheet as /login, wired the same way so the
    // two auth pages share one design. ids and the guest-identity copy are unchanged.
    body.open("div", &[("class", "auth-page")])
        .open("div", &[("class", "auth-card")])
        .open("h1", &[("class", "auth-title")]).text("Create an account").close("h1")
        .open("form", &[("id", "register-form"), ("method", "post"), ("action", "/api/v1/auth/register"), ("class", "auth-form")])
        .open("label", &[("class", "auth-label"), ("for", "reg-username")]).text("Username").close("label")
        .void("input", &[("class", "auth-input"), ("type", "text"), ("id", "reg-username"), ("name", "username"), ("autocomplete", "username")])
        .open("label", &[("class", "auth-label"), ("for", "reg-display")]).text("Display name").close("label")
        .void("input", &[("class", "auth-input"), ("type", "text"), ("id", "reg-display"), ("name", "display_name")])
        .open("label", &[("class", "auth-label"), ("for", "reg-password")]).text("Password").close("label")
        .void("input", &[("class", "auth-input"), ("type", "password"), ("id", "reg-password"), ("name", "password"),
                         ("autocomplete", "new-password")])
        .open("button", &[("class", "btn btn-primary auth-submit"), ("type", "submit")]).text("Create account").close("button")
        .open("p", &[("id", "auth-error"), ("class", "auth-error"), ("role", "alert"), ("hidden", "hidden")]).close("p")
        .close("form")
        // Registering in place is a promise the store keeps: a guest who registers KEEPS their identity, so their votes and filings are
        // not orphaned. A reader who does not know that will assume registering starts them over.
        .open("p", &[("class", "muted auth-hint")])
        .text("If you have been reading as a guest, registering keeps your identity: your votes and filings stay yours.")
        .close("p")
        .close("div")
        .close("div");
    body.open("script", &[("src", &crate::shell::asset("/assets/js/auth.js"))]).close("script");
    let bootstrap = serde_json::json!({"route": "/register"});
    render(&headers, Page {
        title: "Create an account",
        path: "/register",
        description: "Create an account on Concord.",
        bootstrap,
    }, body.finish())
}

/// `/finder` — what Finder asks, and how the questions are chosen.
pub async fn finder(State(pool): State<PgPool>, headers: HeaderMap) -> Response {
    let projects = concord_db::projects::list_projects(&pool).await.unwrap_or_default();
    // The SAME read the finder's session uses, so the page cannot describe a dimension set the engine does not have. The ids are capped:
    // the read is one query per dimension over the id list, and a page is not the place to fan that out to 78 projects.
    let ids: Vec<i64> = projects.iter().take(64).map(|project| project.id).collect();
    let attributes = concord_db::finder_reads::attributes(&pool, &ids).await.unwrap_or_default();
    let mut dimensions: Vec<String> = Vec::new();
    for map in attributes.values() {
        for key in map.keys() {
            if !dimensions.contains(key) {
                dimensions.push(key.clone());
            }
        }
    }
    dimensions.sort();
    let capabilities = dimensions.iter().filter(|dimension| dimension.starts_with("cap:")).count();
    let measured = attributes.values().filter(|map| !map.is_empty()).count();

    let mut body = Html::new();
    // Page review row 6: the page had no h1 — the only in-page heading was "What it asks about" (h3).
    body.open("h1", &[]).text("Finder").close("h1")
        .open("p", &[])
        .text("Finder narrows the catalogue by asking questions whose answers split the remaining projects most evenly — the \
               question that removes the most candidates wins, and a dimension every project shares is never asked because its \
               answer is already known.")
        .close("p")
        .open("dl", &[("class", "facts")]);
    crate::detail::fact_public(&mut body, "Projects it can narrow", &projects.len().to_string());
    crate::detail::fact_public(&mut body, "Projects with measured attributes", &measured.to_string());
    crate::detail::fact_public(&mut body, "Dimensions it asks about", &dimensions.len().to_string());
    crate::detail::fact_public(&mut body, "Of which capabilities", &capabilities.to_string());
    body.close("dl");
    if dimensions.is_empty() {
        // An EMPTY dimension set is the interesting case, and it has two causes a reader cannot tell apart from the outside: no project
        // has been measured, or nothing measured is shared. Naming both is honest; printing "0 questions" alone is not.
        body.open("p", &[("class", "empty")])
            .text("No dimension has been measured across the catalogue yet, so Finder has nothing to ask. It stays silent rather than \
                   asking a question whose answer it already knows.")
            .close("p");
    } else {
        body.open("h3", &[]).text("What it asks about").close("h3").open("ul", &[("class", "tags")]);
        for dimension in &dimensions {
            body.open("li", &[]).text(dimension).close("li");
        }
        body.close("ul");
    }
    // The explanatory copy above is the public page. The wizard is the mount below:
    // without `finder-root` and its script the page can describe the flow but never
    // run it (D-200).
    body.open("p", &[("class", "muted")])
        .text("Sign in to start answering questions.")
        .close("p");
    // The wizard's shell is static markup; finder.js fills the slots. The IDs are
    // the same set the DOM probe asserts, so a missing hook is a gate failure (D-200).
    body.raw(r##"<div id="finder-root" aria-busy="true">
      <section id="finder-seed">
        <form id="finder-seed-form">
          <label class="field" for="finder-seed-text"><span>Start from a project idea</span><input class="input" id="finder-seed-text" name="seed" type="text" autocomplete="off" placeholder="e.g. a self-hosted project wiki" /></label>
          <div id="finder-categories"></div>
          <button class="btn btn-primary" type="submit">Find projects</button>
        </form>
      </section>
      <section id="finder-flow" hidden>
        <p id="finder-progress-text"></p>
        <div id="finder-progress-bar" role="progressbar" aria-valuemin="0" aria-valuemax="100"></div>
        <button id="finder-back" type="button">Back</button>
        <h2 id="finder-question-text"></h2>
        <details id="finder-why"><summary>Why this question?</summary><p id="finder-why-text"></p></details>
        <div id="finder-options"></div>
        <button type="button" data-mode="skip">Skip this question</button>
        <div id="finder-stop-prompt" hidden>
          <p id="finder-stop-reason"></p>
          <div id="finder-stop-top"></div>
          <button id="finder-stop-go" type="button">See results</button>
          <button id="finder-stop-keep" type="button" hidden>Keep narrowing</button>
        </div>
        <button id="finder-stop" type="button">Stop and see results</button>
      </section>
      <section id="finder-results" hidden>
        <p id="finder-shortlist-summary"></p>
        <div id="finder-shortlist-items"></div>
        <div id="finder-answers"></div>
        <h2 id="finder-ranked-heading"></h2>
        <div id="finder-ranked"></div>
        <div id="finder-unknown" hidden><p>Unknown is not no:</p><div id="finder-unknown-items"></div></div>
        <div id="finder-filtered-out" hidden><p>Filtered out:</p><div id="finder-filtered-items"></div></div>
        <div id="finder-nothing" hidden><p id="finder-nothing-detail"></p></div>
        <div id="finder-results-answers"></div>
        <a id="finder-export-json" href="#">Export these results as JSON</a>
        <button id="finder-view-all" type="button">View all projects</button>
      </section>
      <div id="finder-error" role="status" aria-live="polite" hidden></div>
    </div>"##);
    body.open("script", &[("src", &crate::shell::asset("/assets/js/finder.js")), ("defer", "")]).close("script");
    let bootstrap = serde_json::json!({
        "route": "/finder",
        "projects": projects.len(),
        "measured": measured,
        "dimensions": dimensions,
    });
    render(&headers, Page {
        title: "Finder",
        path: "/finder",
        description: "Narrow the catalogue by answering questions that split it.",
        bootstrap,
    }, body.finish())
}
