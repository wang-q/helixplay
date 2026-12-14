(function () {
  // Light by default; the choice persists across pages and reloads.
  const KEY = "helixplay-theme";
  const root = document.documentElement;
  const saved = localStorage.getItem(KEY);
  root.dataset.theme = saved === "dark" ? "dark" : "light";

  function paint(button) {
    if (!button) return;
    const dark = root.dataset.theme === "dark";
    button.textContent = dark ? "☀" : "☾";
    button.setAttribute("aria-label", dark ? "Light mode" : "Dark mode");
    button.title = dark ? "Light mode" : "Dark mode";
  }

  function toggle() {
    root.dataset.theme = root.dataset.theme === "dark" ? "light" : "dark";
    localStorage.setItem(KEY, root.dataset.theme);
    document.querySelectorAll("#theme").forEach(paint);
    // The figure frames ship in two colourways, so anything showing one has to
    // swap its source when the theme flips.
    document.dispatchEvent(
      new CustomEvent("themechange", { detail: root.dataset.theme })
    );
  }

  function init() {
    const buttons = document.querySelectorAll("#theme");
    buttons.forEach((button) => {
      paint(button);
      button.addEventListener("click", toggle);
    });
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
