const themeButton = document.querySelector('.theme-toggle');

function updateThemeButton() {
  const dark = document.documentElement.dataset.theme === 'dark';
  themeButton.setAttribute('aria-label', `Switch to ${dark ? 'light' : 'dark'} theme`);
  themeButton.setAttribute('aria-pressed', String(dark));
}

updateThemeButton();
themeButton.hidden = false;
themeButton.addEventListener('click', () => {
  const theme = document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark';
  document.documentElement.dataset.theme = theme;
  updateThemeButton();
  try { localStorage.setItem('starlight-theme', theme); } catch {}
});

for (const button of document.querySelectorAll('[data-copy]')) {
  button.hidden = false;
  button.addEventListener('click', async () => {
    const status = document.querySelector('#copy-status');
    try {
      await navigator.clipboard.writeText(button.dataset.copy);
      button.textContent = 'Copied';
      status.textContent = `Copied: ${button.dataset.copy}`;
      setTimeout(() => { button.textContent = 'Copy'; }, 1800);
    } catch {
      status.textContent = 'Copy unavailable. Select and copy the command text.';
    }
  });
}

// On wide screens the walkthrough shows one step at a time, picked from a list of all of them.
(function () {
  var steps = document.querySelector('.steps');
  if (!steps) return;
  var stepper = document.createElement('div');
  stepper.className = 'stepper';
  var nav = document.createElement('nav');
  nav.className = 'step-nav';
  nav.setAttribute('aria-label', 'Walkthrough steps');
  var pairs = [];
  function show(step) {
    pairs.forEach(function (pair) {
      var on = pair[1] === step;
      pair[1].classList.toggle('is-active', on);
      if (on) pair[0].setAttribute('aria-current', 'step');
      else pair[0].removeAttribute('aria-current');
      pair[0].setAttribute('aria-expanded', String(on));
    });
  }
  Array.prototype.forEach.call(steps.children, function (el) {
    if (el.classList.contains('step-group')) {
      var group = document.createElement('p');
      group.className = 'step-nav-group';
      group.textContent = el.textContent;
      nav.append(group);
    } else if (el.classList.contains('step')) {
      var button = document.createElement('button');
      button.type = 'button';
      var n = document.createElement('span');
      n.className = 'n';
      var label = el.querySelector('.num').textContent.split('·');
      n.textContent = label[0].trim();
      var t = document.createElement('span');
      t.textContent = label[1].trim();
      button.append(n, t);
      el.id = el.id || 'step-' + label[0].trim();
      el.tabIndex = -1;
      button.setAttribute('aria-controls', el.id);
      button.addEventListener('click', function () {
        show(el);
        // Screen readers follow focus to the step that just appeared.
        el.focus({ preventScroll: true });
      });
      nav.append(button);
      pairs.push([button, el]);
    }
  });
  steps.before(stepper);
  stepper.append(nav, steps);
  show(pairs[0][1]);
})();
