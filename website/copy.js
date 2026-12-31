async function loadPrompt() {
  const button = document.querySelector('[data-copy="agent-prompt"]');
  try {
    const response = await fetch("./PROMPT.md");
    if (!response.ok) throw new Error(response.statusText);
    const prompt = await response.text();
    if (!prompt.trim()) throw new Error("Empty prompt");
    document.getElementById("agent-prompt").textContent = prompt;
    button.disabled = false;
  } catch {
    button.textContent = "Prompt unavailable";
  }
}

loadPrompt();

document.querySelectorAll("[data-copy]").forEach((button) => {
  const source = document.getElementById(button.dataset.copy);
  const label = button.textContent;
  let reset;
  button.addEventListener("click", async () => {
    clearTimeout(reset);
    try {
      await navigator.clipboard.writeText(source.textContent);
      button.textContent = "Copied!";
    } catch {
      source.hidden = false;
      window.getSelection().selectAllChildren(source);
      button.textContent = "Selected";
    }
    reset = setTimeout(() => {
      button.textContent = label;
    }, 2000);
  });
});
