const modes = [...document.querySelectorAll(".mode")];
const shots = modes.map((mode) => document.getElementById(mode.getAttribute("aria-controls")));
const dialog = document.querySelector("dialog");
const detail = dialog.querySelector(".detail");

function selectMode(index) {
  modes.forEach((mode, i) => {
    mode.setAttribute("aria-pressed", i === index);
    shots[i].hidden = i !== index;
  });
}

modes.forEach((mode, index) => {
  mode.addEventListener("click", () => selectMode(index));
  mode.addEventListener("keydown", (event) => {
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;

    event.preventDefault();
    const step = event.key === "ArrowRight" ? 1 : -1;
    const next = (index + step + modes.length) % modes.length;
    selectMode(next);
    modes[next].focus();
  });
});

function enlargeScreenshot() {
  const image = document.querySelector(".shot:not([hidden]) img");
  detail.replaceChildren(image.cloneNode(true));
  dialog.showModal();
  detail.scrollTo(0, 0);
}

document.querySelector(".zoom").addEventListener("click", enlargeScreenshot);
shots.forEach((shot) => shot.addEventListener("click", enlargeScreenshot));

dialog.addEventListener("click", (event) => {
  if (event.target === dialog || event.target.closest("button, img")) {
    dialog.close();
  }
});
