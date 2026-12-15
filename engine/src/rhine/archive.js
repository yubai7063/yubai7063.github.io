(() => {
  const reduced = matchMedia("(prefers-reduced-motion: reduce)");
  document.querySelectorAll(".shelf").forEach((shelf) => {
    const rail = shelf.querySelector(".rail");
    const controls = shelf.querySelector(".controls");
    const position = shelf.querySelector(".position");
    const items = Array.from(rail.children);
    const max = () => Math.max(0, rail.scrollWidth - rail.clientWidth);
    const step = () => items.length > 1 ? items[1].offsetLeft - items[0].offsetLeft : 0;
    const sync = () => {
      controls.hidden = max() <= 2;
      const current = step() > 0 ? Math.round(rail.scrollLeft / step()) + 1 : 1;
      position.textContent = `${current} / ${items.length}`;
    };
    const move = (direction) => {
      if (max() <= 2) return;
      const x = rail.scrollLeft;
      const end = max();
      const target = direction > 0 && x >= end - 2 ? 0
        : direction < 0 && x < 2 ? end
        : direction > 0 ? Math.min(end, x + step()) : Math.max(0, x - step());
      rail.scrollTo({ left: target, behavior: reduced.matches ? "auto" : "smooth" });
    };
    controls.querySelectorAll("button").forEach((button) => {
      button.addEventListener("click", () => move(Number(button.dataset.shift)));
    });
    rail.addEventListener("scroll", sync, { passive: true });
    new ResizeObserver(sync).observe(rail);
    sync();
  });
})();
