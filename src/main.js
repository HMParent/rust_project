const { invoke } = window.__TAURI__.core;

let greetInputEl;
let greetMsgEl;

async function greet() {
  // 1. Get the greeting message from Rust
  const name = greetInputEl.value;
  greetMsgEl.textContent = await invoke("greet", { name });

  // 2. Automatically try to save this name to a file (only once)
  try {
    const saveResponse = await invoke("save_text_once", { content: name });
    console.log(saveResponse); 
  } catch (err) {
    console.error("Save failed:", err);
  }
}

async function autoFillFromSave() {
  try {
    const savedName = await invoke("load_saved_text");
    if (savedName) {
      greetInputEl.value = savedName;
      // Optional: Automatically trigger the greet if you want
      // greet(); 
    }
  } catch (err) {
    console.error("Failed to load save:", err);
  }
}

window.addEventListener("DOMContentLoaded", () => {
  greetInputEl = document.querySelector("#greet-input");
  greetMsgEl = document.querySelector("#greet-msg");

  autoFillFromSave();

  document.querySelector("#greet-form").addEventListener("submit", (e) => {
    e.preventDefault();
    greet();
  });
});