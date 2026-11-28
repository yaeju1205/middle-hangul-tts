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
const PREFETCH_DELAY = 500;
const SPACE_TEXT = " ";
const SPACE = 1.0;

let chars = [];
let current = null;
let session = 0;
let cache = new Map();
let prefetchTimer = 0;

function render() {
    try {
        chars = parse(input.value);
        error.textContent = "";
        output.innerHTML = chars
            .map(
                (c) => `<tr class="${c.tone}${c.space ? " space" : ""}">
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
        const items = chars.slice(start, start + CHUNK);
        const offsets = [];
        let total = 0;
        for (const c of items) {
            offsets.push(total);
            total += c.space ? 1 + SPACE : 1;
        }
        result.push({ start, items, offsets, total });
    }
    return result;
}

function chunkText(chunk) {
    return chunk.items.map((c) => c.speek + (c.space ? SPACE_TEXT : "")).join("");
}

function load(text) {
    if (cache.has(text)) return cache.get(text);
    const audio = new Audio(ttsUrl(text));
    audio.preload = "auto";
    audio.preservesPitch = audio.mozPreservesPitch = audio.webkitPreservesPitch = false;
    const promise = new Promise((resolve, reject) => {
        audio.addEventListener("canplaythrough", () => resolve(audio), { once: true });
        audio.addEventListener(
            "error",
            () => {
                cache.delete(text);
                reject(new Error("TTS 로드 실패"));
            },
            { once: true },
        );
    });
    promise.catch(() => {});
    cache.set(text, promise);
    return promise;
}

function prefetch() {
    const texts = chunks().map(chunkText);
    cache = new Map(texts.filter((text) => cache.has(text)).map((text) => [text, cache.get(text)]));
    texts.forEach(load);
}

function targetPitch({ items, offsets, total }, position, low) {
    let index = 0;
    while (index + 1 < items.length && offsets[index + 1] <= position) index++;
    const c = items[index];
    if (c.tone !== "LONG") return { index, pitch: c.pitch };
    const end = index + 1 < items.length ? offsets[index + 1] : total;
    const progress = Math.min(1, Math.max(0, (position - offsets[index]) / (end - offsets[index])));
    return { index, pitch: low + (c.pitch - low) * progress };
}

function mediaDuration(audio) {
    if (Number.isFinite(audio.duration)) return audio.duration;
    const { buffered } = audio;
    return buffered.length ? buffered.end(buffered.length - 1) : NaN;
}

function stopAll() {
    session++;
    current?.audio.pause();
    current = null;
    highlight();
}

function playChunk(list, n, id, low) {
    if (id !== session) return;
    if (n >= list.length) return highlight();
    const chunk = list[n];
    const { audio, items, start } = chunk;
    current = chunk;
    audio.currentTime = 0;
    audio.playbackRate = items[0].pitch;
    audio.onended = () => playChunk(list, n + 1, id, low);
    audio.play();

    const tick = () => {
        if (id !== session || audio.ended) return;
        const span = (mediaDuration(audio) - LEAD - TAIL) / chunk.total;
        if (span > 0) {
            const position = (audio.currentTime - LEAD) / span;
            const { index, pitch } = targetPitch(chunk, position, low);
            audio.playbackRate += (pitch - audio.playbackRate) * SMOOTH;
            highlight(start + index);
        }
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
        const list = await Promise.all(chunks().map(async (chunk) => ({ ...chunk, audio: await load(chunkText(chunk)) })));
        if (id === session) playChunk(list, 0, id, low);
    } catch (e) {
        error.textContent = e.message;
    }
}

input.addEventListener("input", () => {
    stopAll();
    render();
    clearTimeout(prefetchTimer);
    prefetchTimer = setTimeout(prefetch, PREFETCH_DELAY);
});

play.addEventListener("click", speak);
stop.addEventListener("click", stopAll);

render();
prefetch();
