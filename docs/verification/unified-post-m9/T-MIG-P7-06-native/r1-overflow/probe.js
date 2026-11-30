;(() => {
  // Diagnostic only (review R1), never committed: lists what widens the page.
  const name = el => el.tagName.toLowerCase() + (el.id ? "#" + el.id : "") + (typeof el.className === "string" && el.className ? "." + el.className.trim().split(/\s+/).join(".") : "");
  const clipped = el => { for (let a = el.parentElement; a && a !== document.body && a !== document.documentElement; a = a.parentElement) { if (getComputedStyle(a).overflowX !== "visible") return true; } return false; };
  const render = () => {
    let box = document.getElementById("lintra-probe");
    if (!box) { box = document.createElement("pre"); box.id = "lintra-probe"; document.documentElement.appendChild(box);
      Object.assign(box.style, { position: "fixed", left: "0", top: "0", width: "100vw", boxSizing: "border-box", margin: "0", padding: "4px", font: "11px/1.3 monospace", whiteSpace: "pre-wrap", wordBreak: "break-all", background: "#000", color: "#ff0", zIndex: "99999", pointerEvents: "none" }); }
    const lines = [`vw=${innerWidth} html.sw=${document.documentElement.scrollWidth} body.sw=${document.body.scrollWidth} sx=${scrollX} sy=${scrollY}`];
    for (const el of document.querySelectorAll("body *")) {
      const ox = getComputedStyle(el).overflowX;
      if ((ox === "auto" || ox === "scroll") && el.scrollWidth > el.clientWidth) lines.push(`SCROLLER ${name(el)} sw=${el.scrollWidth} cw=${el.clientWidth}`);
    }
    const wide = [...document.querySelectorAll("body *")].filter(el => !clipped(el) || getComputedStyle(el).position !== "static").map(el => [el, el.getBoundingClientRect()])
      .filter(([, r]) => r.right + scrollX > innerWidth + 0.5 || r.left + scrollX < -0.5).sort((a, b) => b[1].right - a[1].right).slice(0, 10);
    for (const [el, r] of wide) lines.push(`WIDE ${name(el)} left=${Math.round(r.left + scrollX)} right=${Math.round(r.right + scrollX)} w=${Math.round(r.width)} pos=${getComputedStyle(el).position}`);
    box.textContent = lines.join("\n");
  };
  setInterval(render, 400);
})();
