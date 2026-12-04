//! The document shell: the part of every page that is not the page.
//!
//! This is a port of the reference's `base.html` contract, and the contract is what the browser suites assert rather than the markup being
//! pretty: `body` carries `data-consent` so `consent.js` can refuse a write before the server has to, the cookie notice is rendered by the
//! SERVER from the request's own cookie so the state is right in the first paint, the nav carries `data-auth-link` and
//! `data-notifications-link` for `session.js`, and the project tab bar is driven by the request PATH rather than by template data — a tab
//! bar that renders from the path cannot disagree with the page it is on.
//!
//! The content templates are ported too, in the same spirit: a mount div with `aria-busy="true"`, a skeleton, and the page's own script.
//! The reference renders its pages in the browser from `/api/v1`, and the suites click what the script produced — so a server-rendered body
//! would be a second implementation of the same page that the tests do not look at, and two implementations disagreeing is the failure mode
//! this whole port exists to avoid.

use axum::http::HeaderMap;

use crate::html::{escape, Html};

/// The notice text's version. A visitor's acceptance is recorded against it, so changing the text without changing this would record
/// agreement to words nobody was shown.
pub const CONSENT_VERSION: &str = "1";

/// What the shell needs to know about the request.
pub struct Shell<'a> {
    /// The page title, without the site suffix.
    pub title: &'a str,
    /// The request's path — the tab bar and the canonical URL are both derived from it.
    pub path: &'a str,
    /// The description, for the meta tag.
    pub description: &'a str,
    /// The body markup.
    pub body: &'a str,
    /// Unread inbox rows for the navigation reader. `None` renders no badge, so zero is absence rather than a numeral.
    pub unread: Option<i64>,
}

/// The project sub-page tabs, as the reference orders them. `Vote` is `/rank` and `Modlog` is `/audit` — the reference's own labels, kept
/// because a suite and a reader both look for them.
pub const TABS: [(&str, &str, &str); 13] = [
    ("", "Overview", ""),
    ("consensus", "Consensus", "consensus"),
    ("board", "Board", "board"),
    ("rank", "Vote", "rank"),
    ("ranking", "Ranking", "ranking"),
    ("roadmap", "Roadmap", "roadmap"),
    ("criteria", "Criteria", "criteria"),
    ("merge", "Merge", "merge"),
    ("documents", "Documents", "documents"),
    ("requests", "Requests", "requests"),
    ("lists", "Lists", "lists"),
    ("audit", "Modlog", "audit"),
    ("settings", "Settings", "settings"),
];

/// The primary navigation's two groups, declared once and mirrored by the footer so the two cannot drift.
///
/// A destination belongs here when a reader can use it without a project in hand. The pages that are one click
/// deeper on purpose — `/register` from the login page, `/projects/new` from the projects index — are not
/// duplicated here, and a unit test below pins this list against the live document.
pub const NAV_EXPLORE: [(&str, &str); 6] = [
    ("/scout", "Scout"),
    ("/finder", "Finder"),
    ("/search", "Search"),
    ("/projects", "Projects"),
    ("/taxonomy", "Taxonomy"),
    ("/lists", "Lists"),
];

pub const NAV_COMMUNITY: [(&str, &str); 5] = [
    ("/stats", "Statistics"),
    ("/curation", "Curation"),
    ("/notifications", "Notifications"),
    ("/adopt", "Adopt"),
    ("/contribute", "Contribute"),
];

/// The project slug and sub-page a path names, if it names one.
///
/// `/projects/{slug}` is the overview; `/projects/{slug}/{sub}/{rest...}` is a sub-page. A path under `/projects` that names nothing
/// (`/projects`) is not a project page and gets no tabs — the reference's `tabFor` answers nothing there, and a tab bar on the index would
/// claim a project the reader is not looking at.
#[must_use]
pub fn tab_for(path: &str) -> Option<(String, String)> {
    let parts: Vec<&str> = path.trim_start_matches('/').split('/').filter(|part| !part.is_empty()).collect();
    if parts.len() < 2 || parts[0] != "projects" {
        return None;
    }
    let slug = parts[1].to_string();
    let sub = parts.get(2).map(|part| (*part).to_string()).unwrap_or_default();
    // A project page is `/projects/{slug}` or `/projects/{slug}/{known tab}/...`; anything else (a feed, an atom document) belongs to the
    // project but is not a tab, and the reference shows the bar anyway on the overview's siblings like `/milestones/12`.
    if slug.is_empty() || slug == "{" || slug == "new" {
        return None;
    }
    Some((slug, sub))
}

