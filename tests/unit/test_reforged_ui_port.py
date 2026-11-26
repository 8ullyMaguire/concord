"""Source guards for the 2026-11-26 reforged UI port.

These are source-level guards because the assets are compiled into the binary: they
prove the shipped files carry the markers that the browser probe then measures.
"""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"
INDEX = ROOT / "crates" / "web" / "assets" / "js" / "index.js"
LIB = ROOT / "crates" / "web" / "src" / "lib.rs"
TOP = ROOT / "crates" / "web" / "src" / "top.rs"
COMPARE = ROOT / "crates" / "web" / "src" / "compare.rs"
EMPTY = ROOT / "crates" / "web" / "src" / "empty.rs"


def overview_source():
    text = LIB.read_text()
    start = text.index("async fn project_overview(")
    try:
        end = text.index("async fn ", start + len("async fn project_overview("))
    except ValueError:
        end = len(text)
    return text[start:end]


def search_source():
    text = TOP.read_text()
    start = text.index("pub async fn search")
    try:
        end = text.index("pub async fn ", start + len("pub async fn search"))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestDecisionBrief(unittest.TestCase):
    def test_project_overview_server_renders_the_brief(self):
        src = overview_source()
        self.assertIn('data-reforged', src)
        self.assertIn('decision-brief-title', src)
        self.assertIn('Biggest unknown', src)
        self.assertIn('Not stated', LIB.read_text())

    def test_brief_has_the_five_decision_blocks(self):
        src = overview_source()
        for label in ('Choose this if', 'Avoid this if', 'Basis',
                      'Per-claim evidence', 'Biggest unknown'):
            self.assertIn(label, src)

    def test_brief_never_invents_pricing_audience_or_alternatives(self):
        src = LIB.read_text()
        self.assertIn('brief_biggest_unknown', src)
        self.assertIn('health unmeasured', src)
        self.assertNotIn('Pricing: Stated on this page', src)

    def test_index_no_longer_injects_the_brief(self):
        src = INDEX.read_text()
        self.assertNotIn('data-reforged', src)
        self.assertNotIn('decision-brief', src)


class TestSearchRecovery(unittest.TestCase):
    def test_zero_result_state_has_recovery_actions(self):
        src = search_source()
        self.assertIn('empty::empty_state', src)
        self.assertIn('empty-state-actions', EMPTY.read_text())
        self.assertIn('Try fewer words', src)
        self.assertIn('Browse all projects', src)
        self.assertIn('Ask Scout', src)

    def test_result_rows_explain_matches(self):
        src = search_source()
        self.assertIn('MATCHES', src)
        self.assertIn('query_terms', src)


class TestVisualTokens(unittest.TestCase):
    def test_tokens_are_additive_and_not_self_referential(self):
        css = CSS.read_text()
        for token in ('--rf-paper', '--rf-ink', '--rf-accent', '--rf-serif', '--rf-mono'):
            self.assertIn(token + ':', css)
        for left, right in re.findall(r'(--rf-[a-z0-9-]+)\s*:\s*var\(\s*(--rf-[a-z0-9-]+)', css):
            self.assertNotEqual(left, right, 'self-referential token')

    def test_mobile_header_is_a_scroll_row(self):
        css = CSS.read_text()
        self.assertIn('@media (max-width: 700px)', css)
        self.assertIn('overflow-x: auto', css)
        self.assertIn('.decision-brief', css)

    def test_mobile_nav_packs_from_the_first_link(self):
        css = CSS.read_text()
        block = css[css.index('@media (max-width: 700px)'):]
        self.assertIn('justify-content: flex-start', block)



class TestScoreParityRefinement(unittest.TestCase):
    def test_rescore_defects_are_fixed(self):
        lib = LIB.read_text(); compare = COMPARE.read_text(); css = CSS.read_text()
        self.assertIn('chars.len() >= limit', lib)
        self.assertIn('partial — see per-claim evidence', lib)
        self.assertIn(' differs', compare)
        self.assertIn('this table shows the differences, not which one wins', compare)
        self.assertIn('minmax(280px, 1fr)', css)
        self.assertIn('grid-column: 1 / -1', css)
        self.assertIn('.compare-page .compare-table tbody th { white-space: normal; }', css)


class TestScoreParitySearch(unittest.TestCase):
    def test_search_explains_sort_health_and_snippets(self):
        src = TOP.read_text()
        for marker in ('Sorted by', 'Health is a 0–1 score',
                       'No typed term is visible', 'marked_excerpt(&hit.project.description'):
            self.assertIn(marker, src)


