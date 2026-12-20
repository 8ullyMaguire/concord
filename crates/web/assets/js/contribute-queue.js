// Wires the contributor queue: claim buttons, active-lease renew/release, and preferences.
//
// A claim is a lease (length set by the project): the server hides the caller's active claims
// from this list, so a successful claim removes the card until the lease expires or is released.
// A 409 means another contributor got there first; 401/403 means sign in or join the project.
(function () {
  'use strict';

  function statusFor(selector, id) {
    var nodes = document.querySelectorAll(selector);
    for (var i = 0; i < nodes.length; i++) {
      if (nodes[i].getAttribute(selector.slice(1, -1)) === String(id)) return nodes[i];
    }
    return null;
  }

  function removeCard(button, selector) {
    var card = button.closest(selector);
    if (card && card.parentNode) card.parentNode.removeChild(card);
  }

  function claimPath(kind, slug, id) {
    if (kind === 'complaint') {
      return '/api/v1/projects/' + encodeURIComponent(slug) + '/complaints/' + encodeURIComponent(id) + '/claim';
    }
    return '/api/v1/projects/' + encodeURIComponent(slug) + '/features/' + encodeURIComponent(id) + '/claim';
  }

  function wireClaims() {
    var buttons = document.querySelectorAll('[data-queue-claim]');
    Array.prototype.forEach.call(buttons, function (button) {
      button.addEventListener('click', function () {
        var id = button.getAttribute('data-queue-claim');
        var slug = button.getAttribute('data-queue-project');
        var kind = button.getAttribute('data-queue-kind') || 'feature';
        var note = statusFor('[data-queue-status]', id);
        button.disabled = true;
        button.textContent = 'Claiming\u2026';
        if (note) note.textContent = 'Claiming\u2026';
        window.ConcordApi.request('POST', claimPath(kind, slug, id), {}).then(function () {
          removeCard(button, '[data-queue-item]');
        }).catch(function (error) {
          var status = error && error.status ? error.status : 0;
          button.disabled = false;
          if (status === 409) {
            button.textContent = 'Somebody got there first';
            if (note) note.textContent = 'Another contributor holds this lease.';
            return;
          }
          if (status === 401 || status === 403) {
            button.textContent = 'Sign in and join the project to claim';
            if (note) note.textContent = 'Claiming needs a signed-in contributor membership.';
            return;
          }
          button.textContent = 'Retry claim';
          if (note) note.textContent = 'Claim failed' + (status ? ' (HTTP ' + status + ')' : '') + '.';
        });
      });
    });
  }

  function leaseKey(button) {
    return button.getAttribute('data-lease-project') + ':' + button.getAttribute('data-lease-id');
  }

  function wireLeases() {
    var renews = document.querySelectorAll('[data-lease-renew]');
    Array.prototype.forEach.call(renews, function (button) {
      button.addEventListener('click', function () {
        var kind = button.getAttribute('data-lease-kind') || 'feature';
        var slug = button.getAttribute('data-lease-project');
        var id = button.getAttribute('data-lease-id');
        var key = leaseKey(button);
        var note = document.querySelector('[data-lease-status="' + key + '"]');
        button.disabled = true;
        window.ConcordApi.request('POST', claimPath(kind, slug, id) + '/renew', {}).then(function () {
          button.disabled = false;
          if (note) note.textContent = 'Lease renewed.';
        }).catch(function (error) {
          var status = error && error.status ? error.status : 0;
          button.disabled = false;
          if (note) note.textContent = 'Could not renew' + (status ? ' (HTTP ' + status + ')' : '') + '.';
        });
      });
    });
    var releases = document.querySelectorAll('[data-lease-release]');
    Array.prototype.forEach.call(releases, function (button) {
      button.addEventListener('click', function () {
        var kind = button.getAttribute('data-lease-kind') || 'feature';
        var slug = button.getAttribute('data-lease-project');
        var id = button.getAttribute('data-lease-id');
        var note = document.querySelector('[data-lease-status="' + leaseKey(button) + '"]');
        button.disabled = true;
        window.ConcordApi.request('DELETE', claimPath(kind, slug, id), {}).then(function () {
          removeCard(button, '[data-lease-card]');
        }).catch(function (error) {
          var status = error && error.status ? error.status : 0;
          button.disabled = false;
          if (note) note.textContent = 'Could not release' + (status ? ' (HTTP ' + status + ')' : '') + '.';
        });
      });
    });
  }

  function parseList(value) {
    return String(value || '').split(',').map(function (item) {
      return item.trim();
    }).filter(function (item) {
      return item.length > 0;
    });
  }

  function wirePreferences() {
    var form = document.getElementById('contributor-preferences');
    if (!form) return;
    var status = form.querySelector('[data-prefs-status]');
    form.addEventListener('submit', function (event) {
      event.preventDefault();
      var interests = form.querySelector('[name="interests"]');
      var languages = form.querySelector('[name="languages"]');
      var submit = form.querySelector('button[type="submit"]');
      if (submit) submit.disabled = true;
      if (status) status.textContent = 'Saving\u2026';
      window.ConcordApi.request('PUT', '/api/v1/me/contributor-preferences', {
        interests: parseList(interests ? interests.value : ''),
        languages: parseList(languages ? languages.value : '')
      }).then(function () {
        if (submit) submit.disabled = false;
        if (status) status.textContent = 'Saved. Reload to re-rank your queue.';
      }).catch(function (error) {
        var code = error && error.status ? error.status : 0;
        if (submit) submit.disabled = false;
        if (status) status.textContent = 'Could not save' + (code ? ' (HTTP ' + code + ')' : '') + '.';
      });
    });
  }

  function wire() {
    wireClaims();
    wireLeases();
    wirePreferences();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', wire);
  } else {
    wire();
  }
})();
