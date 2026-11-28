const { parse } = wasm_bindgen;

const input = document.getElementById("input");
const output = document.getElementById("output");
const error = document.getElementById("error");
const play = document.getElementById("play");
const stop = document.getElementById("stop");

let chars = [];

function render() {
  try {
    chars = parse(input.value);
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
    chars = [];
    error.textContent = e.message ?? String(e);
  }
}

function highlight(index) {
  [...output.rows].forEach((row, i) => row.classList.toggle("playing", i === index));
}

function speak() {
  speechSynthesis.cancel();
  const voice = speechSynthesis.getVoices().find((v) => v.lang.startsWith("ko"));
  chars.forEach((c, i) => {
    const utterance = new SpeechSynthesisUtterance(c.speek);
    utterance.lang = "ko-KR";
    utterance.voice = voice ?? null;
    utterance.pitch = c.pitch;
    utterance.rate = c.rate;
    utterance.onstart = () => highlight(i);
    if (i === chars.length - 1) utterance.onend = () => highlight(-1);
    speechSynthesis.speak(utterance);
  });
}

input.addEventListener("input", () => {
  speechSynthesis.cancel();
  render();
});
play.addEventListener("click", speak);
stop.addEventListener("click", () => {
  speechSynthesis.cancel();
  highlight(-1);
});
render();
