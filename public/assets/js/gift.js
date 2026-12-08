// Gift page: the link in the email is /gift/?t=<signed token>. The Worker
// checks the signature and returns the details, so a link cannot be edited
// to show someone else's gift.
async function loadGift() {
  const token = new URLSearchParams(location.search).get("t") || "";
  try {
    const res = await fetch(`../api/gift?t=${encodeURIComponent(token)}`);
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const gift = await res.json();
    for (const field of ["giver", "receiver", "category", "budget"]) {
      document.getElementById(field).textContent = gift[field];
    }
    if (!gift.budget) document.getElementById("budgetRow").remove();
    document.getElementById("gift").classList.remove("hidden");
  } catch (err) {
    console.error(err);
    document.getElementById("invalid").classList.remove("hidden");
  }
}

// Fade-in of the page and the side illustrations
function animate() {
  document.documentElement.classList.add("loadingIn");
  setTimeout(() => {
    document.body.classList.add("overflow-auto");
    document.body.classList.remove("overflow-hidden");
    const decorations = document.querySelectorAll("#decoration img");
    decorations.forEach((img) => img.classList.add("opacityIn"));
    setTimeout(() => decorations.forEach((img) => img.classList.add("animationBackground")), 500);
  }, 1000);
}

document.addEventListener("DOMContentLoaded", () => {
  animate();
  loadGift();
});