/// Whether the request's own cookie says the notice was accepted.
#[must_use]
pub fn consent_accepted(headers: &HeaderMap) -> bool {
    headers
        .get(axum::http::header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .map(|cookies| {
            cookies.split(';').any(|cookie| {
                let mut parts = cookie.trim().splitn(2, '=');
                matches!(
                    (parts.next(), parts.next()),
                    (Some(name), Some(value)) if name == "concord_consent" && value == CONSENT_VERSION
                )
            })
        })
        .unwrap_or(false)
}

/// Whether a top-nav href owns this request. `/projects` owns every project sub-page; the other destinations own
/// themselves and their own children. Kept pure so a unit test can pin the rule without rendering a document.
#[must_use]
pub(crate) fn nav_is_active(path: &str, href: &str) -> bool {
    if href == "/projects" {
        path == "/projects" || path.starts_with("/projects/")
    } else {
        path == href || path.starts_with(&format!("{href}/"))
    }
}

/// The whole document.
///
/// `bootstrap` is the first paint's payload for the pages that render their content on the server. The pages that mount and fetch carry
/// `None`: their payload arrives from `/api/v1` and a second copy in the document would be a second source of truth for the same data.
#[must_use]
pub fn document(
    host: &str,
    shell: &Shell<'_>,
    accepted: bool,
    version: &str,
    bootstrap: Option<&serde_json::Value>,
) -> String {
    let canonical = format!("https://{host}{}", shell.path);
    let mut head = Html::new();
    head.void("meta", &[("charset", "utf-8")])
        .void("meta", &[("name", "viewport"), ("content", "width=device-width, initial-scale=1")])
        .open("title", &[])
        .text(&format!("{} — Concord", shell.title))
        .close("title")
        .void("meta", &[("name", "description"), ("content", shell.description)])
        .void("link", &[("rel", "canonical"), ("href", &canonical)])
        .void("link", &[("rel", "stylesheet"), ("href", &asset("/assets/css/style.css"))])
        .void("meta", &[("property", "og:type"), ("content", "website")])
        .void("meta", &[("property", "og:site_name"), ("content", "Concord")])
        .void("meta", &[("property", "og:title"), ("content", shell.title)])
        .void("meta", &[("property", "og:description"), ("content", shell.description)])
        .void("meta", &[("property", "og:url"), ("content", &canonical)])
        .void("meta", &[("property", "og:image"), ("content", &format!("https://{host}/og/default.png"))])
        .void("meta", &[("name", "twitter:card"), ("content", "summary_large_image")])
        .void("link", &[("rel", "alternate"), ("type", "application/atom+xml"),
                        ("title", "Concord projects"), ("href", "/atom.xml")]);
    let structured = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "WebSite",
        "name": "Concord",
        "url": format!("https://{host}/"),
        "description": shell.description,
    });
    head.open("script", &[("type", "application/ld+json")])
        .raw(&crate::script_json(&structured))
        .close("script");

    let consent_state = if accepted { "accepted" } else { "required" };
    let mut document = String::with_capacity(shell.body.len() + 8192);
    document.push_str("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n");
    // The three globals belong in the HEAD, and this is a correction rather than a preference: they used to be emitted just before
    // `</body>`, which put every page script ABOVE them, so `var esc = window.ConcordEscape.esc` in a page file read `undefined` and threw
    // before the page rendered anything. Thirteen of `feature_e2e`'s fifteen tests caught it; nothing else did.
    document.push_str(&format!("<script src=\"{}\"></script>\n", asset("/assets/js/escape.js")));
    // The text-only DOM builder belongs with the globals: every page script may use it, and none may parse HTML.
    document.push_str(&format!("<script src=\"{}\"></script>\n", asset("/assets/js/dom.js")));
    document.push_str(&format!("<script src=\"{}\"></script>\n", asset("/assets/js/session.js")));
    // After `session.js`, because `api.js` asks it for the token; before every page script, because they call it.
    document.push_str(&format!("<script src=\"{}\"></script>\n", asset("/assets/js/api.js")));
    document.push_str(&format!("<script src=\"{}\"></script>\n", asset("/assets/js/consent.js")));

    document.push_str(&head.finish());
    // `data-slug` on the BODY, derived from the path, because six scripts (`requests`, `requests-index`, `comments`, `lists`, `list`,
    // `milestones`) read `document.querySelector("[data-slug]")` to learn which project they are on, and no page ever wrote the attribute:
    // every one of them silently ran against an empty slug, asked `/api/v1/projects//requests`, got nothing back, and drew an empty state over
    // a project full of content. It belongs here rather than in each page body for the same reason the escaping rule does — one place that
    // knows what the path means, instead of six that each have to remember to say it.
    // The slug as ELEMENT TEXT, not as an attribute, because that is what the six scripts read: `document.querySelector("[data-slug]")`
    // then `.textContent.trim()`. An attribute on `<body>` matched the same selector and handed them the whole page's text as the slug, so
    // every one of those pages asked `/api/v1/projects/<entire page>/requests` and drew an empty state over a project full of content.
    let project_slug = shell
        .path
        .strip_prefix("/projects/")
        .and_then(|rest| rest.split('/').next())
        .filter(|slug| !slug.is_empty() && *slug != "new")
        .map(|slug| format!("<span data-slug class=\"visually-hidden\">{}</span>", escape(slug)))
        .unwrap_or_default();
    document.push_str(&format!(
        "\n</head>\n<body data-consent=\"{consent_state}\" data-consent-version=\"{}\">\n",
        escape(version)
    ));

    if !accepted {
        // The notice is a NOTICE WITH A CONSEQUENCE: until it is accepted the server refuses every write and `session.js` refuses to send
        // one, so the sentence under the buttons is the same one the server would have answered with.
        document.push_str(
            r#"<div id="cookie-notice" class="cookie-notice" role="dialog" aria-labelledby="cookie-notice-text">
  <p id="cookie-notice-text">Two first-party cookies: one keeps you signed in, one remembers this choice. No ads, analytics or third parties. <strong>Interactions are off until you accept.</strong></p>
  <div class="cookie-notice-actions">
    <button type="button" id="cookie-accept" class="btn btn-primary">Accept and continue</button>
    <button type="button" id="cookie-dismiss" class="btn btn-secondary">Not now</button>
  </div>
</div>
"#,
        );
    }

    // The live nav is this table, not lib::document()'s builder. Derive the links from the same table so an
    // active state is actually painted (D-93); keep the session.js hooks verbatim.
    //
    // The groups are declared, not sliced by an index: `split_at(5)` was the third thing to update when a
    // destination was added, and it silently moved a link between groups when the count changed. `/register` and
    // `/projects/new` are deliberately not here — the login page links the first and the projects page the second,
    // and `tests/e2e/nav_footer_e2e.py`'s crawl proves that two-click path, so a second auth link (which
    // `session.js` would repurpose, because it owns the first `[data-auth-link]`) is not needed.
    let nav_link = |href: &str, label: &str| -> String {
        let active = if nav_is_active(shell.path, href) {
            " class=\"active\" aria-current=\"page\""
        } else {
            ""
        };
        let hook = if href == "/notifications" { " data-notifications-link" } else { "" };
        let badge = if href == "/notifications" {
            shell.unread.filter(|n| *n > 0).map(|n| format!(
                "<span class=\"nav-badge\" data-unread-count=\"{n}\">{n}</span>")).unwrap_or_default()
        } else { String::new() };
        format!("<a href=\"{href}\"{active}{hook}>{label}{badge}</a>")
    };
    // D-224: group the same links instead of hiding them in a menu. Every existing href and
    // session.js hook stays in the header; only the labels and grouping are new.
    let nav_explore = NAV_EXPLORE.iter().map(|(href, label)| nav_link(href, label)).collect::<Vec<_>>().join("\n        ");
    let nav_community = NAV_COMMUNITY.iter().map(|(href, label)| nav_link(href, label)).collect::<Vec<_>>().join("\n        ");
    let footer_group = |label: &str, links: &[(&str, &str)]| {
        let items = links.iter().map(|(href, text)| {
            format!("<a href=\"{href}\">{text}</a>")
        }).collect::<Vec<_>>().join("\n          ");
        format!("<section role=\"group\" aria-label=\"{label}\"><h2>{label}</h2>\n          {items}\n        </section>")
    };
    let footer_explore = footer_group("Explore", &NAV_EXPLORE);
    let footer_community = footer_group("Community", &NAV_COMMUNITY);
    // `This site` used to carry a `/documents` link and there is no such page: documents are project-scoped
    // (`/projects/{slug}/documents`, carried by the tab bar), so the footer linked a 404 from every page in
    // the product. The crawl test would have caught it the day it was written; it is caught now.
    let footer_site = footer_group("This site", &[
        ("/", "Home"), ("/projects", "All projects"),
    ]);

    document.push_str(&format!(
        r#"<header class="site-header">
  <div class="container">
    <a href="/" class="brand" aria-label="Concord home"><span class="brand-tile">C</span><span class="brand-name">Concord</span></a>
    <nav class="site-nav" aria-label="Primary">
      <span class="nav-group" role="group" aria-label="Explore"><span class="nav-group-label" aria-hidden="true">Explore</span>
        {nav_explore}
      </span>
      <span class="nav-separator" aria-hidden="true"></span>
      <span class="nav-group" role="group" aria-label="Community"><span class="nav-group-label" aria-hidden="true">Community</span>
        {nav_community}
      </span>
      <span class="nav-group" role="group" aria-label="Account"><a href="/login" data-auth-link="login">Sign in</a>
        <button type="button" class="nav-signout" data-signout hidden>Sign out</button>
      </span>
    </nav>
  </div>
</header>
<main class="container">{project_slug}
"#
    ));
    if let Some((slug, sub)) = tab_for(shell.path) {
        document.push_str(&tabs(&slug, &sub));
    }
    document.push_str(shell.body);
    document.push_str(&format!(
        r#"</main>
<footer class="site-footer"><div class="container">
  <div class="footer-grid">
        {}
        {}
        {}
  </div>
  <p>Concord — a forge for discussions. {}</p>
</div></footer>
"#,
        footer_explore, footer_community, footer_site, escape(version)
    ));
    if let Some(value) = bootstrap {
        document.push_str("<script type=\"application/json\" id=\"concord-bootstrap\">");
        document.push_str(&crate::script_json(value));
        document.push_str("</script>\n");
    }
    document.push_str("</body>\n</html>\n");
    document
}

