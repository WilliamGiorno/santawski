// Tiny translation layer: English by default, Italian when the browser or the
// user asks for it. Elements opt in with data-i18n="key" (text) or
// data-i18n-placeholder="key" (input placeholder). The API answers error codes
// (`err_<code>` below), never text, so the page is always in its own language.
const STRINGS = {
  en: {
    tagline: "Want to play",
    taglineStrong: "Secret Santa?",
    easiest: "The easiest way to do it",
    createIt: "CREATE IT",
    steps: "5 simple steps",
    step1: "CREATE THE ROOM",
    step2: "SHARE THE LINK",
    step3: "EVERYONE JOINS",
    step4: "DRAW",
    step5: "OPEN YOUR GIFT",
    yourName: "Your name",
    budget: "Budget",
    budgetHint: "Optional, e.g. 20€",
    createTitle: "Start a room",
    createText: "You are the organizer. Write your name and the budget: you get a link to send to your friends.",
    createParty: "CREATE THE ROOM",
    creating: "Creating...",
    roomTitle: "Your room",
    inviteText: "Send this link to your friends. They open it and write their name.",
    copyLink: "COPY LINK",
    copied: "Copied!",
    shareLink: "SHARE",
    maxBudget: "MAX BUDGET:",
    participants: "PARTICIPANTS",
    organizer: "organizer",
    remove: "Remove",
    waiting: "Waiting for friends to join. The draw needs at least 3 people.",
    draw: "DRAW",
    drawing: "Drawing...",
    joinTitle: "Join the draw",
    joinText: "Write your name to enter the room.",
    join: "JOIN",
    joining: "Joining...",
    drawnTitle: "The draw is done!",
    drawnText: "Open your gift to see who you give to and your category.",
    openGift: "OPEN YOUR GIFT",
    keepLink: "Save this link. It keeps working even after the room is gone.",
    loading: "Loading...",
    hi: "HI",
    giveTo: "YOU WILL GIVE A GIFT TO",
    category: "YOUR CATEGORY IS",
    rules: "RULES",
    onThePackage: "ON THE OUTSIDE OF THE PACKAGE WRITE:",
    receiver: "THE RECEIVER",
    theCategory: "THE CATEGORY",
    riddle: "INSIDE, ADD A RIDDLE SO THEY CAN GUESS WHO YOU ARE WHEN ALL GIFTS ARE OPEN",
    invalidLink: "This link is not valid. Open the one you saved.",
    offline: "The server cannot be reached. Check your connection and try again.",
    errUnknown: "Something went wrong. Try again.",
    err_not_found: "This room does not exist or has expired.",
    err_not_member: "You are not in this room.",
    err_not_host: "Only the organizer can do that.",
    err_invalid: "Something in the request is wrong. Try again.",
    err_name_empty: "Write a name.",
    err_name_long: "Names can be up to 60 characters.",
    err_name_invalid: "The name contains characters that are not allowed.",
    err_name_taken: "Someone in the room already has this name.",
    err_budget_invalid: "The budget can be up to 20 characters.",
    err_room_started: "The draw is already done: nobody can enter or leave.",
    err_room_full: "The room is full (50 people).",
    err_too_few: "The draw needs at least 3 people.",
    err_rate_limited: "Too many tries from this network. Wait a minute.",
    err_too_large: "The request is too big.",
    err_unsupported_type: "The request has an unsupported format.",
    err_no_code: "Could not make a room code. Try again.",
  },
  it: {
    tagline: "Vuoi giocare a",
    taglineStrong: "Secret Santa?",
    easiest: "Il modo più semplice per farlo",
    createIt: "CREALO",
    steps: "5 semplici passi",
    step1: "CREA LA STANZA",
    step2: "MANDA IL LINK",
    step3: "ENTRANO TUTTI",
    step4: "SORTEGGIA",
    step5: "APRI IL REGALO",
    yourName: "Il tuo nome",
    budget: "Budget",
    budgetHint: "Facoltativo, es. 20€",
    createTitle: "Apri una stanza",
    createText: "Sei l'organizzatore. Scrivi il tuo nome e il budget: ricevi un link da mandare agli amici.",
    createParty: "CREA LA STANZA",
    creating: "Creo la stanza...",
    roomTitle: "La tua stanza",
    inviteText: "Manda questo link agli amici. Lo aprono e scrivono il loro nome.",
    copyLink: "COPIA LINK",
    copied: "Copiato!",
    shareLink: "CONDIVIDI",
    maxBudget: "BUDGET MASSIMO:",
    participants: "PARTECIPANTI",
    organizer: "organizzatore",
    remove: "Togli",
    waiting: "Aspettiamo gli amici. Per sorteggiare servono almeno 3 persone.",
    draw: "SORTEGGIA",
    drawing: "Sorteggio...",
    joinTitle: "Entra nel sorteggio",
    joinText: "Scrivi il tuo nome per entrare nella stanza.",
    join: "ENTRA",
    joining: "Entro...",
    drawnTitle: "Il sorteggio è fatto!",
    drawnText: "Apri il tuo regalo per vedere a chi lo fai e la tua categoria.",
    openGift: "APRI IL TUO REGALO",
    keepLink: "Salva questo link. Funziona anche quando la stanza non c'è più.",
    loading: "Caricamento...",
    hi: "CIAO",
    giveTo: "DOVRAI FARE IL REGALO A",
    category: "LA TUA CATEGORIA È",
    rules: "REGOLE",
    onThePackage: "FUORI DAL PACCHETTO SCRIVI:",
    receiver: "IL DESTINATARIO",
    theCategory: "LA CATEGORIA",
    riddle: "DENTRO METTI UN INDOVINELLO PER FAR CAPIRE CHI SEI QUANDO SI APRONO I REGALI",
    invalidLink: "Questo link non è valido. Apri quello che hai salvato.",
    offline: "Il server non risponde. Controlla la connessione e riprova.",
    errUnknown: "Qualcosa è andato storto. Riprova.",
    err_not_found: "Questa stanza non esiste o è scaduta.",
    err_not_member: "Non fai parte di questa stanza.",
    err_not_host: "Solo l'organizzatore può farlo.",
    err_invalid: "C'è qualcosa di sbagliato nella richiesta. Riprova.",
    err_name_empty: "Scrivi un nome.",
    err_name_long: "I nomi possono avere al massimo 60 caratteri.",
    err_name_invalid: "Il nome contiene caratteri non ammessi.",
    err_name_taken: "Nella stanza c'è già qualcuno con questo nome.",
    err_budget_invalid: "Il budget può avere al massimo 20 caratteri.",
    err_room_started: "Il sorteggio è già fatto: non si entra né si esce più.",
    err_room_full: "La stanza è piena (50 persone).",
    err_too_few: "Per sorteggiare servono almeno 3 persone.",
    err_rate_limited: "Troppi tentativi da questa rete. Aspetta un minuto.",
    err_too_large: "La richiesta è troppo grande.",
    err_unsupported_type: "La richiesta ha un formato non supportato.",
    err_no_code: "Non riesco a creare il codice della stanza. Riprova.",
  },
};

