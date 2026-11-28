const { parse } = wasm_bindgen;

const input = document.getElementById("input");
const output = document.getElementById("output");
const error = document.getElementById("error");
const play = document.getElementById("play");
const stop = document.getElementById("stop");

const LEAD = 0.1;
const TAIL = 0.25;
const CHUNK = 80;
const SMOOTH = 0.35;

let chars = [];
let current = null;
let session = 0;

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

function highlight(index = -1) {
    [...output.rows].forEach((row, i) => row.classList.toggle("playing", i === index));
}

function ttsUrl(text) {
    return `https://translate.google.com/translate_tts?ie=UTF-8&tl=ko&client=tw-ob&q=${encodeURIComponent(text)}`;
}

function chunks() {
    const result = [];
    for (let start = 0; start < chars.length; start += CHUNK) {
        result.push({ start, items: chars.slice(start, start + CHUNK) });
    }
    return result;
}

function load(chunk) {
    const audio = new Audio(ttsUrl(chunk.items.map((c) => c.speek).join("")));
    audio.preservesPitch = audio.mozPreservesPitch = audio.webkitPreservesPitch = false;
    return new Promise((resolve, reject) => {
        audio.addEventListener("canplaythrough", () => resolve({ ...chunk, audio }), { once: true });
        audio.addEventListener("error", () => reject(new Error("TTS 로드 실패")), { once: true });
    });
}

function targetPitch(items, position, low) {
    const index = Math.min(items.length - 1, Math.max(0, Math.floor(position)));
    const c = items[index];
    if (c.tone !== "LONG") return { index, pitch: c.pitch };
    const progress = Math.min(1, Math.max(0, position - index));
    return { index, pitch: low + (c.pitch - low) * progress };
}

function stopAll() {
    session++;
    current?.audio.pause();
    current = null;
    highlight();
}

function playChunk(list, n, id, low) {
    if (id !== session || n >= list.length) return highlight();
    const chunk = list[n];
    const { audio, items, start } = chunk;
    current = chunk;
    audio.playbackRate = items[0].pitch;
    audio.addEventListener("ended", () => playChunk(list, n + 1, id, low), { once: true });
    audio.play();

    const tick = () => {
        if (id !== session || audio.ended) return;
        const span = (audio.duration - LEAD - TAIL) / items.length;
        const position = (audio.currentTime - LEAD) / span;
        const { index, pitch } = targetPitch(items, position, low);
        audio.playbackRate += (pitch - audio.playbackRate) * SMOOTH;
        highlight(start + index);
        requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
}

async function speak() {
    stopAll();
    const id = session;
    if (chars.length === 0) return;
    const low = Math.min(...chars.map((c) => c.pitch));
    try {
        const list = await Promise.all(chunks().map(load));
        if (id === session) playChunk(list, 0, id, low);
    } catch (e) {
        error.textContent = e.message;
    }
}

input.addEventListener("input", () => {
    stopAll();
    render();
});

play.addEventListener("click", speak);
stop.addEventListener("click", stopAll);

render();
