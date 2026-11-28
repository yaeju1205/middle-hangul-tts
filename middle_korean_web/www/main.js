const { parse } = wasm_bindgen;

const input = document.getElementById("input");
const output = document.getElementById("output");
const error = document.getElementById("error");

function render() {
  try {
    const chars = parse(input.value);
    error.textContent = "";
    output.innerHTML = chars
      .map(
        (c) => `<tr class="${c.tone}">
          <td>${c.spell}</td><td>${c.speek}</td><td>${c.tone}</td>
          <td>${c.pitch.toFixed(2)}</td><td>${c.rate.toFixed(2)}</td>
        </tr>`,
      )
      .join("");
  } catch (e) {
    error.textContent = e.message ?? String(e);
  }
}

input.addEventListener("input", render);
render();