const LANG = (() => {
  const fromUrl = new URLSearchParams(location.search).get("lang");
  const saved = localStorage.getItem("lang");
  const lang = fromUrl || saved || (navigator.language || "en").slice(0, 2);
  return lang in STRINGS ? lang : "en";
})();

function t(key) {
  return STRINGS[LANG][key] ?? STRINGS.en[key] ?? key;
}

/** The text for an API error code; anything unknown is a generic error. */
function errorText(code) {
  const key = `err_${code}`;
  if (code === "network") return t("offline");
  return key in STRINGS[LANG] ? t(key) : t("errUnknown");
}

function applyTranslations(root = document) {
  root.querySelectorAll("[data-i18n]").forEach((el) => (el.textContent = t(el.dataset.i18n)));
  root.querySelectorAll("[data-i18n-placeholder]").forEach((el) => (el.placeholder = t(el.dataset.i18nPlaceholder)));
}

document.addEventListener("DOMContentLoaded", () => {
  document.documentElement.lang = LANG;
  applyTranslations();
  // EN / IT switch in the top corner
  const other = LANG === "it" ? "en" : "it";
  const link = document.createElement("a");
  link.href = "#";
  link.className = "lang-switch";
  link.textContent = other.toUpperCase();
  link.addEventListener("click", (e) => {
    e.preventDefault();
    localStorage.setItem("lang", other);
    // ?lang= wins over the saved choice, so drop it or the switch would do nothing
    const url = new URL(location.href);
    url.searchParams.delete("lang");
    location.replace(url);
  });
  document.body.appendChild(link);
});
