// The repository's star count beside the GitHub link. The link works without it, so failures stay silent.
fetch("https://api.github.com/repos/zoltrons/lbbot")
  .then(r => (r.ok ? r.json() : null))
  .then(d => {
    const n = d && d.stargazers_count;
    if (typeof n !== "number") return;
    for (const s of document.querySelectorAll(".gh .stars")) { s.lastChild.textContent = n.toLocaleString("en-US"); s.hidden = false; }
    for (const a of document.querySelectorAll("a.gh")) a.setAttribute("aria-label", `lbbot on GitHub, ${n} ${n === 1 ? "star" : "stars"}`);
  })
  .catch(() => {});

// The bar's invite shows once the hero's button is out of view.
const cta = document.querySelector(".nav-cta[data-scroll]"), heroCta = document.getElementById("hero-cta");
// The top margin is the sticky bar's height, so it counts as hidden once it slides under the bar.
if (cta && heroCta) new IntersectionObserver(([e]) => cta.classList.toggle("on", !e.isIntersecting && e.boundingClientRect.top < 73),
  { rootMargin: "-73px 0px 0px 0px" }).observe(heroCta);