/// The project tab bar.
fn tabs(slug: &str, sub: &str) -> String {
    let mut nav = Html::new();
    nav.open("nav", &[("class", "detail-tabs"), ("aria-label", "Project sections")]);
    for (suffix, label, name) in TABS {
        let active = !name.is_empty() && name == sub
            || name.is_empty() && (sub.is_empty() || sub == slug);
        let mut attributes = vec![("class", if active { "detail-tab is-active" } else { "detail-tab" })];
        let href = if suffix.is_empty() {
            format!("/projects/{slug}")
        } else {
            format!("/projects/{slug}/{suffix}")
        };
        attributes.push(("href", &href));
        nav.open("a", &attributes).text(label).close("a");
    }
    nav.close("nav");
    nav.finish()
}

/// The asset helper: a path, with the cache-busting query the reference appends.
///
/// The reference appends a content hash; the port appends the build's own version string. Either way the effect is the point: a cached
/// script beside a fresh page is the classic "the fix did not take", and a query that changes when the binary changes forces the fetch.
#[must_use]
pub fn asset(path: &str) -> String {
    // The same stamp `/api/v1/version` reports, baked at build time — not `CARGO_PKG_VERSION`, which is `0.0.0` on every build of
    // this tree and therefore a cache-buster that never busts: the page that says `?v=0.0.0` after a deploy is the page whose script
    // is still the old one in the reader's cache.
    format!("{path}?v={}", crate::version())
}

