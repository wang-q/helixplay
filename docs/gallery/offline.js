(function () {
  const data = window.GALLERY;
  const scenes = data.scenes;
  const state = { index: 0, lang: "zh", timer: null };

  const UI = {
    zh: {
      tagline: "把生物信息学的经典算法，一格一格地放给你看",
      interactive: "交互演示",
      play: "播放",
      pause: "暂停",
      handout: "讲义",
      hint: "← / → 翻屏 · 空格 播放或暂停 · 分享链接可带 #屏id",
      foot: "五十一屏 · 十类 · 中英双语 · 无需 WebGPU",
      source: "源码与讲义",
    },
    en: {
      tagline: "Classic bioinformatics algorithms, revealed one cell at a time",
      interactive: "Interactive demo",
      play: "Play",
      pause: "Pause",
      handout: "Handout",
      hint: "← / → to browse · Space to play or pause · share with #scene-id",
      foot: "51 screens · 10 sections · bilingual · no WebGPU needed",
      source: "Source & handouts",
    },
  };

  function t(key) {
    return UI[state.lang][key];
  }

  function sectionOf(scene) {
    return data.sections.find((s) => s.key === scene.category);
  }

  function render() {
    const scene = scenes[state.index];
    const text = scene[state.lang];
    const section = sectionOf(scene);

    document.documentElement.lang = state.lang;
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      el.textContent = t(el.dataset.i18n);
    });
    document.getElementById("lang").textContent = state.lang === "zh" ? "EN" : "中";
    document.getElementById("play").textContent = state.timer ? t("pause") : t("play");

    const media = document.getElementById("media");
    media.replaceChildren();
    if (scene.thumb) {
      const img = document.createElement("img");
      img.src = scene.thumb;
      img.alt = text.name;
      img.loading = "lazy";
      media.appendChild(img);
    } else {
      const ph = document.createElement("span");
      ph.className = "placeholder";
      ph.textContent = scene.id;
      media.appendChild(ph);
    }

    document.getElementById("caption").textContent = scene.id;
    document.getElementById("section").textContent = section
      ? section[state.lang]
      : scene.category;
    document.getElementById("progress").textContent =
      `${state.index + 1} / ${scenes.length}`;

    const detail = document.getElementById("detail");
    detail.replaceChildren();
    const h2 = document.createElement("h2");
    h2.textContent = text.name;
    const sub = document.createElement("p");
    sub.className = "subtitle";
    sub.textContent = text.subtitle;
    const tag = document.createElement("p");
    tag.className = "tagline";
    tag.textContent = text.tagline;
    detail.append(h2, sub, tag);

    if (text.handout.length) {
      const box = document.createElement("div");
      box.className = "handout";
      const label = document.createElement("strong");
      label.textContent = t("handout") + " · ";
      box.appendChild(label);
      text.handout.forEach((paragraph) => {
        const p = document.createElement("p");
        p.textContent = paragraph;
        box.appendChild(p);
      });
      detail.appendChild(box);
    }

    if (location.hash.slice(1) !== scene.id) {
      history.replaceState(null, "", "#" + scene.id);
    }
  }

  function go(delta) {
    state.index = (state.index + delta + scenes.length) % scenes.length;
    render();
  }

  function togglePlay() {
    if (state.timer) {
      clearInterval(state.timer);
      state.timer = null;
    } else {
      state.timer = setInterval(() => go(1), 2600);
    }
    render();
  }

  document.getElementById("prev").addEventListener("click", () => go(-1));
  document.getElementById("next").addEventListener("click", () => go(1));
  document.getElementById("play").addEventListener("click", togglePlay);
  document.getElementById("lang").addEventListener("click", () => {
    state.lang = state.lang === "zh" ? "en" : "zh";
    render();
  });
  document.addEventListener("keydown", (event) => {
    if (event.key === "ArrowLeft") go(-1);
    else if (event.key === "ArrowRight") go(1);
    else if (event.code === "Space") {
      event.preventDefault();
      togglePlay();
    }
  });
  window.addEventListener("hashchange", () => {
    const index = scenes.findIndex((s) => s.id === location.hash.slice(1));
    if (index >= 0 && index !== state.index) {
      state.index = index;
      render();
    }
  });

  const initial = scenes.findIndex((s) => s.id === location.hash.slice(1));
  if (initial >= 0) state.index = initial;
  render();
})();
