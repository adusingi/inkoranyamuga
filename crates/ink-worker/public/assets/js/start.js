// Runs in <head>, before the page is drawn, so the text size never jumps:
// the class "js" for styles that need script, and a stored text size. The
// server sends A+ (data-font-size="large"); a stored "normal" or "larger"
// wins. Any other stored value does nothing, and so does the colour
// choice that the old pages stored.
(function () {
  var root = document.documentElement;
  root.classList.add('js');
  try {
    var size = window.localStorage.getItem('font-size-level');
    if (size === 'normal') root.removeAttribute('data-font-size');
    if (size === 'larger') root.setAttribute('data-font-size', 'larger');
  } catch {
    // Storage blocked: the size of the server stays.
  }
})();