// The page templates, compiled in. Same reason as the assets: a page whose template is missing is a page that does not render, and one
// binary is the deployment.
include!(concat!(env!("OUT_DIR"), "/template_table.rs"));

/// A page template rendered for one request.
///
/// # Why a substitution and not a template engine
///
/// The reference's templates are Go's `text/template`, and the constructs in the ones the port needs are exactly three: `{{define
/// "content"}}...{{end}}` around the body, a dotted field (`.Slug`, `.CallID`) and `asset "path"`. Everything else in `consensus.html` is
/// static markup, including script comments full of braces. A hand transcription into a Rust string literal would escape every one of
/// those braces by hand, and every future edit of the reference's page would have to re-escape them — so the file is kept as the file.
///
/// # What it refuses
///
/// After substitution, a `{{` left in the output means the template uses a construct this function does not implement (`if`, `range`,
/// `with`, a nested template). Returning the document with a literal `{{range .Calls}}` on the page would be a page that renders wrong and
/// says nothing; instead the placeholder is replaced by a visible marker AND an error is returned, so the caller answers 500 and the log
/// names the page.
///
/// # Escaping
///
/// Values are HTML-escaped, because they are slugs and ids from the request. The template's own markup is not touched.
pub fn template(name: &str, values: &[(&str, &str)]) -> Result<String, String> {
    let Some((_, source)) = TEMPLATES.iter().find(|(file, _)| *file == name) else {
        return Err(format!("no template named {name:?}"));
    };
    // The body: everything between `{{define "content"}}` and its closing `{{end}}`.
    let mut text = source.replace("{{define \"content\"}}", "");
    if let Some(end) = text.rfind("{{end}}") {
        text.truncate(end);
        text.push_str(&text_after(source));
    }
    // `asset "..."` becomes the path with the build's own version query, so a template cannot serve a stale script.
    let mut rendered = String::with_capacity(text.len() + 256);
    let mut rest = text.as_str();
    while let Some(at) = rest.find("{{") {
        rendered.push_str(&rest[..at]);
        let tail = &rest[at + 2..];
        let Some(close) = tail.find("}}") else {
            rendered.push_str("{{");
            rest = tail;
            continue;
        };
        let construct = tail[..close].trim();
        rest = &tail[close + 2..];
        if let Some(path) = construct.strip_prefix("asset ") {
            rendered.push_str(&asset(path.trim().trim_matches('"')));
        } else if let Some(field) = construct.strip_prefix('.') {
            match values.iter().find(|(key, _)| *key == field) {
                Some((_, value)) => rendered.push_str(&escape(value)),
                None => {
                    return Err(format!(
                        "template {name:?} asks for `{field}`, which this page did not pass"
                    ))
                }
            }
        } else {
            return Err(format!(
                "template {name:?} uses the construct `{construct}`, which the port does not implement"
            ));
        }
    }
    rendered.push_str(rest);
    Ok(rendered)
}

