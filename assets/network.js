// Leptos owns the filters and detail panel. The worker owns the simulation.
const previewCache = new Map();

customElements.define("force-network", class extends HTMLElement {
  static observedAttributes = ["data-selected", "data-topology"];

  connectedCallback() {
    this.restart();
  }

  disconnectedCallback() {
    this.stop();
  }

  attributeChangedCallback(name, oldValue, newValue) {
    if (name === "data-topology") {
      if (this.isConnected && oldValue !== newValue && newValue !== this._topology) {
        this.restart();
      }
      return;
    }
    this.redraw?.();
  }

  stop() {
    cancelAnimationFrame(this.frame);
    clearTimeout(this.tipTimer);
    this.tipTimer = null;
    this.worker?.terminate();
    this.worker = null;
    this.resize?.disconnect();
    this.resize = null;
    this.redraw = null;
    this._topology = null;
    const tip = this.querySelector(".graph-tip");
    if (tip) tip.hidden = true;
  }

  restart() {
    this.stop();
    this.frame = requestAnimationFrame(() => this.start());
  }

  start() {
    const raw = this.dataset.topology;
    if (!raw || raw === this._topology) return;
    const canvas = this.querySelector("canvas");
    const ctx = canvas?.getContext("2d");
    const aside = this.querySelector("aside");
    if (!canvas || !ctx) return;
    let parsed;
    try {
      parsed = JSON.parse(raw);
    } catch {
      if (aside) aside.textContent = "Data graf tidak valid. Muat ulang halaman.";
      return;
    }
    const [flags, labels, refs, edgeFlat] = parsed;
    if (
      !Array.isArray(flags) ||
      !Array.isArray(labels) ||
      !Array.isArray(refs) ||
      !Array.isArray(edgeFlat) ||
      flags.length !== labels.length ||
      flags.length !== refs.length ||
      edgeFlat.length % 2 !== 0
    ) {
      if (aside) aside.textContent = "Data graf tidak lengkap. Muat ulang halaman.";
      return;
    }
    const nodeCount = flags.length;
    if (nodeCount === 0 || edgeFlat.length === 0) return;

    this._topology = raw;
    const tip = this.querySelector(".graph-tip");
    const tipTitle = document.createElement("strong");
    const tipText = document.createElement("p");
    if (tip) tip.replaceChildren(tipTitle, tipText);
    const edges = new Int32Array(edgeFlat);
    const edgeCount = edges.length >> 1;
    const worker = this.worker = new Worker("/network-worker.js?v=3");
    const neighbors = Array.from({ length: nodeCount }, () => []);
    for (let i = 0; i < edges.length; i += 2) {
      const a = edges[i], b = edges[i + 1];
      neighbors[a].push(b);
      neighbors[b].push(a);
    }
    const radii = neighbors.map(list => 3 + Math.min(5, Math.sqrt(list.length) * 0.45));
    const allowPulse = edgeCount <= 8000;
    let xy, width = 0, height = 0, scale = 1, tx = 0, ty = 0, autoFit = true;
    let drag, hover = -1, pulse = 0, lastPointer = { x: 0, y: 0 }, tipNode = -1;
    const motion = allowPulse && !matchMedia("(prefers-reduced-motion: reduce)").matches;
    const pins = new Map();
    const x = i => xy[2 * i] * scale + tx;
    const y = i => xy[2 * i + 1] * scale + ty;
    const radius = i => Math.max(1.4, Math.min(20, radii[i] * scale));

    function updateSize() {
      const w = canvas.clientWidth;
      const h = canvas.clientHeight;
      if (w <= 0 || h <= 0) return false;
      width = w;
      height = h;
      const ratio = Math.min(devicePixelRatio || 1, 2);
      canvas.width = Math.round(width * ratio);
      canvas.height = Math.round(height * ratio);
      ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
      return true;
    }

    function fit(selected) {
      if (!xy || xy.length === 0) return;
      if (selected >= 0 && selected < nodeCount) {
        const cx = xy[2 * selected], cy = xy[2 * selected + 1];
        let dx = 1, dy = 1;
        for (const i of neighbors[selected]) {
          dx = Math.max(dx, Math.abs(xy[2 * i] - cx));
          dy = Math.max(dy, Math.abs(xy[2 * i + 1] - cy));
        }
        scale = Math.min(4, Math.max(0.02, (width / 2 - 32) / dx), Math.max(0.02, (height / 2 - 32) / dy));
        tx = width / 2 - cx * scale;
        ty = height / 2 - cy * scale;
        return;
      }
      let left = Infinity, right = -Infinity, top = Infinity, bottom = -Infinity;
      for (let i = 0; i < xy.length; i += 2) {
        const px = xy[i], py = xy[i + 1];
        if (!Number.isFinite(px) || !Number.isFinite(py)) continue;
        if (px < left) left = px;
        if (px > right) right = px;
        if (py < top) top = py;
        if (py > bottom) bottom = py;
      }
      if (!Number.isFinite(left)) return;
      const spanX = Math.max(1, right - left);
      const spanY = Math.max(1, bottom - top);
      scale = Math.min(4, Math.max(0.02, Math.min((width - 48) / spanX, (height - 48) / spanY)));
      tx = (width - (left + right) * scale) / 2;
      ty = (height - (top + bottom) * scale) / 2;
    }

    function drawDot(i, highlight) {
      const cx = x(i), cy = y(i);
      ctx.beginPath();
      ctx.arc(cx, cy, radius(i) + (highlight ? 2 : 0), 0, 2 * Math.PI);
      ctx.fillStyle = flags[i] ? "#12665e" : "#ae482d";
      ctx.fill();
      if (highlight || pins.has(i)) {
        ctx.strokeStyle = "#152e32";
        ctx.lineWidth = 1.4;
        ctx.stroke();
      }
    }

    function drawDotsByType(isHadith, color) {
      ctx.fillStyle = color;
      ctx.beginPath();
      for (let i = 0; i < nodeCount; i++) {
        if ((flags[i] ? 1 : 0) !== isHadith) continue;
        const cx = x(i), cy = y(i), r = radius(i);
        if (cx + r < 0 || cx - r > width || cy + r < 0 || cy - r > height) continue;
        ctx.moveTo(cx + r, cy);
        ctx.arc(cx, cy, r, 0, 2 * Math.PI);
      }
      ctx.fill();
    }

    const draw = () => {
      if (!xy || width <= 0 || height <= 0) return;
      const rawSel = this.dataset.selected ? Number(this.dataset.selected) : -1;
      const selected = Number.isInteger(rawSel) && rawSel >= 0 && rawSel < nodeCount ? rawSel : -1;
      if (autoFit) fit(selected);
      const focus = drag?.id >= 0 ? drag.id : hover >= 0 ? hover : selected;
      ctx.clearRect(0, 0, width, height);
      ctx.lineWidth = 0.7;
      ctx.strokeStyle = "#345c68";
      ctx.globalAlpha = (focus >= 0 ? 0.09 : 0.48) * Math.min(1, 12 / Math.sqrt(Math.max(1, edgeCount)));
      ctx.beginPath();
      let seg = 0;
      for (let i = 0; i < edges.length; i += 2) {
        const a = edges[i], b = edges[i + 1];
        const ax = x(a), ay = y(a), bx = x(b), by = y(b);
        if ((ax < 0 && bx < 0) || (ax > width && bx > width) || (ay < 0 && by < 0) || (ay > height && by > height)) continue;
        ctx.moveTo(ax, ay);
        ctx.lineTo(bx, by);
        if (++seg % 2048 === 0) {
          ctx.stroke();
          ctx.beginPath();
        }
      }
      ctx.stroke();
      if (focus >= 0) {
        ctx.globalAlpha = 0.8;
        ctx.strokeStyle = "#284656";
        ctx.lineWidth = 1.2;
        ctx.beginPath();
        const fx = x(focus), fy = y(focus);
        for (const i of neighbors[focus]) {
          ctx.moveTo(fx, fy);
          ctx.lineTo(x(i), y(i));
        }
        ctx.stroke();
      }
      ctx.globalAlpha = focus >= 0 ? 0.16 : 0.9;
      drawDotsByType(1, "#12665e");
      drawDotsByType(0, "#ae482d");
      if (pins.size > 0) {
        ctx.strokeStyle = "#152e32";
        ctx.lineWidth = 1.4;
        ctx.beginPath();
        for (const i of pins.keys()) {
          const cx = x(i), cy = y(i), r = radius(i);
          ctx.moveTo(cx + r, cy);
          ctx.arc(cx, cy, r, 0, 2 * Math.PI);
        }
        ctx.stroke();
      }
      ctx.globalAlpha = 1;
      if (focus >= 0) {
        for (const i of neighbors[focus]) drawDot(i, true);
        drawDot(focus, true);
        const phase = (performance.now() - pulse) / 620;
        if (motion && pulse && phase < 1) {
          const fx = x(focus), fy = y(focus);
          if (hover === focus && !drag) {
            ctx.fillStyle = "#138779";
            for (const i of neighbors[focus]) {
              ctx.beginPath();
              ctx.arc(fx + (x(i) - fx) * phase,
                fy + (y(i) - fy) * phase, 2.5, 0, 2 * Math.PI);
              ctx.fill();
            }
          }
          ctx.beginPath();
          ctx.arc(fx, fy, radius(focus) + 5 + phase * 25, 0, 2 * Math.PI);
          ctx.strokeStyle = `rgba(18,102,94,${1 - phase})`;
          ctx.lineWidth = 3;
          ctx.stroke();
          redraw();
        }
        if (hover < 0) {
          const label = labels[focus];
          ctx.font = "bold 13px system-ui";
          const w = ctx.measureText(label).width + 20;
          const fx = x(focus), fy = y(focus);
          const left = Math.max(0, Math.min(width - w, fx - w / 2));
          const top = fy - radius(focus) - 38;
          if (fx >= 0 && fx <= width && fy >= 0 && fy <= height) {
            const pos = top < 0 ? fy + radius(focus) + 10 : top;
            ctx.fillStyle = "#152e32";
            ctx.fillRect(left, pos, w, 28);
            ctx.fillStyle = "white";
            ctx.fillText(label, left + 10, pos + 19);
          }
        }
      }
    };
    const redraw = this.redraw = () => {
      cancelAnimationFrame(this.frame);
      this.frame = requestAnimationFrame(draw);
    };
    updateSize();
    this.resize = new ResizeObserver(() => {
      if (updateSize()) redraw();
    });
    this.resize.observe(canvas);
    if (this.dataset.selected) this.scrollIntoView({ block: "nearest" });
    worker.onmessage = event => {
      xy = event.data;
      for (const [id, pos] of pins) xy.set(pos, 2 * id);
      redraw();
    };
    worker.onerror = () => {
      if (aside) aside.textContent = "Graf gagal dimuat. Muat ulang halaman.";
    };
    const edgeTransfer = edges.slice();
    worker.postMessage({ count: nodeCount, edges: edgeTransfer }, [edgeTransfer.buffer]);

    function hit(px, py) {
      if (!xy) return -1;
      let best = -1, distance = Infinity;
      for (let i = 0; i < nodeCount; i++) {
        const d = (x(i) - px) ** 2 + (y(i) - py) ** 2;
        if (d < distance && d <= (radius(i) + 4) ** 2) {
          best = i;
          distance = d;
        }
      }
      return best;
    }
    function zoom(factor, px, py) {
      autoFit = false;
      const next = Math.max(0.02, Math.min(20, scale * factor));
      tx = px - (px - tx) * next / scale;
      ty = py - (py - ty) * next / scale;
      scale = next;
      redraw();
    }
    canvas.onwheel = event => {
      event.preventDefault();
      zoom(Math.exp(-event.deltaY * 0.0015), event.offsetX, event.offsetY);
    };
    this.querySelectorAll("[data-zoom]").forEach(button => {
      button.onclick = () => zoom(Number(button.dataset.zoom), width / 2, height / 2);
    });
    const positionTip = (px, py) => {
      if (!tip || tip.hidden) return;
      const w = tip.offsetWidth || 280;
      const h = tip.offsetHeight || 64;
      const left = Math.max(8, Math.min(width - w - 8, px + 14));
      const top = py - h - 14 >= 8 ? py - h - 14 : Math.max(8, Math.min(height - h - 8, py + 16));
      tip.style.transform = `translate(${left}px, ${top}px)`;
    };
    const hideTip = () => {
      clearTimeout(this.tipTimer);
      this.tipTimer = null;
      tipNode = -1;
      if (tip) tip.hidden = true;
    };
    const showTip = (id, px, py) => {
      if (!tip || id < 0) return hideTip();
      lastPointer = { x: px, y: py };
      if (tipNode !== id) {
        tipNode = id;
        const kind = flags[id] ? "hadis" : "ayat";
        const ref = refs[id];
        const key = `${kind}:${ref}`;
        tipTitle.textContent = labels[id];
        const cached = previewCache.get(key);
        tipText.textContent = cached ?? "Memuat isi…";
        tip.hidden = false;
        clearTimeout(this.tipTimer);
        if (cached === undefined) {
          this.tipTimer = setTimeout(async () => {
            try {
              let data = null;
              if (typeof window.__haditsGraphPreview === "function") {
                data = window.__haditsGraphPreview(kind, ref);
              } else {
                const res = await fetch(`/api/graph-preview?kind=${kind}&ref=${encodeURIComponent(ref)}`);
                if (!res.ok) throw new Error(`HTTP ${res.status}`);
                data = await res.json();
              }
              if (!data) throw new Error("not found");
              previewCache.set(key, data.text);
              if (tipNode === id) {
                tipText.textContent = data.text;
                positionTip(lastPointer.x, lastPointer.y);
              }
            } catch {
              if (tipNode === id) tipText.textContent = "Isi tidak dapat dimuat.";
            }
          }, 60);
        }
      }
      positionTip(px, py);
    };
    function place(id, px, py) {
      if (!xy) return;
      autoFit = false;
      const pos = [(px - tx) / scale, (py - ty) / scale];
      pins.set(id, pos);
      xy.set(pos, 2 * id);
      worker.postMessage({ id, x: pos[0], y: pos[1] });
      redraw();
    }
    const resetButton = this.querySelector("[data-reset]");
    if (resetButton) {
      resetButton.onclick = () => {
        pins.clear();
        autoFit = true;
        hover = -1;
        hideTip();
        worker.postMessage({ reset: true });
        redraw();
      };
    }
    canvas.onpointerdown = event => {
      if (!xy || event.button !== 0 || drag) return;
      const { offsetX: px, offsetY: py, pointerId } = event;
      canvas.focus({ preventScroll: true });
      canvas.setPointerCapture?.(pointerId);
      const id = hit(px, py);
      drag = { pointerId, px, py, tx, ty, id, moved: false };
    };
    canvas.onpointermove = event => {
      const { offsetX: px, offsetY: py } = event;
      if (!drag) {
        const id = hit(px, py);
        if (id !== hover) {
          hover = id;
          pulse = id < 0 ? 0 : performance.now();
          canvas.style.cursor = id >= 0 ? "pointer" : "grab";
          redraw();
        }
        showTip(id, px, py);
        return;
      }
      if (drag.pointerId !== event.pointerId) return;
      const dx = px - drag.px, dy = py - drag.py;
      if (!drag.moved && dx * dx + dy * dy < 9) return;
      drag.moved = true;
      hideTip();
      autoFit = false;
      canvas.style.cursor = "grabbing";
      hover = drag.id;
      if (drag.id >= 0) {
        place(drag.id, px, py);
      } else {
        tx = drag.tx + dx;
        ty = drag.ty + dy;
      }
      redraw();
    };
    canvas.onpointerup = event => {
      if (drag?.pointerId !== event.pointerId) return;
      const { id, moved } = drag;
      drag = null;
      canvas.style.cursor = id >= 0 ? "pointer" : "grab";
      if (!moved) {
        canvas.value = id < 0 ? "" : String(id);
        canvas.dispatchEvent(new Event("input", { bubbles: true }));
        hover = id;
        showTip(id, event.offsetX, event.offsetY);
      } else {
        hover = hit(event.offsetX, event.offsetY);
      }
      redraw();
    };
    canvas.onlostpointercapture = () => { drag = null; };
    canvas.onpointercancel = canvas.onlostpointercapture;
    canvas.onpointerleave = () => { hover = -1; pulse = 0; hideTip(); redraw(); };
  }
});
