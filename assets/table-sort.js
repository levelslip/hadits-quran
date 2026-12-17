(() => {
  document.addEventListener("click", (event) => {
    const target = event.target instanceof Element ? event.target : event.target?.parentElement;
    const pair = target?.closest("tr.pair");
    if (!pair || target.closest("a")) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    const detail = pair.nextElementSibling;
    const toggle = pair.querySelector(".row-toggle");
    if (detail?.classList.contains("detail-row") && toggle) {
      const expanded = toggle.getAttribute("aria-expanded") === "true";
      toggle.setAttribute("aria-expanded", String(!expanded));
      toggle.querySelector("span").textContent = expanded ? "›" : "⌄";
      detail.hidden = expanded;
    }
  }, true);

  let tip = null;
  const hideTip = () => {
    if (tip) tip.hidden = true;
  };
  const showTip = (text, x, y) => {
    if (!text) {
      hideTip();
      return;
    }
    if (!tip) {
      tip = document.createElement("div");
      tip.className = "hover-tip";
      tip.setAttribute("role", "tooltip");
      tip.hidden = true;
      document.body.appendChild(tip);
    }
    if (tip.textContent !== text) tip.textContent = text;
    tip.hidden = false;
    const width = tip.offsetWidth;
    const height = tip.offsetHeight;
    const left = Math.min(Math.max(8, x + 12), Math.max(8, window.innerWidth - width - 8));
    const top = y + 14 + height > window.innerHeight ? Math.max(8, y - height - 10) : y + 14;
    tip.style.transform = `translate3d(${left}px, ${top}px, 0)`;
  };
  document.addEventListener("pointermove", (event) => {
    const target = event.target instanceof Element ? event.target.closest("[data-tip]") : null;
    if (!target) {
      hideTip();
      return;
    }
    showTip(target.getAttribute("data-tip"), event.clientX, event.clientY);
  }, { passive: true });
  document.addEventListener("pointerleave", hideTip, true);
  document.addEventListener("scroll", hideTip, { capture: true, passive: true });
  document.addEventListener("focusin", (event) => {
    const target = event.target instanceof Element ? event.target.closest("[data-tip]") : null;
    if (!target) return;
    const rect = target.getBoundingClientRect();
    showTip(target.getAttribute("data-tip"), rect.left + rect.width / 2, rect.bottom);
  });
  document.addEventListener("focusout", hideTip);
})();
