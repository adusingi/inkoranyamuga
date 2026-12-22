// The theme switcher, the text-size buttons and the code tabs. Loaded with
// `defer` on every page. The content security policy allows scripts from
// this site only, so nothing here is inline.
(() => {
  'use strict';
  const root = document.documentElement;

  const store = (key, value) => {
    try {
      window.localStorage.setItem(key, value);
    } catch (e) {
      // Storage blocked: the choice lasts for this page only.
    }
  };

  // ── Theme switcher ────────────────────────────────────────────────────
  const dialog = document.getElementById('theme-panel');
  if (dialog) {
    const key = dialog.dataset.storageKey;
    const options = [...dialog.querySelectorAll('[data-theme-option]')];
    let current = root.dataset.theme;
    let highlighted = 0;

    const preview = (id) => { root.dataset.theme = id; };
    const mark = () => {
      options.forEach((option, i) => {
        option.setAttribute('aria-selected', String(option.dataset.themeOption === current));
        option.dataset.highlighted = String(i === highlighted);
      });
    };
    const highlight = (i, focus) => {
      highlighted = (i + options.length) % options.length;
      mark();
      preview(options[highlighted].dataset.themeOption);
      if (focus) options[highlighted].focus();
    };
    const open = () => {
      current = root.dataset.theme;
      highlighted = Math.max(0, options.findIndex((o) => o.dataset.themeOption === current));
      mark();
      dialog.showModal();
      options[highlighted].focus();
    };
    const close = () => {
      if (dialog.open) dialog.close();
    };
    const apply = (i) => {
      current = options[i].dataset.themeOption;
      store(key, current);
      close();
    };

    document.querySelectorAll('[data-theme-open]').forEach((button) => {
      button.addEventListener('click', () => (dialog.open ? close() : open()));
    });
    // Escape, the close button, a click outside and a choice all end here.
    dialog.addEventListener('close', () => {
      preview(current);
      mark();
    });
    dialog.addEventListener('click', (event) => {
      if (event.target === dialog) close();
    });
    dialog.querySelector('[data-theme-close]').addEventListener('click', close);
    dialog.querySelector('.theme-panel').addEventListener('mouseleave', () => preview(current));
    options.forEach((option, i) => {
      option.addEventListener('mouseenter', () => highlight(i, false));
      option.addEventListener('click', () => apply(i));
    });
    dialog.addEventListener('keydown', (event) => {
      if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
        event.preventDefault();
        highlight(highlighted + (event.key === 'ArrowDown' ? 1 : -1), true);
      } else if (event.key === 'Enter' && event.target.dataset.themeOption) {
        event.preventDefault();
        apply(highlighted);
      }
    });
    // "/" opens the switcher, as the hint on its button says; not while
    // the user types in a field.
    document.addEventListener('keydown', (event) => {
      const target = event.target;
      const typing = target.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(target.tagName);
      if (event.key !== '/' || event.ctrlKey || event.metaKey || event.altKey || typing || dialog.open) {
        return;
      }
      event.preventDefault();
      open();
    });
  }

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

  // ── Code tabs and copy buttons ────────────────────────────────────────
  const copy = (button, text, done) => {
    if (!navigator.clipboard) return;
    const label = button.textContent;
    navigator.clipboard.writeText(text).then(() => {
      button.textContent = done;
      button.dataset.copied = '';
      setTimeout(() => {
        button.textContent = label;
        delete button.dataset.copied;
      }, 1800);
    }, () => {});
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
        const shown = panels.find((panel) => !panel.hidden);
        if (shown) copy(button, shown.textContent, 'Copied!');
      });
    }
  });

  document.querySelectorAll('[data-copy-text]').forEach((button) => {
    button.addEventListener('click', () => copy(button, button.dataset.copyText, '✓'));
  });
})();