/// Whatever the reference's template had outside the single `content` definition — nothing, in every template it ships, and kept separate
/// so a template that grows a second block fails loudly here rather than rendering half a page.
fn text_after(source: &str) -> &str {
    match source.rfind("{{end}}") {
        Some(at) => &source[at + "{{end}}".len()..],
        None => "",
    }
}

#[cfg(test)]
mod tests {
    use super::nav_is_active;

    #[test]
    fn nav_active_follows_the_project_family() {
        assert!(nav_is_active("/projects", "/projects"));
        assert!(nav_is_active("/projects/suki", "/projects"));
        assert!(nav_is_active("/projects/suki/board", "/projects"));
        assert!(!nav_is_active("/projects", "/taxonomy"));
    }

    #[test]
    fn nav_active_matches_exact_and_child_paths() {
        assert!(nav_is_active("/taxonomy", "/taxonomy"));
        assert!(nav_is_active("/taxonomy/child", "/taxonomy"));
        assert!(!nav_is_active("/taxonomy-else", "/taxonomy"));
    }

    #[test]
    fn nav_active_never_marks_the_session_link() {
        assert!(!nav_is_active("/login", "/taxonomy"));
        assert!(!nav_is_active("/stats", "/curation"));
    }

    #[test]
    fn live_document_marks_the_active_nav_link() {
        let shell = super::Shell {
            title: "Projects",
            path: "/projects/suki",
            description: "test",
            body: "<p>body</p>",
            unread: None,
        };
        let html = super::document("example.test", &shell, true, "v", None);
        assert!(html.contains("<a href=\"/projects\" class=\"active\" aria-current=\"page\">Projects</a>"));
        assert!(html.contains("data-notifications-link"));
    }

