// The project overview's front door to the arena.
//
// The card is server-rendered (so it exists in the first paint) but the pair is drawn by rank.js,
// which already owns the five outcomes and the vote endpoint. This file only decides WHEN to start
// that engine: after consent, with a guest identity when the tier allows one. It never decides who
// may vote — /api/v1/guest reports the same tier the handlers enforce.
(function () {
  'use strict';

  function ready(fn) {
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', fn);
    else fn();
  }

  function note(message, href, label) {
    var p = document.createElement('p');
    p.className = 'vote-entry-note';
    p.textContent = message;
    if (href && label) {
      var a = document.createElement('a');
      a.href = href;
      a.textContent = label;
      p.appendChild(document.createTextNode(' '));
      p.appendChild(a);
    }
    return p;
  }

  function loadEngine(card) {
    if (document.querySelector('script[data-project-vote-engine]')) return;
    var src = card.getAttribute('data-rank-js');
    if (!src) return;
    var script = document.createElement('script');
    script.src = src;
    script.defer = true;
    script.setAttribute('data-project-vote-engine', '');
    document.head.appendChild(script);
  }

  ready(function () {
    var card = document.getElementById('project-vote-cta');
    var root = document.getElementById('rank-root');
    if (!card || !root) return;

    // An account already has a credential; do not mint a guest over it.
    var session = window.ConcordSession && window.ConcordSession.instance
      ? window.ConcordSession.instance() : null;
    if (session && session.refresh) session.refresh();
    if (session && session.signedIn && session.signedIn()) { loadEngine(card); return; }

    if (!window.ConcordApi || !window.ConcordApi.get) {
      root.replaceChildren(note('The comparison could not be loaded.'));
      return;
    }
    window.ConcordApi.get('/api/v1/guest').then(function (status) {
      if (!status || status.allowed === false) {
        root.replaceChildren(note('Guest places are full on this instance.', '/login', 'Sign in instead'));
        return;
      }
      if (!status.consented) {
        // The consent notice is a privacy control, not a participation gate. Say why nothing is here
        // instead of minting a guest behind the visitor's back.
        root.replaceChildren(note('Accept the cookie notice to compare features here.'));
        return;
      }
      if (status.guest_can_vote === false) {
        root.replaceChildren(note('This arena now needs an account.', '/register', 'Create one'));
        return;
      }
      if (!window.ConcordConsent || !window.ConcordConsent.claimGuest) {
        root.replaceChildren(note('The comparison could not start.'));
        return;
      }
      return window.ConcordConsent.claimGuest().then(function (token) {
        if (!token) {
          root.replaceChildren(note('A guest session could not be created.', '/login', 'Sign in instead'));
          return;
        }
        loadEngine(card);
      });
    }).catch(function () {
      root.replaceChildren(note('The comparison could not be loaded. Try again shortly.'));
    });
  });
})();
