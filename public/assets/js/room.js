// Room page: /santawski/room/#CODE. Who you are in the room is a token the server
// gave you, kept in this browser under this room's code. Every request carries it.
const API_ROOMS = "../api/rooms"; // same Worker that serves the site, under /santawski
const CODE = location.hash.slice(1).toUpperCase();
const TOKEN_KEY = `santawski.token.${CODE}`;
const POLL_MS = 3000;

let view = null; // the last state the server sent for this browser
let busy = false;

const el = (id) => document.getElementById(id);

/** One request to this room. Throws the error code (a string) when it fails. */
async function api(path, { method = "GET", body } = {}) {
  const headers = {};
  const token = localStorage.getItem(TOKEN_KEY);
  if (token) headers.Authorization = `Bearer ${token}`;
  if (body !== undefined) headers["Content-Type"] = "application/json";
  let res;
  try {
    res = await fetch(`${API_ROOMS}/${CODE}${path}`, {
      method,
      headers,
      body: body === undefined ? undefined : JSON.stringify(body),
    });
  } catch {
    throw "network";
  }
  const data = await res.json().catch(() => ({}));
  if (!res.ok) throw data.error || "unknown";
  return data;
}

/** The state from the server; a removed or unknown person goes back to the join form. */
async function refresh() {
  try {
    view = await api("");
    el("roomError").hidden = true;
    showRoom();
  } catch (code) {
    if (code === "not_member") {
      localStorage.removeItem(TOKEN_KEY);
      view = null;
      showJoin();
    } else if (view) {
      showRoomError(code);
    } else {
      showProblem(code);
    }
  }
}

async function join(e) {
  e.preventDefault();
  const button = el("joinButton");
  el("joinError").hidden = true;
  button.disabled = true;
  button.querySelector("span").textContent = t("joining");
  try {
    const { token } = await api("/join", { method: "POST", body: { name: el("joinName").value } });
    localStorage.setItem(TOKEN_KEY, token);
    await refresh();
  } catch (code) {
    el("joinError").textContent = errorText(code);
    el("joinError").hidden = false;
  } finally {
    // also after a success: whoever gets removed comes back to this form
    button.disabled = false;
    button.querySelector("span").textContent = t("join");
  }
}

/** Organizer's actions: remove someone, draw. One at a time, and a failure keeps the page. */
async function act(path, body, button) {
  if (busy) return;
  busy = true;
  if (button) button.disabled = true;
  try {
    view = await api(path, { method: "POST", body });
    el("roomError").hidden = true;
    showRoom();
  } catch (code) {
    showRoomError(code);
    if (button) button.disabled = false;
  } finally {
    busy = false;
  }
}

function showRoom() {
  el("join").hidden = true;
  el("problem").hidden = true;
  el("room").hidden = false;
  el("inviteLink").value = `${location.origin}${location.pathname}#${CODE}`;
  el("shareLink").hidden = !navigator.share;
  el("budgetLine").hidden = !view.budget;
  el("budget").textContent = view.budget;
  renderPlayers();
  el("waiting").hidden = view.drawn;
  el("drawButton").hidden = !view.amHost || view.drawn;
  el("drawButton").disabled = view.players.length < 3;
  el("gift").hidden = !view.gift;
  if (view.gift) el("giftLink").href = `../gift/?t=${encodeURIComponent(view.gift)}`;
}

function renderPlayers() {
  el("players").replaceChildren(
    ...view.players.map((p) => {
      const li = document.createElement("li");
      const name = document.createElement("span");
      name.textContent = p.name;
      li.append(name);
      if (p.host) {
        const tag = document.createElement("span");
        tag.className = "roomTag";
        tag.textContent = `(${t("organizer")})`;
        li.append(tag);
      }
      if (view.amHost && !p.host && !view.drawn) {
        const remove = document.createElement("button");
        remove.type = "button";
        remove.className = "roomRemove";
        remove.dataset.uid = p.uid;
        remove.textContent = t("remove");
        li.append(remove);
      }
      return li;
    }),
  );
}

function showJoin() {
  el("room").hidden = true;
  el("problem").hidden = true;
  el("join").hidden = false;
}

function showProblem(code) {
  el("room").hidden = true;
  el("join").hidden = true;
  const problem = el("problem");
  problem.textContent = errorText(code);
  problem.dataset.code = code;
  problem.hidden = false;
}

function showRoomError(code) {
  el("roomError").textContent = errorText(code);
  el("roomError").hidden = false;
}

/** Only while nobody has drawn and the page is visible: a request every few seconds. */
function shouldPoll() {
  if (document.hidden || busy) return false;
  return view ? !view.drawn : el("problem").dataset.code === "network";
}

// another invite opened in the same tab changes only the hash
window.addEventListener("hashchange", () => location.reload());

document.addEventListener("DOMContentLoaded", () => {
  // the same entrance as the other pages
  setTimeout(() => {
    document.documentElement.classList.add("loadingIn");
    setTimeout(() => {
      document.body.classList.add("overflow-auto");
      document.body.classList.remove("overflow-hidden");
      document.querySelectorAll("#decoration img").forEach((img) => img.classList.add("opacityIn"));
    }, 1000);
  }, 1);

  if (!/^[ABCDEFGHJKLMNPQRSTUVWXYZ23456789]{8}$/.test(CODE)) {
    showProblem("not_found");
    return;
  }

  el("joinForm").addEventListener("submit", join);
  el("drawButton").addEventListener("click", (e) => act("/draw", {}, e.currentTarget));
  el("players").addEventListener("click", (e) => {
    const uid = e.target.closest("button[data-uid]")?.dataset.uid;
    if (uid) act("/remove", { uid }, null);
  });
  el("copyLink").addEventListener("click", async (e) => {
    const button = e.currentTarget; // null after an await
    try {
      await navigator.clipboard.writeText(el("inviteLink").value);
      button.textContent = t("copied");
      setTimeout(() => (button.textContent = t("copyLink")), 2000);
    } catch {
      el("inviteLink").select();
    }
  });
  el("shareLink").addEventListener("click", () => {
    navigator.share({ url: el("inviteLink").value, title: "Secret Santa" }).catch(() => {});
  });

  if (localStorage.getItem(TOKEN_KEY)) refresh();
  else showJoin();

  // shortcut: polls the state every 3 s instead of a WebSocket. A few requests per open page is fine for small groups; move to a WebSocket on a hibernating Durable Object if rooms get busy.
  setInterval(() => shouldPoll() && refresh(), POLL_MS);
  document.addEventListener("visibilitychange", () => shouldPoll() && refresh());
});
