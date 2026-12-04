"""Targeted browser gate for grouped navigation, a real footer, and a crawl that can notice an unlinked page.

The first two tests pin the chrome's shape. The last two are the reason the file exists: a test that pins the
hrefs it was written against cannot notice a page nobody linked, which is the defect the 2026-11-07 review found
("every page existed; almost nothing linked to them"). The crawl starts at `/`, follows every server-rendered
`href="/..."`, asserts each destination answers 200 with the shell's mount, and then derives the built page set
from the router's own source so a new page without an entry point fails here instead of shipping.
"""

import pathlib
import re
import tempfile

import pytest
from playwright.sync_api import sync_playwright

import harness

PORT = 8467
BASE = f"http://127.0.0.1:{PORT}"
CONCORD = pathlib.Path(__file__).resolve().parents[2]

# The chrome's own destinations, in render order. `/register` and `/projects/new` are absent on purpose: the
# login page and the projects index link them, and the crawl below proves that two-click path instead.
CHROME = ["/scout", "/finder", "/search", "/projects", "/taxonomy", "/lists",
          "/stats", "/curation", "/notifications", "/adopt", "/contribute", "/login"]

# Links that are served but are not pages: a crawl that counts them as pages would report them as unlinked.
NOT_PAGES = ("/assets/", "/atom.xml", "/og/", "/favicon")


def public_routes():
    """The slug-free routes the web router registers, read from its own source.

    `scripts/parity/route_readers.py` does this for the API. This is the page half, and it refuses to return an
    empty set: the earlier instrument printed `0 unknown` because it parsed a file that no longer registered the
    routes, and an instrument that cannot see its subject is not a pass.
    """
    source = (CONCORD / "crates/web/src/lib.rs").read_text()
    routes = set(re.findall(r'\.route\("(/[^"]*)"', source))
    assert routes, "no page routes found — the parser is reading a file that no longer registers them"
    return {route for route in routes if "{" not in route}


def test_every_project_tab_names_a_route_the_router_serves():
    """The tab table and the router are two lists of the same thing; this is where they meet.

    On 2026-12-04 the strip advertised `/projects/{slug}/consent` — a 404 on every project page, live — because
    the tab table said `consent` and the route says `consensus`, and no suite compared them. A tab added without
    a route fails here by name.
    """
    shell = (CONCORD / "crates/web/src/shell.rs").read_text()
    block = shell.split("pub const TABS:", 1)[1].split("];", 1)[0]
    suffixes = re.findall(r'\(\s*"([^"]*)"\s*,\s*"[^"]*"\s*,\s*"[^"]*"\s*\)', block)
    assert len(suffixes) >= 10, f"parsed {len(suffixes)} tabs — the table moved or changed shape"
    router = (CONCORD / "crates/web/src/lib.rs").read_text()
    routes = set(re.findall(r'\.route\("(/[^"]*)"', router))
    missing = [suffix for suffix in suffixes if suffix and f"/projects/{{slug}}/{suffix}" not in routes]
    assert not missing, f"tabs with no route behind them: {missing}"


@pytest.fixture(scope="session")
def server():
    dbdir = tempfile.mkdtemp(prefix="concord-nf-db-")
    logdir = tempfile.mkdtemp(prefix="concord-nf-log-")
    proc, db, base = harness.start_server(PORT, dbdir, logdir)
    yield {"base": base, "db": db}
    harness.stop_server(proc)


@pytest.fixture(scope="session")
def browser():
    with sync_playwright() as p:
        yield p.chromium.launch(headless=True)


@pytest.fixture()
def page(browser, server):
    ctx = browser.new_context(viewport={"width": 1440, "height": 1000},
                              extra_http_headers={"X-Forwarded-For": "10.77.0.9"})
    pg = ctx.new_page()
    pg.goto(BASE + "/")
    pg.wait_for_selector(".site-header", timeout=10000)
    yield pg
    ctx.close()


def test_nav_links_are_grouped_without_losing_hooks(page):
    groups = page.locator(".site-nav [role='group']")
    assert groups.count() == 3
    assert [g.get_attribute("aria-label") for g in groups.all()] == [
        "Explore", "Community", "Account"]
    hrefs = page.locator(".site-nav a").evaluate_all("els => els.map(a => a.getAttribute('href'))")
    assert hrefs == CHROME
    assert page.locator("[data-notifications-link]").count() == 1
    assert page.locator("[data-auth-link='login']").count() == 1


def test_footer_has_grouped_destinations_and_version(page):
    footer = page.locator(".site-footer")
    assert footer.locator("[role='group']").count() == 3
    assert footer.locator("a").count() >= 8
    assert "Concord — a forge for discussions." in footer.inner_text()
    assert page.evaluate(
        "() => document.documentElement.scrollWidth - document.documentElement.clientWidth") == 0


def test_every_chrome_link_answers_with_the_shell(page):
    """Every header and footer href is followed. A dead link is a 404 in the chrome of every page."""
    links = page.locator(
        ".site-header a[href^='/'], .site-footer a[href^='/']"
    ).evaluate_all("els => els.map(a => a.getAttribute('href'))")
    assert set(CHROME) <= set(links), f"chrome is missing {sorted(set(CHROME) - set(links))}"
    for href in sorted(set(links)):
        response = page.request.get(BASE + href)
        assert response.status == 200, f"{href} answered {response.status}"
        body = response.text()
        assert "<main " in body or "<main>" in body, f"{href} did not render a main"
        assert "data-consent=" in body, f"{href} did not render the shell"


def test_the_crawl_from_home_reaches_every_public_page(page):
    """Breadth-first from `/`, following server-rendered links, until no new page appears.

    Then the built page set is read from the router and every slug-free route must be in the crawl. A page that
    is added without an entry point fails here with its own path in the message — which is the whole point.
    """
    seen = set()
    queue = ["/"]
    while queue:
        href = queue.pop(0)
        if href in seen or href.startswith(NOT_PAGES) or not href.startswith("/"):
            continue
        seen.add(href)
        assert len(seen) <= 60, "the crawl is wandering; a page now links more than 60 destinations"
        response = page.request.get(BASE + href)
        assert response.status == 200, f"{href} answered {response.status} during the crawl"
        body = response.text()
        assert "data-consent=" in body, f"{href} answered without the shell"
        for link in re.findall(r'href="(/[^"#?]*)"', body):
            if link and link not in seen and not link.startswith(NOT_PAGES):
                queue.append(link)
    missing = public_routes() - seen
    assert not missing, f"built pages that no click from / reaches: {sorted(missing)}"
