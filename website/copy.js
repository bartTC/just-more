const agentPrompt = document.getElementById("agent-prompt");
if (agentPrompt.textContent.trim()) {
  document.querySelector('[data-copy="agent-prompt"]').disabled = false;
  document.getElementById("coming-soon").hidden = true;
}

document.querySelectorAll("[data-copy]").forEach((button) => {
  const source = document.getElementById(button.dataset.copy);
  const label = button.textContent;
  let reset;
  button.addEventListener("click", async () => {
    clearTimeout(reset);
    try {
      await navigator.clipboard.writeText(source.textContent.trim());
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
