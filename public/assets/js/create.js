// Organizer's first step: a name and a budget make a room. The organizer is its
// first player; the token that proves it is kept in this browser, per room.
const API_ROOMS = "../api/rooms"; // same Worker that serves the site, under /santawski

document.addEventListener("DOMContentLoaded", () => {
  const form = document.getElementById("createForm");
  const button = document.getElementById("createButton");
  const nameInput = document.getElementById("name");
  const budgetInput = document.getElementById("budget");
  const error = document.getElementById("error");

  // shows the error next to the field it belongs to, or at the bottom for the rest
  function fail(code) {
    const text = errorText(code);
    const field = { name_empty: "nameError", name_long: "nameError", name_invalid: "nameError", budget_invalid: "budgetError" }[code];
    const box = document.getElementById(field) ?? error;
    box.textContent = text;
    box.hidden = false;
  }

  form.addEventListener("submit", async (e) => {
    e.preventDefault();
    for (const box of [error, document.getElementById("nameError"), document.getElementById("budgetError")]) box.hidden = true;
    button.disabled = true;
    button.querySelector("span").textContent = t("creating");
    try {
      let res;
      try {
        res = await fetch(API_ROOMS, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ name: nameInput.value, budget: budgetInput.value, lang: LANG }),
        });
      } catch {
        throw "network";
      }
      const data = await res.json().catch(() => ({}));
      if (!res.ok) throw data.error || "unknown";
      localStorage.setItem(`santawski.token.${data.code}`, data.token);
      location.href = `../room/#${data.code}`;
    } catch (code) {
      fail(typeof code === "string" ? code : "unknown");
      button.disabled = false;
      button.querySelector("span").textContent = t("createParty");
    }
  });

  // the same entrance as the other pages
  setTimeout(() => {
    document.documentElement.classList.add("loadingIn");
    setTimeout(() => {
      document.body.classList.add("overflow-auto");
      document.body.classList.remove("overflow-hidden");
      document.querySelectorAll("#decoration img").forEach((img) => img.classList.add("opacityIn"));
    }, 1000);
  }, 1);
});
