(() => {
  const preference = window.matchMedia("(prefers-reduced-motion: reduce)");
  const rad = Math.PI / 180;
  let nodes = [], hero = null, frame = 0, scrolling = 0;
  let elapsed = 0, lastFrame = 0;

  function draw() {
    nodes.forEach(({ el, data: [rx, ry, rotation, phase, period] }) => {
      const a = rotation * rad;
      const t = phase * rad + elapsed * 2 * Math.PI / (period * 1000);
      const c = Math.cos(t), s = Math.sin(t), u = Math.cos(a), v = Math.sin(a);
      const x = 432 + rx * c * u - ry * s * v;
      const y = 284 + rx * c * v + ry * s * u;
      const heading = Math.atan2(-rx * s * v + ry * c * u, -rx * s * u - ry * c * v) / rad;
      el.setAttribute("transform", `translate(${x.toFixed(2)} ${y.toFixed(2)}) rotate(${heading.toFixed(2)})`);
    });
  }

  function tick(now) {
    if (lastFrame) elapsed += Math.min(now - lastFrame, 100);
    lastFrame = now;
    draw();
    frame = requestAnimationFrame(tick);
  }

  function update() {
    const height = window.innerHeight;
    const box = hero?.getBoundingClientRect();
    const button = hero?.querySelector(".pulse-orbit-toggle");
    const paused = preference.matches || button?.getAttribute("aria-pressed") === "true";
    const visible = box && box.top < height && box.bottom > 0;
    if (visible && !paused && !document.hidden) {
      if (!frame) frame = requestAnimationFrame(tick);
    } else if (frame) {
      cancelAnimationFrame(frame);
      frame = 0;
      lastFrame = 0;
    }
  }

  function deferUpdate() {
    if (scrolling) return;
    scrolling = requestAnimationFrame(() => { scrolling = 0; update(); });
  }

  function refresh() {
    const nextHero = document.querySelector(".pulse-orbit");
    if (nextHero !== hero) {
      hero = nextHero;
      elapsed = 0;
      lastFrame = 0;
      nodes = Array.from(hero?.querySelectorAll("[data-orbit-node]") || [],
        (el) => ({ el, data: el.dataset.orbitNode.split(",").map(Number) }));
    }
    const button = hero?.querySelector(".pulse-orbit-toggle");
    if (button) {
      button.hidden = preference.matches;
      if (!button.dataset.initialized) {
        button.dataset.initialized = "true";
        button.addEventListener("click", () => {
          const paused = button.getAttribute("aria-pressed") === "true";
          button.setAttribute("aria-pressed", String(!paused));
          update();
        });
      }
    }
    deferUpdate();
  }

  window.addEventListener("scroll", deferUpdate, { passive: true });
  window.addEventListener("resize", deferUpdate);
  document.addEventListener("visibilitychange", deferUpdate);
  preference.addEventListener("change", refresh);
  new MutationObserver((records) => {
    if (records.some(({ addedNodes }) =>
      Array.from(addedNodes).some((node) => node instanceof Element &&
        (node.matches(".pulse-orbit") ||
          node.querySelector(".pulse-orbit"))))) refresh();
  }).observe(document.body, { childList: true, subtree: true });
  refresh();
})();
