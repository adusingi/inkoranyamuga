// The live search of the search page. Without this script the page works
// as a GET form with links; with it, the results follow the typing.
//
// Rules:
// - A search starts 250 ms after the last keystroke; a click on a letter,
//   a page, a domain or Enter starts it at once.
// - A new search aborts the request of the old one, and an answer that is
//   not the newest is ignored, so an older answer never replaces a newer.
// - The script never writes the search field while the user types, so no
//   keystroke is lost; text typed before the script loaded is searched.
// - The address follows the search (replaceState), so a result can be
//   shared; the parameters are those of the server (src/pages/query.rs).
// - The result line is a live region: screen readers hear the count.
// - When the newest search fails (network, or a status that is not 2xx),
//   the old results go, the live region says why (429: wait a moment) and
//   a Try again button repeats it. An aborted or older search says
//   nothing; the next answer removes the message.
// - A word below the search bar ("Try:") searches it, as if it was typed.
// - Each search sends the event "ink:search" on the form, so that the
//   entry column (pane.js) closes.
(() => {
  'use strict';
  const form = document.querySelector('[data-search-form]');
  if (!form) return;
  const input = form.querySelector('[data-search-input]');
  const results = document.querySelector('[data-results]');
  const meta = document.getElementById('results-meta');
  const spinner = form.querySelector('[data-spinner]');
  const selects = [...document.querySelectorAll('[data-domain-select]')];
  const letters = [...document.querySelectorAll('[data-letter]')];
  const clears = [...document.querySelectorAll('[data-clear-domain]')];
  const letterField = form.querySelector('[data-letter-field]');
  const tries = [...document.querySelectorAll('[data-try]')];

  const address = new URLSearchParams(window.location.search);
  const page = Number.parseInt(address.get('page') || '1', 10);
  const state = {
    q: input.value,
    letter: /^[A-Za-z]$/.test(address.get('letter') || '') ? address.get('letter').toUpperCase() : '',
    domain: selects.length ? selects[0].value : '',
    page: page > 1 ? page : 1,
  };

  const searching = (s) => s.q.trim() !== '';
  const query = (s) => {
    const p = new URLSearchParams();
    if (s.q) p.set('q', s.q);
    if (s.letter && !searching(s)) p.set('letter', s.letter);
    if (s.domain) p.set('domain', s.domain);
    if (s.page > 1) p.set('page', String(s.page));
    const text = p.toString();
    return text ? `?${text}` : '';
  };

  // Letters, domain selects and clear links show the state.
  const sync = () => {
    const active = searching(state) ? '' : state.letter;
    letters.forEach((link) => {
      const on = link.dataset.letter === active;
      link.classList.toggle('is-active', on);
      if (on) link.setAttribute('aria-current', 'true');
      else link.removeAttribute('aria-current');
      link.href = `/${query({ q: '', letter: link.dataset.letter, domain: state.domain, page: 1 })}`;
    });
    selects.forEach((select) => {
      select.value = state.domain;
      select.classList.toggle('has-value', state.domain !== '');
    });
    tries.forEach((link) => {
    link.addEventListener('click', (event) => {
      if (!plain(event)) return;
      event.preventDefault();
      input.value = link.dataset.try;
      state.q = input.value;
      state.letter = '';
      state.page = 1;
      run();
    });
  });

  clears.forEach((link) => {
      link.hidden = state.domain === '';
    });
    if (letterField) letterField.disabled = true;
  };

  let timer = 0;
  let controller = null;
  let newest = 0;

  const show = (html) => {
    meta.classList.remove('is-error');
    const doc = new DOMParser().parseFromString(html, 'text/html');
    const line = doc.querySelector('[data-meta]');
    if (line) {
      meta.textContent = line.textContent;
      line.remove();
    }
    results.replaceChildren(...doc.body.childNodes);
  };

  // The newest search failed: never leave the results of another search.
  const fail = (status) => {
    meta.classList.add('is-error');
    meta.textContent = status === 429
      ? 'Too many requests. Wait a moment, then try again.'
      : 'The search failed. Check your connection, then try again.';
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'button-outline search-retry';
    button.dataset.searchRetry = '';
    button.textContent = 'Try again';
    button.addEventListener('click', () => {
      input.focus();
      run();
    });
    results.replaceChildren(button);
  };

  const run = () => {
    window.clearTimeout(timer);
    sync();
    form.dispatchEvent(new CustomEvent('ink:search'));
    const search = query(state);
    window.history.replaceState(window.history.state, '', `/${search}`);
    const id = ++newest;
    if (controller) controller.abort();
    controller = new AbortController();
    spinner.hidden = false;
    fetch(`/results${search}`, { signal: controller.signal, headers: { accept: 'text/html' } })
      .then((response) => {
        if (!response.ok) throw Object.assign(new Error('search failed'), { status: response.status });
        return response.text();
      })
      .then((html) => {
        if (id === newest) show(html);
      })
      .catch((error) => {
        // Aborted by a newer search, or a search that is not the newest.
        if (id !== newest || error.name === 'AbortError') return;
        fail(error.status || 0);
      })
      .finally(() => {
        if (id === newest) spinner.hidden = true;
      });
  };

  const later = () => {
    window.clearTimeout(timer);
    timer = window.setTimeout(run, 250);
  };

  // A click that opens a new tab or window stays a normal link.
  const plain = (event) => event.button === 0 && !event.metaKey && !event.ctrlKey && !event.shiftKey && !event.altKey;

  input.addEventListener('input', () => {
    state.q = input.value;
    state.page = 1;
    if (input.value) state.letter = '';
    later();
  });

  form.addEventListener('submit', (event) => {
    event.preventDefault();
    run();
  });

  selects.forEach((select) => {
    select.addEventListener('change', () => {
      state.domain = select.value;
      state.page = 1;
      run();
    });
  });

  letters.forEach((link) => {
    link.addEventListener('click', (event) => {
      if (!plain(event)) return;
      event.preventDefault();
      state.letter = link.dataset.letter;
      state.q = '';
      state.page = 1;
      input.value = '';
      run();
    });
  });

  tries.forEach((link) => {
    link.addEventListener('click', (event) => {
      if (!plain(event)) return;
      event.preventDefault();
      input.value = link.dataset.try;
      state.q = input.value;
      state.letter = '';
      state.page = 1;
      run();
    });
  });

  clears.forEach((link) => {
    link.addEventListener('click', (event) => {
      if (!plain(event)) return;
      event.preventDefault();
      state.domain = '';
      state.page = 1;
      run();
    });
  });

  results.addEventListener('click', (event) => {
    const link = event.target.closest('a[data-page-link]');
    if (!link || !plain(event)) return;
    event.preventDefault();
    const next = Number.parseInt(new URL(link.href).searchParams.get('page') || '1', 10);
    state.page = next > 1 ? next : 1;
    run();
  });

  sync();
  // Text typed before this script loaded: search it now.
  if (input.value !== (address.get('q') || '')) {
    state.letter = '';
    later();
  }
})();
