"use strict";

const count = document.querySelector("#count");
function countWords() {
  // Count rendered words, including navigation and the ad, but not the total itself.
  const words = document.body.innerText.match(/[\p{L}\p{N}]+(?:[’'.,-][\p{L}\p{N}]+)*/gu);
  count.textContent = words.length - (count.textContent ? 1 : 0);
}

const login = document.querySelector("#login");
if (login) {
  const password = document.querySelector("#password");
  const reveal = document.querySelector("#reveal");
  const error = document.querySelector("#error");
  reveal.onclick = () => {
    const show = password.type === "password";
    password.type = show ? "text" : "password";
    reveal.setAttribute("aria-pressed", show);
  };
  login.onsubmit = event => {
    if (password.value !== "regift") {
      event.preventDefault();
      error.textContent = "Incorrect password. Try regift.";
      password.select();
      countWords();
      return;
    }
    sessionStorage.setItem("username", document.querySelector("#username").value.trim());
  };
}

const greeting = document.querySelector("#greeting");
const username = sessionStorage.getItem("username");
if (greeting && username) greeting.textContent = `, ${username}!`;

const shelf = document.querySelector(".shelf");
if (shelf) {
  const picks = [...shelf.querySelectorAll("figure")];
  const [previous, next] = shelf.querySelectorAll("button");
  let current = 0;
  function showGift(index) {
    picks[current].hidden = true;
    current = (index + picks.length) % picks.length;
    picks[current].hidden = false;
    countWords();
  }
  previous.onclick = () => showGift(current - 1);
  next.onclick = () => showGift(current + 1);

  const picker = document.querySelector("#picker");
  if (picker) {
    picker.onsubmit = event => {
      event.preventDefault();
      const budget = Number(document.querySelector("#budget").value);
      const matches = picks.filter((gift, i) => {
        const price = Number(gift.querySelector("strong").textContent.slice(1));
        return price <= budget && i !== current;
      });
      const gift = matches[Math.floor(Math.random() * matches.length)];
      showGift(picks.indexOf(gift));
      gift.querySelector("a").focus();
    };
  }
}

const prize = JSON.parse(sessionStorage.getItem("prize"));
const board = document.querySelector(".board");
if (board) {
  const tiles = board.querySelectorAll("button");
  function openGift({ index, percent }) {
    for (const tile of tiles) tile.disabled = true;
    const gift = tiles[index];
    gift.querySelector(".back").textContent = `${percent}%`;
    gift.classList.add("flipped");
    gift.setAttribute("aria-label", `${percent}% off`);
    document.querySelector("#prize").textContent = `You got ${percent}% off! Your gift list now shows the discounted total.`;
    countWords();
  }
  if (prize) {
    openGift(prize);
  } else {
    const discounts = [5, 10, 10, 15, 15, 20, 20, 25, 30];
    tiles.forEach((tile, index) => {
      const slot = Math.floor(Math.random() * discounts.length);
      const [percent] = discounts.splice(slot, 1);
      tile.onclick = () => {
        const result = { index, percent };
        sessionStorage.setItem("prize", JSON.stringify(result));
        openGift(result);
      };
    });
  }
}

const list = document.querySelector("#list");
if (list) {
  const search = document.querySelector("#search");
  const products = list.querySelectorAll("article");
  const boxes = list.querySelectorAll("input");
  const saved = JSON.parse(sessionStorage.getItem("list") || "[]");
  boxes.forEach(box => box.checked = saved.includes(box.closest("article").id));

  function updateTotal() {
    let subtotal = 0;
    const ids = [];
    for (const box of boxes) {
      if (box.checked) {
        ids.push(box.closest("article").id);
        subtotal += Number(box.value);
      }
    }
    sessionStorage.setItem("list", JSON.stringify(ids));
    const discount = prize ? prize.percent : 0;
    const price = (subtotal * (100 - discount) / 100).toFixed(2);
    const savings = discount ? ` (${discount}% off)` : "";
    document.querySelector("#total").value = `${ids.length} ${ids.length === 1 ? "gift" : "gifts"} · $${price}${savings}`;
    countWords();
  }
  list.onchange = updateTotal;
  list.onreset = () => setTimeout(updateTotal, 0);
  updateTotal();
  search.oninput = () => {
    const term = search.value.trim().toLowerCase();
    let matches = 0;
    for (const item of products) {
      const description = item.querySelector("h2").textContent + " " + item.querySelector("p").textContent;
      item.hidden = !description.toLowerCase().includes(term);
      if (!item.hidden) matches++;
    }
    document.querySelector("#no-results").hidden = matches > 0;
    countWords();
  };
}

const story = document.querySelector("#story");
if (story) {
  const control = document.querySelector("#scroll");
  let timer;
  function atEnd() {
    return story.scrollTop + story.clientHeight >= story.scrollHeight - 1;
  }
  function toggleScroll() {
    if (timer) {
      clearInterval(timer);
      timer = null;
    } else {
      if (atEnd()) story.scrollTop = 0;
      timer = setInterval(() => {
        story.scrollTop += 1;
        if (atEnd()) toggleScroll();
      }, 40);
    }
    control.textContent = timer ? "Pause scrolling" : "Start scrolling";
    control.setAttribute("aria-pressed", Boolean(timer));
  }
  story.onclick = control.onclick = toggleScroll;
}

// A page restored by the Back button may predate a discount or list change.
window.onpageshow = event => {
  if (event.persisted && (list || board)) {
    location.reload();
    return;
  }
  if (list) document.querySelector("#search").oninput();
  else countWords();
};
