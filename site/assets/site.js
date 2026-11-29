// Yakamoz site: tiny, no dependencies, no tracking.
(() => {
  const root = document.documentElement;
  root.classList.add("js");

  // Hero "try it" slider dims the moon, the sea and the screenshot.
  const range = document.getElementById("demo-brightness");
  const out = document.getElementById("demo-value");
  if (range) {
    const apply = () => {
      const v = Number(range.value);
      root.style.setProperty("--lum", (v / 100).toFixed(2));
      range.style.setProperty("--p", v + "%");
      if (out) out.textContent = v + "%";
    };
    range.addEventListener("input", apply);
    // Scroll over the slider changes it by 2 %, like the app.
    range.addEventListener("wheel", (e) => {
      e.preventDefault();
      range.value = String(Math.min(100, Math.max(0, Number(range.value) + (e.deltaY < 0 ? 2 : -2))));
      apply();
    }, { passive: false });
    apply();
  }

  // Highlight the visitor's platform and point the main button at it.
  const ua = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || navigator.userAgent || "";
  const os = /mac/i.test(ua) && !/iphone|ipad/i.test(navigator.userAgent) ? "macos"
    : /win/i.test(ua) ? "windows"
    : /linux|x11/i.test(ua) && !/android/i.test(navigator.userAgent) ? "linux"
    : null;
  if (os) {
    const card = document.querySelector('[data-os="' + os + '"]');
    if (card) card.classList.add("is-you");
    const label = document.querySelector("[data-download-label]");
    const name = card && card.dataset.name;
    if (label && name) label.textContent = label.dataset.template.replace("{os}", name);
  }

  // Gentle reveal on scroll.
  const items = document.querySelectorAll(".reveal");
  if ("IntersectionObserver" in window && !matchMedia("(prefers-reduced-motion: reduce)").matches) {
    const io = new IntersectionObserver((entries) => {
      for (const e of entries) if (e.isIntersecting) { e.target.classList.add("in"); io.unobserve(e.target); }
    }, { rootMargin: "0px 0px -8% 0px" });
    items.forEach((el) => io.observe(el));
  } else {
    items.forEach((el) => el.classList.add("in"));
  }
})();
