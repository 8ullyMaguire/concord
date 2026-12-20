// Wires the contributor queue's claim buttons to the lease API.
//
// A claim is a 14-day lease: the server hides the caller's active claims from this list, so a
// successful claim removes the card until the lease expires (or is released). A 409 means another
// contributor got there first; 401/403 means the reader needs to sign in or join the project.
(function () {
  'use strict';

  function statusFor(id) {
    var nodes = document.querySelectorAll('[data-queue-status]');
    for (var i = 0; i < nodes.length; i++) {
      // Attribute lookup by value: the status span sits next to its button inside the same card.
      if (nodes[i].getAttribute('data-queue-status') === String(id)) return nodes[i];
    }
    return null;
  }

  function removeCard(button) {
    var card = button.closest('[data-queue-item]');
    if (card && card.parentNode) card.parentNode.removeChild(card);
  }

  function wire() {
    var buttons = document.querySelectorAll('[data-queue-claim]');
    Array.prototype.forEach.call(buttons, function (button) {
      button.addEventListener('click', function () {
        var id = button.getAttribute('data-queue-claim');
        var slug = button.getAttribute('data-queue-project');
        var note = statusFor(id);
        button.disabled = true;
        button.textContent = 'Claiming\u2026';
        if (note) note.textContent = 'Claiming\u2026';
        window.ConcordApi.request(
          'POST',
          '/api/v1/projects/' + encodeURIComponent(slug) + '/features/' + encodeURIComponent(id) + '/claim',
          {}
        ).then(function () {
          removeCard(button);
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

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', wire);
  } else {
    wire();
  }
})();
