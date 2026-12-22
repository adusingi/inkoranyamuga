// The button of the sign-in confirm page (passwordless-auth README, "The
// confirm page"): disabled at once, enabled after the page sees a user
// action (pointermove or keydown) or has had focus for 500 ms. The script
// never submits the form. Without JavaScript the button works at once.
(function () {
  'use strict';
  var button = document.getElementById('confirm-sign-in');
  if (!button) return;
  button.disabled = true;
  function enable() { button.disabled = false; }
  document.addEventListener('pointermove', enable, { once: true });
  document.addEventListener('keydown', enable, { once: true });
  function later() { setTimeout(enable, 500); }
  if (document.hasFocus()) later(); else window.addEventListener('focus', later, { once: true });
})();
