// Called from Rust if the Phoenix server fails to start.
window.showError = (message) => {
  document.querySelector("#status").textContent = `Could not start: ${message}`;
};
