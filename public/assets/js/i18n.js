// Tiny translation layer: English by default, Italian when the browser or the
// user asks for it. Elements opt in with data-i18n="key" (text) or
// data-i18n-placeholder="key" (input placeholder).
const STRINGS = {
  en: {
    tagline: "Want to play",
    taglineStrong: "Secret Santa?",
    easiest: "The easiest way to do it",
    createIt: "CREATE IT",
    steps: "5 simple steps",
    step1: "CREATE THE GROUP",
    step2: "SET THE BUDGET",
    step3: "ADD YOUR FRIENDS",
    step4: "CONFIRM",
    step5: "WAIT FOR THE 25th",
    organizer: "Organizer",
    participants: "PARTICIPANTS",
    name: "Name",
    yourName: "Your name",
    email: "Email",
    budget: "Budget",
    nameError: "At least 3 characters",
    emailError: "Enter a valid email",
    createParty: "CREATE YOUR PARTY",
    needMore: "ADD AT LEAST TWO PARTICIPANTS",
    sent: "Done! Everyone will get an email (tell them to check spam too).",
    failed: "Something went wrong: ",
    offline: "The server cannot be reached, try again later.",
    fixFields: "Please fill in all the fields correctly.",
    hi: "HI",
    giveTo: "YOU WILL GIVE A GIFT TO",
    category: "YOUR CATEGORY IS",
    rules: "RULES",
    maxBudget: "MAX BUDGET:",
    onThePackage: "ON THE OUTSIDE OF THE PACKAGE WRITE:",
    receiver: "THE RECEIVER",
    theCategory: "THE CATEGORY",
    riddle: "INSIDE, ADD A RIDDLE SO THEY CAN GUESS WHO YOU ARE WHEN ALL GIFTS ARE OPEN",
    invalidLink: "This link is not valid. Open the one in your email.",
  },
  it: {
    tagline: "Vuoi giocare a",
    taglineStrong: "Secret Santa?",
    easiest: "Il modo più semplice per farlo",
    createIt: "CREALO",
    steps: "5 semplici passi",
    step1: "CREA IL GRUPPO",
    step2: "SCEGLI IL BUDGET",
    step3: "AGGIUNGI GLI AMICI",
    step4: "CONFERMA",
    step5: "ASPETTA IL 25",
    organizer: "Organizzatore",
    participants: "PARTECIPANTI",
    name: "Nome",
    yourName: "Il tuo nome",
    email: "Email",
    budget: "Budget",
    nameError: "Almeno 3 caratteri",
    emailError: "Inserisci una mail valida",
    createParty: "CREA IL GRUPPO",
    needMore: "AGGIUNGI ALMENO DUE PARTECIPANTI",
    sent: "Fatto! Arriverà una mail a tutti (dite di controllare anche lo spam).",
    failed: "Qualcosa è andato storto: ",
    offline: "Il server non risponde, riprova più tardi.",
    fixFields: "Compila correttamente tutti i campi.",
    hi: "CIAO",
    giveTo: "DOVRAI FARE IL REGALO A",
    category: "LA TUA CATEGORIA È",
    rules: "REGOLE",
    maxBudget: "BUDGET MASSIMO:",
    onThePackage: "FUORI DAL PACCHETTO SCRIVI:",
    receiver: "IL DESTINATARIO",
    theCategory: "LA CATEGORIA",
    riddle: "DENTRO METTI UN INDOVINELLO PER FAR CAPIRE CHI SEI QUANDO SI APRONO I REGALI",
    invalidLink: "Questo link non è valido. Apri quello della tua mail.",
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