    #[test]
    fn live_document_marks_exact_nav_destinations() {
        let shell = super::Shell {
            title: "Taxonomy",
            path: "/taxonomy",
            description: "test",
            body: "<p>body</p>",
            unread: None,
        };
        let html = super::document("example.test", &shell, true, "v", None);
        assert!(html.contains("<a href=\"/taxonomy\" class=\"active\" aria-current=\"page\">Taxonomy</a>"));
    }

    #[test]
    fn nav_active_does_not_leak_across_sibling_roots() {
        assert!(!nav_is_active("/scout", "/search"));
        assert!(!nav_is_active("/finder", "/search"));
    }

    /// The chrome is the entry point contract: every declared destination must be a real anchor in the document,
    /// the two session hooks must survive, and a dead link must not come back. The crawl test in
    /// `tests/e2e/nav_footer_e2e.py` proves each of these answers 200; this test proves the markup carries them.
    #[test]
    fn the_chrome_offers_every_destination_it_declares() {
        let shell = super::Shell {
            title: "Home",
            path: "/",
            description: "test",
            body: "<p>body</p>",
            unread: Some(3),
        };
        let html = super::document("example.test", &shell, true, "v", None);
        for (href, label) in super::NAV_EXPLORE.iter().chain(super::NAV_COMMUNITY.iter()) {
            assert!(html.contains(&format!("<a href=\"{href}\"")), "{href} is declared but not rendered");
            assert!(html.contains(&format!(">{label}")), "{label} is declared but not rendered");
        }
        assert!(html.contains("<a href=\"/login\" data-auth-link=\"login\">Sign in</a>"));
        assert!(html.contains("data-notifications-link"));
        assert!(html.contains("data-unread-count=\"3\""));
        assert!(!html.contains("href=\"/documents\""), "the footer links a page no router serves");
    }

    /// A tab is a promise that the address behind it answers. The strip advertised
    /// `/projects/{slug}/consent` — a 404 on every project page, live — because the tab table and the router
    /// disagreed, and no suite compared them. This pins the table against the router's project routes as
    /// `crates/web/src/lib.rs` registers them; a tab added without a route fails here.
    #[test]
    fn every_project_tab_points_at_a_route_the_router_serves() {
        const SERVED: [&str; 13] = [
            "", "consensus", "board", "rank", "ranking", "roadmap", "criteria",
            "merge", "documents", "requests", "lists", "audit", "settings",
        ];
        for (suffix, label, _) in super::TABS {
            assert!(SERVED.contains(&suffix), "tab {label:?} links /{suffix}, which no route serves");
        }
        let strip = super::tabs("suki", "consensus");
        assert!(strip.contains("href=\"/projects/suki/consensus\""));
        assert!(!strip.contains("/projects/suki/consent\""), "the dead Consensus href is back");
    }

    #[test]
    fn the_nav_marks_exactly_one_destination_active() {
        let shell = super::Shell {
            title: "Lists",
            path: "/lists",
            description: "test",
            body: "",
            unread: None,
        };
        let html = super::document("example.test", &shell, true, "v", None);
        let active = html.matches("aria-current=\"page\"").count();
        assert_eq!(active, 1, "only the header paints an active state; the footer is a plain index");
        assert!(html.contains("<a href=\"/lists\" class=\"active\" aria-current=\"page\">Lists</a>"));
        assert!(!html.contains("<a href=\"/stats\" class=\"active\""));
    }
}
