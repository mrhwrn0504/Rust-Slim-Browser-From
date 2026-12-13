(function () {
  const form = document.getElementById("search-form");
  const input = document.getElementById("q");
  const toggle = document.getElementById("engine-toggle");
  const menu = document.getElementById("engine-menu");
  const engineIcon = document.getElementById("engine-icon");
  const label = document.getElementById("engine-label");
  const optButtons = Array.from(document.querySelectorAll(".engine-opt"));
  const ENGINE_MARKS = {
    bing: '<svg viewBox="0 0 24 24" aria-hidden="true"><path fill="#00809D" d="M5.5 2.4 13.7 5.7v4.9l4.8-2.4v6.2l-8.9 4.8-4.1-2.7v-5l4.2 2.8 2.9-1.5-7.1-4.2z"/><path fill="#0078D4" d="M5.5 2.4 9.7 4v8.1l-4.2-2.6z"/></svg>',
    google: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M19.8 12.1h-7.2" fill="none" stroke="#4285F4" stroke-width="3.2" stroke-linecap="round"/><path d="M19.8 12.1a8 8 0 0 1-3.2 6.3" fill="none" stroke="#4285F4" stroke-width="3.2" stroke-linecap="round"/><path d="M16.6 18.4a8 8 0 0 1-9.6.1" fill="none" stroke="#34A853" stroke-width="3.2" stroke-linecap="round"/><path d="M7 18.5a8 8 0 0 1 0-13" fill="none" stroke="#FBBC05" stroke-width="3.2" stroke-linecap="round"/><path d="M7 5.5a8 8 0 0 1 10.1-.2" fill="none" stroke="#EA4335" stroke-width="3.2" stroke-linecap="round"/></svg>',
    baidu: '<svg viewBox="0 0 24 24" aria-hidden="true"><ellipse cx="6" cy="6.7" rx="2.1" ry="2.8" fill="#2932E1"/><ellipse cx="11.7" cy="4.9" rx="2.1" ry="2.8" fill="#2932E1"/><ellipse cx="17.1" cy="6.6" rx="2.1" ry="2.8" fill="#E53935"/><ellipse cx="20" cy="11.4" rx="2" ry="2.6" fill="#2932E1"/><path d="M11.9 10.1c-2.2 0-5.8 4.2-5.8 6.7 0 1.7 1.2 2.6 2.8 2.1 1.2-.4 1.9-.4 3-.1 1.3.4 2.2.6 3.2 0 1.4-.8 1.1-2.7-.3-4.8-1-1.6-1.9-3.9-2.9-3.9z" fill="#2932E1"/></svg>'
  };
  const SITE_MARKS = {
    bing: ENGINE_MARKS.bing,
    douyin: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M13.5 4v11.1a3.7 3.7 0 1 1-3-3.6" fill="none" stroke="#25F4EE" stroke-width="3" stroke-linecap="round"/><path d="M14.5 3.3v10.9a3.6 3.6 0 1 1-3-3.6" fill="none" stroke="#FE2C55" stroke-width="2.4" stroke-linecap="round"/><path d="M13.9 3.2c.4 2.1 1.6 3.4 3.7 4" fill="none" stroke="#18181B" stroke-width="3" stroke-linecap="round"/></svg>',
    baidu: ENGINE_MARKS.baidu,
    bili: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="m8 4 3 3M16 4l-3 3" fill="none" stroke="#00A1D6" stroke-width="1.8" stroke-linecap="round"/><rect x="3.5" y="7" width="17" height="13" rx="3.2" fill="#00A1D6"/><circle cx="9" cy="12.4" r="1.3" fill="white"/><circle cx="15" cy="12.4" r="1.3" fill="white"/><path d="M9 16c1.8 1.4 4.2 1.4 6 0" fill="none" stroke="white" stroke-width="1.4" stroke-linecap="round"/></svg>',
    zhihu: '<svg viewBox="0 0 24 24" aria-hidden="true"><text x="3" y="18" fill="#056DE8" font-family="Microsoft YaHei UI, sans-serif" font-size="17" font-weight="700">知</text></svg>',
    gh: '<svg viewBox="0 0 24 24" aria-hidden="true"><path fill="#24292F" d="M12 2.2a9.8 9.8 0 0 0-3.1 19.1c.5.1.7-.2.7-.5v-1.7c-2.8.6-3.4-1.2-3.4-1.2-.4-1.1-1.1-1.4-1.1-1.4-.9-.6.1-.6.1-.6 1 .1 1.5 1 1.5 1 .9 1.5 2.3 1.1 2.9.8.1-.7.4-1.1.7-1.4-2.3-.3-4.7-1.1-4.7-4.8 0-1 .4-1.9 1-2.5-.1-.2-.4-1.2.1-2.4 0 0 .8-.3 2.6 1a8.5 8.5 0 0 1 4.8 0c1.8-1.3 2.6-1 2.6-1 .5 1.2.2 2.2.1 2.4.7.6 1 1.5 1 2.5 0 3.7-2.4 4.5-4.7 4.8.4.3.7 1 .7 1.9v2.6c0 .3.2.6.7.5A9.8 9.8 0 0 0 12 2.2z"/></svg>'
  };
  optButtons.forEach((button) => {
    const icon = button.querySelector(".provider-icon");
    if (icon) icon.innerHTML = ENGINE_MARKS[button.dataset.engine] || "";
  });
  const shortcutsEl = document.getElementById("shortcuts");
  const addModal = document.getElementById("add-modal");
  const addForm = document.getElementById("add-form");
  const addName = document.getElementById("add-name");
  const addUrl = document.getElementById("add-url");
  const addCancel = document.getElementById("add-cancel");
  let addModalTrigger = null;
  let addModalClosing = false;
  let addModalCloseTimer = 0;
  const finishCloseAddModal = () => {
    if (!addModalClosing) return;
    addModal.hidden = true;
    addModal.classList.remove("is-closing");
    addModal.inert = false;
    addModalClosing = false;
    addModalCloseTimer = 0;
  };
  const closeAddModal = () => {
    if (addModal.hidden || addModalClosing) return;
    const returnTarget = addModalTrigger && addModalTrigger.isConnected
      ? addModalTrigger
      : document.getElementById("add-shortcut-btn");
    addModalTrigger = null;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      addModal.hidden = true;
      addModal.inert = false;
      if (returnTarget) returnTarget.focus();
      return;
    }
    addModalClosing = true;
    addModal.inert = true;
    addModal.classList.add("is-closing");
    if (returnTarget) returnTarget.focus();
    addModalCloseTimer = window.setTimeout(finishCloseAddModal, 130);
  };

  const ENGINES = {
    bing:   { name: "Bing", placeholder: "使用 Bing 搜索，或输入网址...", url: "https://cn.bing.com/search?q=" },
    google: { name: "Google", placeholder: "使用 Google 搜索，或输入网址...", url: "https://www.google.com/search?q=" },
    baidu:  { name: "Baidu", placeholder: "使用 Baidu 搜索，或输入网址...", url: "https://www.baidu.com/s?wd=" }
  };

  const DEFAULT_SITES = [
    { name: "Bing", url: "https://cn.bing.com/", icon: "B", cls: "bing" },
    { name: "抖音",     url: "https://www.douyin.com/", icon: "抖", cls: "douyin" },
    { name: "Baidu",    url: "https://www.baidu.com/", icon: "度", cls: "baidu" },
    { name: "哔哩哔哩", url: "https://www.bilibili.com/", icon: "B", cls: "bili" },
    { name: "知乎",     url: "https://www.zhihu.com/", icon: "知", cls: "zhihu" },
    { name: "GitHub",   url: "https://github.com/", icon: "G", cls: "gh" }
  ];

  let currentEngine = "bing";
  let customSites = [];

  try {
    const lsEng = localStorage.getItem("browser_engine_v1");
    if (lsEng && ENGINES[lsEng]) currentEngine = lsEng;
    const lsSites = localStorage.getItem("browser_custom_sites_v1");
    if (lsSites) customSites = JSON.parse(lsSites) || [];
  } catch (e) {}

  const applyEngine = (key, persist) => {
    if (!ENGINES[key]) key = "bing";
    currentEngine = key;
    const e = ENGINES[key];
    engineIcon.className = "provider-icon " + key;
    engineIcon.innerHTML = ENGINE_MARKS[key] || "";
    label.textContent = e.name;
    input.placeholder = e.placeholder;
    optButtons.forEach((b) => b.classList.toggle("active", b.dataset.engine === key));
    if (persist) {
      try { localStorage.setItem("browser_engine_v1", key); } catch (err) {}
      if (typeof window.RPMSendAsyncMessage === "function") {
        window.RPMSendAsyncMessage("ActivityStream:ContentToMain", { type: "FORM_SET_ENGINE", data: key });
      }
    }
  };

  const saveCustomSites = () => {
    const raw = JSON.stringify(customSites);
    try { localStorage.setItem("browser_custom_sites_v1", raw); } catch (err) {}
    if (typeof window.RPMSendAsyncMessage === "function") {
      window.RPMSendAsyncMessage("ActivityStream:ContentToMain", { type: "FORM_SET_SHORTCUTS", data: raw });
    }
  };

  const renderShortcuts = () => {
    shortcutsEl.textContent = "";
    const makeCard = (site, customIdx) => {
      const item = document.createElement("div");
      item.className = "tile-item";
      const link = document.createElement("a");
      link.className = "tile-link";
      link.href = site.url;

      const tile = document.createElement("div");
      tile.className = "tile";
      const badge = document.createElement("div");
      badge.className = "tile-badge " + (site.cls || "custom");
      const siteMark = SITE_MARKS[site.cls];
      if (siteMark) {
        badge.innerHTML = siteMark;
        badge.setAttribute("aria-hidden", "true");
      } else {
        badge.textContent = site.icon || (site.name ? site.name.slice(0, 1).toUpperCase() : "W");
      }
      tile.appendChild(badge);
      link.appendChild(tile);

      const sp = document.createElement("span");
      sp.className = "label";
      sp.textContent = site.name;
      link.appendChild(sp);
      item.appendChild(link);

      if (customIdx >= 0) {
        const del = document.createElement("button");
        del.type = "button";
        del.className = "tile-del";
        del.textContent = "×";
        del.title = "移除";
        del.addEventListener("click", () => {
          customSites.splice(customIdx, 1);
          saveCustomSites();
          renderShortcuts();
        });
        item.appendChild(del);
      }
      return item;
    };

    DEFAULT_SITES.forEach((s) => shortcutsEl.appendChild(makeCard(s, -1)));
    customSites.forEach((s, idx) => shortcutsEl.appendChild(makeCard(s, idx)));

    const addBtn = document.createElement("button");
    addBtn.type = "button";
    addBtn.id = "add-shortcut-btn";
    addBtn.className = "tile-item tile-add";
    const addTile = document.createElement("div");
    addTile.className = "tile";
    addTile.textContent = "+";
    const addLbl = document.createElement("span");
    addLbl.className = "label";
    addLbl.textContent = "添加";
    addBtn.appendChild(addTile);
    addBtn.appendChild(addLbl);
    addBtn.addEventListener("click", () => {
      if (addModalCloseTimer) {
        window.clearTimeout(addModalCloseTimer);
        addModalCloseTimer = 0;
      }
      addModalClosing = false;
      addModal.inert = false;
      addModal.classList.remove("is-closing");
      addModalTrigger = addBtn;
      addModal.hidden = false;
      addName.value = "";
      addUrl.value = "https://";
      addName.focus();
    });
    shortcutsEl.appendChild(addBtn);
  };

  // Dropdown behavior
  const setMenuOpen = (open) => {
    menu.hidden = !open;
    toggle.setAttribute("aria-expanded", open ? "true" : "false");
  };
  toggle.addEventListener("click", (e) => {
    e.stopPropagation();
    setMenuOpen(menu.hidden);
  });
  optButtons.forEach((btn) => {
    btn.addEventListener("click", (e) => {
      e.stopPropagation();
      applyEngine(btn.dataset.engine, true);
      setMenuOpen(false);
      input.focus();
    });
  });
  document.addEventListener("click", () => setMenuOpen(false));
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      setMenuOpen(false);
      if (!addModal.hidden) closeAddModal();
      return;
    }
    if (e.key === "Tab" && !addModal.hidden && !addModalClosing) {
      const focusable = Array.from(addModal.querySelectorAll("input:not([disabled]), button:not([disabled])"));
      if (!focusable.length) {
        e.preventDefault();
        addForm.focus();
        return;
      }
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      if (e.shiftKey && document.activeElement === first) {
        e.preventDefault();
        last.focus();
      } else if (!e.shiftKey && document.activeElement === last) {
        e.preventDefault();
        first.focus();
      }
    }
  });

  // Add shortcut modal behavior
  addCancel.addEventListener("click", closeAddModal);
  addModal.addEventListener("click", (e) => { if (e.target === addModal) closeAddModal(); });
  addForm.addEventListener("submit", (e) => {
    e.preventDefault();
    const name = addName.value.trim();
    let url = addUrl.value.trim();
    if (!name || !url) return;
    if (!/^https?:\/\//i.test(url)) url = "https://" + url;
    customSites.push({ name, url, icon: name.slice(0, 1).toUpperCase(), cls: "custom" });
    saveCustomSites();
    renderShortcuts();
    closeAddModal();
  });

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const val = input.value.trim();
    if (!val) return;
    if (/^https?:\/\//i.test(val)) { window.location.href = val; return; }
    if (!/\s/.test(val) && /^[a-zA-Z0-9-]+(\.[a-zA-Z]{2,})(:\d+)?(\/.*)?$/.test(val)) {
      window.location.href = "https://" + val;
      return;
    }
    window.location.href = ENGINES[currentEngine].url + encodeURIComponent(val);
  });

  // Sync persisted prefs via allowlisted RemotePageManager channel (about:home, about:newtab & restarts)
  const reqParentPrefs = () => {
    if (typeof window.RPMSendAsyncMessage === "function") {
      window.RPMSendAsyncMessage("ActivityStream:ContentToMain", { type: "FORM_GET_PREFS" });
    }
  };
  if (typeof window.RPMAddMessageListener === "function") {
    window.RPMAddMessageListener("ActivityStream:MainToContent", (msg) => {
      const payload = msg && msg.data;
      if (!payload || payload.type !== "FORM_PREFS" || !payload.data) return;
      const d = payload.data;
      if (d.engine && d.engine !== currentEngine && ENGINES[d.engine]) {
        applyEngine(d.engine, false);
        try { localStorage.setItem("browser_engine_v1", d.engine); } catch (e) {}
      }
      if (typeof d.shortcuts === "string") {
        try {
          const parsed = JSON.parse(d.shortcuts);
          if (Array.isArray(parsed) && JSON.stringify(parsed) !== JSON.stringify(customSites)) {
            customSites = parsed;
            try { localStorage.setItem("browser_custom_sites_v1", d.shortcuts); } catch (e) {}
            renderShortcuts();
          }
        } catch (err) {}
      }
    });
  }
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "visible") reqParentPrefs();
  });
  applyEngine(currentEngine, false);
  renderShortcuts();
  reqParentPrefs();

  {
  // Pre-rendered crystal snow, capped at 30fps and paused while hidden.
  const canvas = document.getElementById("snow-canvas");
  let ctx;
  const snowBtn = document.getElementById("snow-badge");
  const snowMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
  const snowPrefKey = "aether.startpage.snowEnabled";
  const readSnowPref = () => {
    try { return localStorage.getItem(snowPrefKey); }
    catch (err) { return null; }
  };
  let snowEnabled = !snowMotion.matches && readSnowPref() !== "false";
  let rafId = 0;
  let lastDraw = 0, nextDraw = 0;
  let W = 0, H = 0;
  let windowFocused = true;
  let idlePaused = false;
  let idleTimer = 0;
  let lastActivityAt = 0;
  const IDLE_PAUSE_MS = 6000;
  const canAnimateSnow = () =>
    snowEnabled && windowFocused && document.visibilityState !== "hidden" && !idlePaused;

  const makeCrystalSprite = (size, strokeCol, fillCol) => {
    const c = document.createElement("canvas");
    c.width = size; c.height = size;
    const g = c.getContext("2d");
    const mid = size / 2;
    const R = size * 0.42;
    g.translate(mid, mid);
    g.strokeStyle = strokeCol;
    g.fillStyle = fillCol;
    g.lineCap = "round";
    g.lineWidth = Math.max(1.0, size * 0.048);
    for (let i = 0; i < 6; i++) {
      g.save();
      g.rotate((i * Math.PI) / 3);
      g.beginPath();
      g.moveTo(0, 0);
      g.lineTo(0, -R);
      // Two pairs of dendritic crystal side-branches
      const b1 = R * 0.44, b2 = R * 0.72;
      g.moveTo(0, -b1); g.lineTo(-R * 0.24, -b1 - R * 0.18);
      g.moveTo(0, -b1); g.lineTo( R * 0.24, -b1 - R * 0.18);
      g.moveTo(0, -b2); g.lineTo(-R * 0.16, -b2 - R * 0.13);
      g.moveTo(0, -b2); g.lineTo( R * 0.16, -b2 - R * 0.13);
      g.stroke();
      g.restore();
    }
    g.beginPath();
    g.arc(0, 0, Math.max(1.2, size * 0.08), 0, Math.PI * 2);
    g.fill();
    return c;
  };

  let sprites;
  const buildSprites = () => [
    makeCrystalSprite(26, "rgba(104, 144, 198, 0.72)", "rgba(255, 255, 255, 0.9)"),
    makeCrystalSprite(32, "rgba(124, 156, 212, 0.68)", "rgba(255, 255, 255, 0.9)"),
    makeCrystalSprite(22, "rgba(148, 163, 184, 0.72)", "rgba(248, 250, 252, 0.9)"),
    makeCrystalSprite(28, "rgba(202, 152, 72, 0.56)",  "rgba(255, 251, 235, 0.9)")
  ];

  const flakes = [];
  const COUNT = 12;
  const FRAME_INTERVAL = 1000 / 30;
  const resize = () => {
    const width = window.innerWidth, height = window.innerHeight;
    if (!canAnimateSnow()) return;
    if (canvas.width === width && canvas.height === height && W === width && H === height) return;
    if (W && H) for (const f of flakes) {
      f.x *= width / W;
      f.y *= height / H;
    }
    if (canvas.width !== width) canvas.width = width;
    W = width;
    if (canvas.height !== height) canvas.height = height;
    H = height;
  };
  const makeFlake = (randomY) => ({
    x: Math.random() * (W || 1180),
    y: randomY ? Math.random() * (H || 840) : -24,
    vy: 0.65 + Math.random() * 0.95,
    vx: (Math.random() - 0.5) * 0.35,
    phase: Math.random() * Math.PI * 2,
    rot: Math.random() * Math.PI * 2,
    vrot: (Math.random() - 0.5) * 0.018,
    alpha: 0.3 + Math.random() * 0.3,
    scale: 0.58 + Math.random() * 0.55,
    sprite: sprites[Math.random() < 0.85 ? Math.floor(Math.random() * 3) : 3]
  });

  canvas.width = canvas.height = 0;
  let resizeFrame = 0;
  window.addEventListener("resize", () => {
    if (!resizeFrame) resizeFrame = requestAnimationFrame(() => {
      resizeFrame = 0;
      resize();
      lastDraw = 0;
    });
  });

  const tick = (now) => {
    rafId = 0;
    if (!canAnimateSnow()) {
      rafId = 0;
      return;
    }
    if (lastDraw && now + 0.75 < nextDraw) {
      scheduleNextFrame();
      return;
    }
    const frameScale = lastDraw ? Math.min((now - lastDraw) / (1000 / 30), 1.5) : 1;
    // Keep the scheduled cadence independent of refresh-rate rounding.
    nextDraw = (lastDraw && now - nextDraw < FRAME_INTERVAL ? nextDraw : now) + FRAME_INTERVAL;
    lastDraw = now;
    // Clear only prior flake bounds; redraw all current sprites to preserve overlaps.
    for (let i = 0; i < flakes.length; i++) {
      const f = flakes[i];
      const clearRadius = Math.ceil(f.sprite.width * f.scale * 0.72) + 1;
      ctx.clearRect(f.x - clearRadius, f.y - clearRadius, clearRadius * 2, clearRadius * 2);
    }
    for (let i = 0; i < flakes.length; i++) {
      const f = flakes[i];
      f.phase += 0.016 * frameScale;
      f.rot += f.vrot * frameScale;
      f.y += f.vy * frameScale;
      f.x += (f.vx + Math.sin(f.phase) * 0.35) * frameScale;
      if (f.y > H + 26) Object.assign(f, makeFlake(false));
      if (f.x > W + 26) f.x = -24;
      else if (f.x < -26) f.x = W + 24;

      const s = f.sprite.width * f.scale;
      ctx.save();
      ctx.globalAlpha = f.alpha;
      ctx.translate(f.x, f.y);
      ctx.rotate(f.rot);
      ctx.drawImage(f.sprite, -s / 2, -s / 2, s, s);
      ctx.restore();
    }
    scheduleNextFrame();
  };

  const scheduleNextFrame = () => {
    if (rafId || !canAnimateSnow()) return;
    rafId = requestAnimationFrame(tick);
  };

  const pauseSnowForIdle = () => {
    idleTimer = 0;
    idlePaused = true;
    if (rafId) { cancelAnimationFrame(rafId); rafId = 0; }
    lastDraw = 0;
  };
  const armSnowIdleTimer = () => {
    if (idleTimer) clearTimeout(idleTimer);
    if (!snowEnabled || !windowFocused || document.visibilityState === "hidden") return;
    idleTimer = window.setTimeout(pauseSnowForIdle, IDLE_PAUSE_MS);
  };
  const startSnow = () => {
    if (!rafId && canAnimateSnow()) {
      resize();
      ctx ??= canvas.getContext("2d");
      if (!ctx) return;
      sprites ??= buildSprites();
      if (!flakes.length) for (let i = 0; i < COUNT; i++) flakes.push(makeFlake(true));
      lastDraw = 0;
      rafId = requestAnimationFrame(tick);
    }
    armSnowIdleTimer();
  };
  const stopSnow = () => {
    if (idleTimer) { clearTimeout(idleTimer); idleTimer = 0; }
    if (rafId) { cancelAnimationFrame(rafId); rafId = 0; }
    lastDraw = 0;
    if (resizeFrame) cancelAnimationFrame(resizeFrame);
    resizeFrame = 0;
    canvas.width = canvas.height = 0;
  };
  const noteUserActivity = () => {
    const now = performance.now();
    if (!idlePaused && now - lastActivityAt < 300) return;
    lastActivityAt = now;
    if (!snowEnabled || !windowFocused || document.visibilityState === "hidden") return;
    const wasPaused = idlePaused;
    idlePaused = false;
    if (wasPaused) startSnow();
    else armSnowIdleTimer();
  };
  const syncSnowButton = () => {
    snowBtn.classList.toggle("paused", !snowEnabled);
    snowBtn.setAttribute("aria-pressed", String(snowEnabled));
    snowBtn.title = snowEnabled ? "点击暂停飘雪" : "点击开启飘雪";
  };
  const setSnowEnabled = (enabled, persist = true) => {
    snowEnabled = !snowMotion.matches && enabled;
    idlePaused = false;
    if (persist) {
      try { localStorage.setItem(snowPrefKey, String(snowEnabled)); }
      catch (err) {}
    }
    syncSnowButton();
    if (snowEnabled) startSnow();
    else stopSnow();
  };
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "visible") {
      windowFocused = true;
      idlePaused = false;
      startSnow();
    } else stopSnow();
  });
  window.addEventListener("blur", () => {
    windowFocused = false;
    if (idleTimer) { clearTimeout(idleTimer); idleTimer = 0; }
    if (rafId) { cancelAnimationFrame(rafId); rafId = 0; }
    lastDraw = 0;
  });
  window.addEventListener("focus", () => {
    windowFocused = true;
    idlePaused = false;
    startSnow();
  });
  ["mousemove", "mousedown", "keydown", "wheel", "touchstart"].forEach((evt) => {
    window.addEventListener(evt, noteUserActivity, { passive: true });
  });
  snowBtn.addEventListener("click", () => setSnowEnabled(!snowEnabled));
  snowMotion.addEventListener("change", event => {
    setSnowEnabled(!event.matches && readSnowPref() !== "false", false);
  });
  syncSnowButton();
  startSnow();
  }

  // Lightweight multi-language startpage localization (auto-follows browser locale)
  (() => {
    const L = {
      en: { ph: "Search with {E}, or enter URL...", add: "Add", modal: "Add Shortcut", name: "Name", url: "URL", cancel: "Cancel", ok: "Add", festive: "Happy Holidays · New Year", snowOn: "Click to pause snow", snowOff: "Click to enable snow", newTab: "New Tab" },
      "zh-TW": { ph: "使用 {E} 搜尋，或輸入網址...", add: "新增", modal: "新增捷徑網頁", name: "網站名稱", url: "網址 URL", cancel: "取消", ok: "確認新增", festive: "節日快樂 · 喜迎新年", snowOn: "點擊暫停飄雪", snowOff: "點擊開啟飄雪", newTab: "新分頁" },
      ja: { ph: "{E} で検索、またはURLを入力...", add: "追加", modal: "ショートカットを追加", name: "サイト名", url: "URL", cancel: "キャンセル", ok: "追加する", festive: "メリークリスマス · 新年", snowOn: "雪を停止", snowOff: "雪を表示", newTab: "新しいタブ" },
      ko: { ph: "{E} 검색 또는 URL 입력...", add: "추가", modal: "바로가기 추가", name: "이름", url: "URL", cancel: "취소", ok: "추가", festive: "즐거운 연말 · 새해", snowOn: "눈 멈추기", snowOff: "눈 켜기", newTab: "새 탭" },
      es: { ph: "Buscar con {E} o escribir URL...", add: "Añadir", modal: "Añadir acceso directo", name: "Nombre", url: "URL", cancel: "Cancelar", ok: "Añadir", festive: "Felices Fiestas · Año Nuevo", snowOn: "Pausar nieve", snowOff: "Activar nieve", newTab: "Nueva pestaña" },
      fr: { ph: "Rechercher avec {E} ou saisir une URL...", add: "Ajouter", modal: "Ajouter un raccourci", name: "Nom", url: "URL", cancel: "Annuler", ok: "Ajouter", festive: "Joyeuses Fêtes · Nouvel An", snowOn: "Mettre en pause la neige", snowOff: "Activer la neige", newTab: "Nouvel onglet" },
      de: { ph: "Mit {E} suchen oder URL eingeben...", add: "Neu", modal: "Verknüpfung hinzufügen", name: "Name", url: "URL", cancel: "Abbrechen", ok: "Hinzufügen", festive: "Frohe Festtage · Neujahr", snowOn: "Schnee pausieren", snowOff: "Schnee aktivieren", newTab: "Neuer Tab" },
      pt: { ph: "Pesquisar no {E} ou digitar URL...", add: "Adicionar", modal: "Adicionar atalho", name: "Nome", url: "URL", cancel: "Cancelar", ok: "Adicionar", festive: "Boas Festas · Ano Novo", snowOn: "Pausar neve", snowOff: "Ativar neve", newTab: "Nova aba" },
      ru: { ph: "Поиск в {E} или введите URL...", add: "Добавить", modal: "Добавить закладку", name: "Название", url: "URL", cancel: "Отмена", ok: "Добавить", festive: "С праздниками · С Новым годом", snowOn: "Остановить снег", snowOff: "Включить снег", newTab: "Новая вкладка" },
      ar: { ph: "ابحث باستخدام {E} أو أدخل رابطاً...", add: "إضافة", modal: "إضافة اختصار", name: "الاسم", url: "الرابط", cancel: "إلغاء", ok: "إضافة", festive: "أعياد سعيدة · عام جديد", snowOn: "إيقاف الثلج", snowOff: "تشغيل الثلج", newTab: "علامة تبويب جديدة" }
    };
    const nl = (navigator.language || "zh-CN").toLowerCase();
    const key = nl.startsWith("zh-tw") || nl.startsWith("zh-hk") ? "zh-TW" : nl.startsWith("zh") ? null : (L[nl.slice(0, 2)] ? nl.slice(0, 2) : "en");
    if (!key) return;
    const t = L[key];
    if (nl.startsWith("ar")) document.documentElement.dir = "rtl";
    document.title = t.newTab;
    const syncLoc = () => { input.placeholder = t.ph.replace("{E}", ENGINES[currentEngine].name); };
    optButtons.forEach((b) => b.addEventListener("click", () => setTimeout(syncLoc, 0)));
    syncLoc();
    const mt = document.getElementById("add-modal-title"); if (mt) mt.textContent = t.modal;
    const ac = document.getElementById("add-cancel"); if (ac) ac.textContent = t.cancel;
    const ap = addForm?.querySelector(".btn-pri"); if (ap) ap.textContent = t.ok;
    const sb = document.getElementById("snow-badge");
    if (sb) {
      const spans = sb.querySelectorAll("span");
      if (spans[1]) spans[1].textContent = t.festive;
    }
    const ab = document.getElementById("add-shortcut-btn");
    const abl = ab?.querySelector(".label"); if (abl) abl.textContent = t.add;
  })();

})();