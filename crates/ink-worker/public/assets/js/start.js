// Runs in <head>, before the page is drawn, so the theme never flashes:
// the stored theme and text size, and the class "js" for styles that need
// script. An unknown or missing theme gives the default.
(function () {
  var root = document.documentElement;
  var themes = [
    'mobayilo', 'vesper', 'catppuccin', 'tokyo-night', 'gruvbox', 'nord',
    'osaka-jade', 'catppuccin-latte', 'solarized-light', 'rose-pine-dawn'
  ];
  root.classList.add('js');
  try {
    var theme = window.localStorage.getItem('inkoranyamuga-theme');
    root.setAttribute('data-theme', themes.indexOf(theme) >= 0 ? theme : 'mobayilo');
    var size = window.localStorage.getItem('font-size-level');
    if (size === 'large' || size === 'larger') {
      root.setAttribute('data-font-size', size);
    }
  } catch (e) {
    // Storage blocked: the server's default theme stays.
  }
})();
