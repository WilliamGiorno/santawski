// Gift page: the link in the room (and in the emails sent before) is /gift/?t=<signed token>.
// The Worker checks the signature and returns the details, so a link cannot be edited
// to show someone else's gift. A bad link is a 400; any other failure is the server or the network.
async function loadGift() {
  const token = new URLSearchParams(location.search).get("t") || "";
  let res;
  try {
    res = await fetch(`../api/gift?t=${encodeURIComponent(token)}`);
  } catch {
    document.getElementById("offline").classList.remove("hidden");
    return;
  }
  if (res.status === 400) {
    document.getElementById("invalid").classList.remove("hidden");
    return;
  }
  if (!res.ok) {
    document.getElementById("offline").classList.remove("hidden");
    return;
  }
  const gift = await res.json();
  for (const field of ["giver", "receiver", "category", "budget"]) {
    document.getElementById(field).textContent = gift[field];
  }
  if (!gift.budget) document.getElementById("budgetRow").remove();
  document.getElementById("gift").classList.remove("hidden");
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
