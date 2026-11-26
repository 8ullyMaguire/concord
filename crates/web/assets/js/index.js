// Concord homepage stats — rendered from the public read API.
(function () {
  // One escaping rule for the whole frontend: `escape.js` (loaded before this file) owns it, so this file cannot disagree with
  // another page about which characters are dangerous.
  var esc = window.ConcordEscape.esc;
  window.concordEsc = esc;

  function setText(id, value) {
    var el = document.getElementById(id);
    if (el) el.textContent = value;
  }

  document.addEventListener('DOMContentLoaded', function () {
    // One client (review item 9b): the search response carries the TRUE total. The
    // projects endpoint is paged, so counting its 50 items printed 50 on a 73-project
    // instance (D-214). Reuse the same response for the facets and the count.
    var search = window.ConcordApi.get('/api/v1/search?sort=updated')
      .catch(function () { return { facets: {}, total: 0 }; });
    var projects = search.then(function (data) {
      return typeof data.total === 'number'
        ? data.total
        : window.ConcordApi.list(data).length;
    }).catch(function () { return 0; });

    projects.then(function (total) {
      setText('stat-projects', total);
      statsSettled();
    });

    // aria-busy is cleared only once BOTH fetches have settled, not on the
    // first one to land. The stats row is one region; clearing it when only the
    // projects count had arrived would announce "not busy" while two of the
    // three figures were still placeholders.
    var settled = 0;
    function statsSettled() {
      if (++settled < 2) return;
      var el = document.getElementById('stats-grid');
      if (el && el.setAttribute) el.setAttribute('aria-busy', 'false');
    }

    search.then(function (data) {
      var facets = data && data.facets ? data.facets : {};
      setText('stat-tags', (facets.tags || []).length);
      setText('stat-languages', (facets.languages || []).length);
      statsSettled();
    }).catch(function () {
      setText('stat-tags', 0);
      setText('stat-languages', 0);
      statsSettled();
    });
  });
})();

// Reforged decision brief (2026-11-26): present what the page already says and name
// what it does not say. No inference is written as a fact.
(function () {
  'use strict';
  function node(tag, cls, text) {
    var n = document.createElement(tag);
    if (cls) n.className = cls;
    if (text != null) n.textContent = text;
    return n;
  }
  function known(mainText, needle) {
    return mainText.toLowerCase().indexOf(needle) > -1 ? 'Stated on this page' : 'Not stated';
  }
  function mount() {
    var header = document.querySelector('.detail-header');
    var detail = document.getElementById('project-detail');
    if (!header || !detail || !/^\/projects\/[^/]+\/?$/.test(window.location.pathname)) return;
    if (document.querySelector('[data-reforged="decision-brief"]')) return;
    var main = document.querySelector('main');
    var mainText = main ? main.innerText : '';
    var subtitle = header.querySelector('.page-subtitle');
    var what = subtitle ? subtitle.textContent.trim() : 'Not stated';
    // The source description on this instance is cut off mid-word. Mark a long,
    // unpunctuated tail as truncated instead of repeating it as a complete sentence.
    if (what.length > 80 && !what.endsWith('.') && !what.endsWith('!') && !what.endsWith('?')) {
      what += '…';
    }
    var best = 'Not stated';
    var match = what.match(/\bfor\s+([^.]+)/i);
    if (match && match[1].trim()) best = match[1].trim();

    var section = node('section', 'decision-brief');
    section.setAttribute('data-reforged', 'decision-brief');
    section.setAttribute('aria-labelledby', 'decision-brief-title');
    section.appendChild(node('h2', '', 'The decision at a glance'));
    section.firstChild.id = 'decision-brief-title';
    var grid = node('div', 'decision-grid');
    var blocks = [
      ['What it is', what],
      ['Best for', best],
      ['What this page does not know',
        'Audience: ' + known(mainText, 'best for') + ' · Licence: ' + known(mainText, 'licence') +
        ' · Pricing: ' + known(mainText, 'pricing') + ' · Alternatives: ' + known(mainText, 'alternative') +
        ' · Evidence freshness: ' + known(mainText, 'updated')]
    ];
    blocks.forEach(function (pair) {
      var box = node('section');
      box.appendChild(node('h3', '', pair[0]));
      box.appendChild(node('p', '', pair[1]));
      grid.appendChild(box);
    });
    section.appendChild(grid);
    detail.parentNode.insertBefore(section, detail);
  }
  document.addEventListener('DOMContentLoaded', mount);
})();
