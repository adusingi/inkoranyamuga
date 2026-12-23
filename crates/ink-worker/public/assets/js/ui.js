// The text-size buttons, the copy buttons, the code tabs and the "Back"
// link of an entry page. Loaded with `defer` on every page. The content
// security policy allows scripts from this site only, so nothing here is
// inline.
(() => {
  'use strict';
  const root = document.documentElement;

  const store = (key, value) => {
    try {
      window.localStorage.setItem(key, value);
    } catch {
      // Storage blocked: the choice lasts for this page only.
    }
  };

  // ── Text size ─────────────────────────────────────────────────────────
  const sizes = [...document.querySelectorAll('[data-font-size-level]')];
  const syncSizes = () => {
    const level = root.dataset.fontSize || 'normal';
    sizes.forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.fontSizeLevel === level)));
  };
  sizes.forEach((button) => {
    button.addEventListener('click', () => {
      const level = button.dataset.fontSizeLevel;
      if (level === 'normal') {
        delete root.dataset.fontSize;
      } else {
        root.dataset.fontSize = level;
      }
      store('font-size-level', level);
      syncSizes();
    });
  });
  syncSizes();

  // ── Copy buttons ──────────────────────────────────────────────────────
  // A copy button shows `done` in its label (`[data-copy-label]`, else the
  // whole button) for a moment, and says it in the live region that
  // `data-copy-status` names. When the copy fails, the element that
  // `data-copy-select` names is selected, so that it can be copied by hand.
  const byId = (id) => (id ? document.getElementById(id) : null);
  const selectText = (element) => {
    if (!element) return;
    if (typeof element.select === 'function') {
      element.select();
      return;
    }
    const range = document.createRange();
    range.selectNodeContents(element);
    const selection = window.getSelection();
    selection.removeAllRanges();
    selection.addRange(range);
  };
  const shown = new WeakMap(); // button → [its own label, the restore timer]
  const copy = (button, copied, done) => {
    const label = button.querySelector('[data-copy-label]') || button;
    const status = byId(button.dataset.copyStatus);
    const [own, timer] = shown.get(button) || [label.textContent, 0];
    clearTimeout(timer);
    const show = (text, said) => {
      label.textContent = text;
      if (status) status.textContent = said;
      const later = setTimeout(() => {
        label.textContent = own;
        delete button.dataset.copied;
        if (status) status.textContent = '';
        shown.delete(button);
      }, 1800);
      shown.set(button, [own, later]);
    };
    const failed = () => {
      delete button.dataset.copied;
      selectText(byId(button.dataset.copySelect));
      show(own, 'Not copied. The text is selected: copy it by hand.');
    };
    if (!navigator.clipboard) {
      failed();
      return;
    }
    navigator.clipboard.writeText(copied).then(() => {
      button.dataset.copied = '';
      show(done, done);
    }, failed);
  };

  document.querySelectorAll('[data-tabs]').forEach((box) => {
    const tabs = [...box.querySelectorAll('[role="tab"]')];
    const panels = [...box.querySelectorAll('[role="tabpanel"]')];
    const select = (i, focus) => {
      tabs.forEach((tab, j) => {
        tab.setAttribute('aria-selected', String(i === j));
        tab.tabIndex = i === j ? 0 : -1;
        panels[j].hidden = i !== j;
      });
      if (focus) tabs[i].focus();
    };
    tabs.forEach((tab, i) => {
      tab.addEventListener('click', () => select(i, false));
      tab.addEventListener('keydown', (event) => {
        const moves = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: tabs.length - 1 };
        if (!(event.key in moves)) return;
        event.preventDefault();
        select((moves[event.key] + tabs.length) % tabs.length, true);
      });
    });
    const button = box.querySelector('[data-copy]');
    if (button) {
      button.addEventListener('click', () => {
        const panel = panels.find((p) => !p.hidden);
        if (panel) copy(button, panel.textContent, 'Copied!');
      });
    }
  });

  // One listener for every copy button, also those that come later (the
  // entry column of the search page, pane.js).
  document.addEventListener('click', (event) => {
    const button = event.target.closest('[data-copy-text]');
    if (button) copy(button, button.dataset.copyText, button.dataset.copyDone || '✓');
  });

  // ── Side menu ─────────────────────────────────────────────────────────
  // A side menu that is taller than the window starts at its top: move it
  // (never the page) until the link of this page shows. Boxes are in
  // pixels of the screen, `scrollTop` is not: divide by the text size.
  document.querySelectorAll('.sidebar-inner').forEach((menu) => {
    const link = menu.querySelector('[aria-current="page"]');
    if (!link || !menu.offsetHeight) return;
    const box = menu.getBoundingClientRect();
    const item = link.getBoundingClientRect();
    if (item.top >= box.top && item.bottom <= box.bottom) return;
    const scale = box.height / menu.offsetHeight;
    menu.scrollTop += (item.top + item.bottom - box.top - box.bottom) / 2 / scale;
  });

  // ── Back to the results ───────────────────────────────────────────────
  // An entry page that a reader opened from the results goes back to them,
  // with the search (search.js keeps it in the address).
  const back = document.querySelector('[data-back-results]');
  if (back && document.referrer) {
    const from = new URL(document.referrer);
    if (from.origin === window.location.origin && from.pathname === '/' && from.search) {
      back.href = `/${from.search}`;
      back.querySelector('[data-back-label]').textContent = 'Back to the results';
    }
  }
})();
