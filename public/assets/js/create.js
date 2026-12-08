// Group form: the organizer first, then the participants. A new empty row is
// added as soon as the last one is valid; the draw needs at least 3 people.
const API_URL = "../api/draw"; // same Worker that serves the site, under /santawski

document.addEventListener("DOMContentLoaded", function () {
  const NAME_CREATOR = document.getElementById("nameCreator"),
    MAIL_CREATOR = document.getElementById("mailCreator"),
    CONTAINER_PARTICIPANTS = document.getElementById("containerPartecipanti"),
    EVENT_FOR_INPUT = ["keyup", "change"];
  window.scroll(0, 0);

  function bindEvent(
    inputName,
    inputMail,
    deleteElement = null,
    checkOrganizer = false
  ) {
    EVENT_FOR_INPUT.forEach((ev) => {
      inputName.addEventListener(ev, function () {
        checkName(this, checkOrganizer);
      });
      inputMail.addEventListener(ev, function () {
        checkMail(this, checkOrganizer);
      });
    });
    if (deleteElement) {
      deleteElement.addEventListener("click", () =>
        deleteElement.parentNode.parentNode.removeChild(
          deleteElement.parentNode
        )
      );
    }
  }

  function checkName(el, checkOrganizer) {
    el.value.length >= 3
      ? correctField(el.closest(".checkName"))
      : notCorrectField(el.closest(".checkName"));
    checkOrganizer && enableParticipants();
  }
  function checkMail(el, checkOrganizer) {
    validateEmail(el.value)
      ? correctField(el.closest(".checkMail"))
      : notCorrectField(el.closest(".checkMail"));
    checkOrganizer && enableParticipants();
  }

  function validateEmail(mail) {
    // same loose rule as the server: something@domain.tld, no spaces
    return /^[^\s@]+@[^\s@]+\.[^\s@.]+$/.test(mail.trim());
  }

  function enableParticipants() {
    if (
      NAME_CREATOR.classList.contains("correct") &&
      MAIL_CREATOR.classList.contains("correct")
    ) {
      CONTAINER_PARTICIPANTS.style.display = "flex";
    } else {
      CONTAINER_PARTICIPANTS.style.display = "none";
    }
  }

  function correctField(el) {
    el.querySelector("input").classList.remove("border-red-500");
    el.querySelector("p").classList.add("hidden");
    el.querySelector("input").classList.add("correct");
    let inputContainer = el.closest(".userContainer"),
      twoInput = inputContainer.querySelectorAll("input");
    if (
      twoInput[0].classList.contains("correct") &&
      twoInput[1].classList.contains("correct")
    ) {
      inputContainer.classList.add("correctUser");
      if (
        !inputContainer.classList.contains("triggerAddParticipant") &&
        inputContainer.getAttribute("id") !== "contOrganizer"
      ) {
        inputContainer.classList.add("triggerAddParticipant");
        document.querySelector("#buttonAddContainer button").click();
      }
    } else {
      inputContainer.classList.remove("correctUser");
    }
    checkConfirmForm();
  }
  function notCorrectField(el) {
    el.querySelector("input").classList.add("border-red-500");
    el.querySelector("p").classList.remove("hidden");
    el.querySelector("input").classList.remove("correct");
    let inputContainer = el.closest(".userContainer"),
      twoInput = inputContainer.querySelectorAll("input");
    if (
      twoInput[0].classList.contains("correct") &&
      twoInput[1].classList.contains("correct")
    ) {
      inputContainer.classList.add("correctUser");
      document.querySelector("#buttonAddContainer button").click();
    } else {
      inputContainer.classList.remove("correctUser");
    }
    checkConfirmForm();
  }
  function checkConfirmForm() {
    if (
      document.querySelectorAll(".userContainer.correctUser").length &&
      document.querySelector("#contOrganizer.correctUser")
    ) {
      if (document.querySelectorAll(".correctUser").length >= 3) {
        document
          .getElementById("buttonConfirmContainer")
          .classList.add("formReady");
        document.querySelector(
          "#buttonConfirmContainer button span"
        ).textContent = t("createParty");
      } else {
        document
          .getElementById("buttonConfirmContainer")
          .classList.remove("formReady");
        document
          .getElementById("buttonConfirmContainer")
          .classList.add("fadeIn");
        document.querySelector(
          "#buttonConfirmContainer button span"
        ).textContent = t("needMore");
      }
    } else {
      document
        .getElementById("buttonConfirmContainer")
        .classList.remove("fadeIn", "formReady");
    }
  }
  document
    .querySelector("#buttonConfirmContainer button")
    .addEventListener("click", (e) => {
      e.preventDefault();
      let participants = document.querySelectorAll(".correctUser");
      if (document.querySelectorAll(".correctUser").length >= 3) {
                let players = [];
        participants.forEach((pp) => {
          players.push({
            name: pp.querySelector("[name='name']").value,
            email: pp.querySelector("[name='email']").value,
          });
        });
        fetch(API_URL, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            players: players,
            budget: document.getElementById("budget").value.trim(),
            lang: LANG,
          }),
        })
          .then((res) => res.json().then((data) => ({ ok: res.ok, data })))
          .then(({ ok, data }) => {
            if (ok) {
              alert(t("sent"));
              window.location.href = "../";
            } else {
              alert(t("failed") + (data.error || "unknown error"));
            }
          })
          .catch(() => {
            alert(t("offline"));
          });
      } else {
        alert(t("fixFields"));
      }
    });
  document
    .querySelector("#buttonAddContainer button")
    .addEventListener("click", (e) => {
      e.preventDefault();
      let referenceNode =
          document.querySelectorAll(".userContainer")[
            document.querySelectorAll(".userContainer").length - 1
          ],
        newEl = document.createElement("div");
      newEl.classList = "flex flex-wrap mb-6 userContainer";
      newEl.innerHTML = `
            <div class="w-full md:w-1/2 px-3 mb-6 md:mb-0 checkName">
                <label
                    class="block uppercase tracking-wide text-gray-300 text-xs font-bold mb-2"
                    for="grid-first-name"
                    data-i18n="name"
                >
                    Name
                </label>
                <input
                    class="appearance-none block w-full bg-gray-200 text-gray-700 border rounded border-red-500 py-3 px-4 mb-1 leading-tight focus:outline-none focus:bg-white"
                    type="text"
                    placeholder="Your name"
                    data-i18n-placeholder="yourName"
                    name="name"
                />
                <p class="text-red-500 text-sm italic" data-i18n="nameError">At least 3 characters</p>
                </div>
                <div class="w-full md:w-1/2 px-3 checkMail">
                <label
                    class="block uppercase tracking-wide text-gray-300 text-xs font-bold mb-2"
                    for="grid-last-name"
                    data-i18n="email"
                >
                    Email
                </label>
                <input
                    class="appearance-none block w-full bg-gray-200 text-gray-700 border mb-1 border-red-500 rounded py-3 px-4 leading-tight focus:outline-none focus:bg-white focus:border-gray-500"
                    type="email"
                    placeholder="sample@gmail.com"
                    name="email"
                />
                <p class="text-red-500 text-sm italic" data-i18n="emailError">Enter a valid email</p>
              </div>
              <a href="#!" class="bg-white-100 rounded-l deleteElement">
                <img src="../assets/img/delete-img.png" alt="Remove">
              </a>
       `;
      applyTranslations(newEl);
      bindEvent(
        newEl.querySelector(".checkName input"),
        newEl.querySelector(".checkMail input"),
        newEl.querySelector(".deleteElement")
      );
      referenceNode.parentNode.insertBefore(newEl, referenceNode.nextSibling);
    });
  bindEvent(NAME_CREATOR, MAIL_CREATOR, null, true);
  bindEvent(
    document.getElementById("nameFirstPartecipant"),
    document.getElementById("mailFirstPartecipant")
  );
  setTimeout(() => {
    document.querySelector("html").classList.add("loadingIn");
    setTimeout(() => {
      document.querySelector("body").classList.add("overflow-auto");
      document.querySelector("body").classList.remove("overflow-hidden");
      document
        .querySelectorAll("#decoration img")[0]
        .classList.add("opacityIn");
      document
        .querySelectorAll("#decoration img")[1]
        .classList.add("opacityIn");
      setTimeout(() => {
        // start the side illustrations animation
        document
          .querySelectorAll("#decoration img")[0]
          .classList.add("animationBackground");
        document
          .querySelectorAll("#decoration img")[1]
          .classList.add("animationBackground");
      }, 500);
    }, 1000);
  }, 1);
});
