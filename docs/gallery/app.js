(function () {
  const data = window.GALLERY;
  const state = { lang: "zh", q: "" };

  const UI = {
    zh: {
      tagline: "把生物信息学的经典算法，一格一格地放给你看",
      search: "筛选",
      foot: "五十一屏 · 十类 · 中英双语",
      source: "源码与讲义",
      count: (n) => `${n} 屏`,
      open: "打开演示",
      empty: "没有匹配的屏",
      handout: "讲义",
    },
    en: {
      tagline: "Classic bioinformatics algorithms, revealed one cell at a time",
      search: "Filter",
      foot: "51 screens · 10 sections · bilingual",
      source: "Source & handouts",
      count: (n) => `${n} screens`,
      open: "Open demo",
      empty: "No matching screens",
      handout: "Handout",
    },
  };

  // Cards preview a mid-timeline frame straight from the timeline itself, so
  // the light and dark colourways share one asset instead of two JPEG copies.
  function thumbPath(scene) {
    const dir =
      document.documentElement.dataset.theme === "dark" ? "frames" : "frames-light";
    const tick = String(scene.thumbTick).padStart(2, "0");
    return `${dir}/${scene.id}-${tick}.svg`;
  }

  function t(key, ...args) {
    const v = UI[state.lang][key];
    return typeof v === "function" ? v(...args) : v;
  }

  function staticLabels() {
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      el.textContent = t(el.dataset.i18n);
    });
    document.documentElement.lang = state.lang;
    document.getElementById("lang").textContent = state.lang === "zh" ? "EN" : "中";
  }

  function matches(scene) {
    if (!state.q) return true;
    const q = state.q.toLowerCase();
    const text = [
      scene.id,
      ...scene.aliases,
      scene.zh.name,
      scene.zh.subtitle,
      scene.en.name,
      scene.en.subtitle,
      ...scene.zh.handout,
      ...scene.en.handout,
    ].join(" ").toLowerCase();
    return text.includes(q);
  }

  function card(scene) {
    const s = scene[state.lang];
    const a = document.createElement("a");
    a.className = "card";
    a.href = `offline.html?scene=${encodeURIComponent(scene.id)}`;
    a.setAttribute("aria-label", `${s.name} — ${t("open")}`);

    const media = document.createElement("div");
    media.className = "thumb";
    if (scene.thumbTick !== null && scene.thumbTick !== undefined) {
      const img = document.createElement("img");
      img.src = thumbPath(scene);
      img.alt = s.name;
      img.loading = "lazy";
      media.appendChild(img);
    } else {
      const ph = document.createElement("span");
      ph.className = "placeholder";
      ph.textContent = scene.id;
      media.appendChild(ph);
    }

    const body = document.createElement("div");
    body.className = "card-body";
    const title = document.createElement("h3");
    title.textContent = s.name;
    const sub = document.createElement("p");
    sub.className = "subtitle";
    sub.textContent = s.subtitle;
    const tag = document.createElement("p");
    tag.className = "tagline";
    tag.textContent = s.tagline;
    body.append(title, sub, tag);

    if (s.handout.length) {
      const note = document.createElement("details");
      const summary = document.createElement("summary");
      summary.textContent = t("handout");
      const list = document.createElement("div");
      list.className = "handout";
      s.handout.forEach((p) => {
        const line = document.createElement("p");
        line.textContent = p;
        list.appendChild(line);
      });
      note.append(summary, list);
      body.appendChild(note);
    }

    const go = document.createElement("span");
    go.className = "go";
    go.textContent = t("open") + " →";
    body.appendChild(go);

    a.append(media, body);
    return a;
  }

  function render() {
    staticLabels();
    const main = document.getElementById("gallery");
    main.replaceChildren();
    let visible = 0;

    data.sections.forEach((section) => {
      const scenes = data.scenes.filter(
        (s) => s.category === section.key && matches(s)
      );
      if (!scenes.length) return;
      visible += scenes.length;

      const sec = document.createElement("section");
      const head = document.createElement("div");
      head.className = "section-head";
      const h2 = document.createElement("h2");
      h2.textContent = section[state.lang];
      const n = document.createElement("span");
      n.textContent = t("count", scenes.length);
      head.append(h2, n);

      const grid = document.createElement("div");
      grid.className = "grid";
      scenes.forEach((s) => grid.appendChild(card(s)));
      sec.append(head, grid);
      main.appendChild(sec);
    });

    if (!visible) {
      const p = document.createElement("p");
      p.className = "empty";
      p.textContent = t("empty");
      main.appendChild(p);
    }
  }

  document.getElementById("lang").addEventListener("click", () => {
    state.lang = state.lang === "zh" ? "en" : "zh";
    render();
  });
  document.getElementById("q").addEventListener("input", (e) => {
    state.q = e.target.value.trim();
    render();
  });
  // Card previews come from one of two colourway timelines, so re-render.
  document.addEventListener("themechange", render);

  render();
})();