class TestScoreParityCompare(unittest.TestCase):
    def test_compare_is_an_aligned_table_with_a_known_slug_list(self):
        src = COMPARE.read_text()
        for marker in ('compare-table', 'compare-slugs', 'compare-diff',
                       'list_projects(&pool)'):
            self.assertIn(marker, src)
        self.assertNotIn('compare-grid', src)
        self.assertIn('.compare-page .compare-table', CSS.read_text())


class TestScoreParityCopy(unittest.TestCase):
    def test_derived_copy_helpers_are_wired(self):
        lib = LIB.read_text()
        for marker in ('humanize_enum', 'marked_excerpt', 'From the stated stage',
                       'this page has neither'):
            self.assertIn(marker, lib)
        for path in (TOP, COMPARE):
            self.assertIn('humanize_enum', path.read_text())

    def test_no_invented_fields(self):
        self.assertNotIn('Pricing: Stated on this page', LIB.read_text())
        self.assertNotIn('Alternatives: Stated on this page', LIB.read_text())


class TestScoreParityVisual(unittest.TestCase):
    def test_visual_cleanup_block_is_additive_and_warm(self):
        css = CSS.read_text()
        tail = css[css.index('/* Score parity visual cleanup'):]
        for marker in ('.site-nav a { color: var(--rf-ink); }',
                       '.page-eyebrow { color: var(--rf-accent); }',
                       '.card { background: var(--rf-paper)',
                       '.btn-secondary', '.card-link-hint', 'var(--rf-rule)'):
            self.assertIn(marker, tail)
        self.assertNotIn('background: #fff', tail)


class TestEmptyCopy(unittest.TestCase):
    def test_shared_empty_module_is_wired(self):
        src = EMPTY.read_text()
        for marker in ('NO_PROJECTS_SELECTED', 'NO_SEARCH_HITS', 'NO_LISTS',
                       'empty_state', 'empty-state-actions'):
            self.assertIn(marker, src)
        for path in (COMPARE, TOP):
            self.assertIn('crate::empty', path.read_text())

    def test_no_vault_route_is_invented(self):
        self.assertNotIn('/vault', LIB.read_text())


class TestSearchAnatomy(unittest.TestCase):
    def test_rows_carry_rank_and_evidence(self):
        src = search_source()
        for marker in ('data-rank', 'EVIDENCE', 'search_evidence', 'unmeasured'):
            self.assertIn(marker, src)

    def test_empty_catalogue_is_not_a_failed_search(self):
        src = search_source()
        self.assertIn('EMPTY_CATALOGUE', src)
        self.assertIn('empty-state-actions', EMPTY.read_text())


class TestCompareRoute(unittest.TestCase):
    def test_route_is_registered(self):
        src = LIB.read_text()
        self.assertIn('.route("/compare", get(compare::compare))', src)
        self.assertIn('/compare?projects=', src)

    def test_compare_source_has_fixed_schema_and_honest_unknowns(self):
        src = COMPARE.read_text()
        for marker in ('MAX_COMPARE', 'HashSet', 'project_by_slug', 'readable_for',
                       'data-compare-tray', 'data-compare-constraint',
                       'data-flip-condition', 'health unmeasured', 'Not stated',
                       'Pricing, alternatives'):
            self.assertIn(marker, src)

    def test_tray_is_route_scoped_not_global(self):
        css = CSS.read_text()
        self.assertIn('.compare-page [data-compare-tray]', css)
        for js in (ROOT / "crates" / "web" / "assets" / "js").glob("*.js"):
            self.assertNotIn('compare-tray', js.read_text())


class TestChromePort(unittest.TestCase):
    def test_slice2_override_block_exists(self):
        css = CSS.read_text()
        block = css[css.index('/* Reforged chrome (slice 2)'):]
        for marker in ('.site-header', 'var(--rf-paper)', '.cookie-notice',
                       '.hero-title .gradient', '-webkit-text-fill-color',
                       '.section-title', '.grid-responsive-3 .card:nth-child(n)::before',
                       '.flip-section h2', '.flip-section p.small',
                       'min-height: 44px'):
            self.assertIn(marker, block)

    def test_old_gradient_is_overridden_not_deleted(self):
        css = CSS.read_text()
        marker = css.index('/* Reforged chrome (slice 2)')
        self.assertIn('linear-gradient(135deg', css[:marker])
        self.assertIn('background: var(--rf-paper)', css[marker:])


if __name__ == '__main__':
    unittest.main()
