const { parse } = wasm_bindgen;
const $ = (id) => document.getElementById(id);
const [input, output, error] = ["input", "output", "error"].map($);

const LEAD = 0.1; // TTS 앞쪽 무음 (초)
const TAIL = 0.25; // TTS 뒤쪽 무음 (초)
const CHUNK = 80;
const SMOOTH = 0.35;
const PREFETCH_DELAY = 500;
const SPACE = 0.3; // 띄어쓰기 쉼 길이 (글자 1개 대비)

let chars = [];
let chunks = [];
let cache = new Map();
let session = 0;
let audio = null;
let lit = null;
let prefetchTimer = 0;

function render() {
    try {
        chars = parse(input.value);
        error.textContent = "";
    } catch (e) {
        chars = [];
        error.textContent = e.message ?? String(e);
    }
    output.innerHTML = chars
        .map((c) => `<tr class="${c.tone}${c.space ? " space" : ""}"><td>${c.spell}</td><td>${c.speek}</td><td>${c.tone}</td><td>${c.pitch.toFixed(2)}</td><td>${c.rate.toFixed(2)}</td></tr>`)
        .join("");
    chunks = [];
    for (let start = 0; start < chars.length; start += CHUNK) {
        const items = chars.slice(start, start + CHUNK);
        const offsets = [];
        let total = 0;
        for (const c of items) offsets.push(total), (total += c.space ? 1 + SPACE : 1);
        const text = items.map((c) => c.speek + (c.space ? " " : "")).join("");
        chunks.push({ start, items, offsets, total, text });
    }
}

function highlight(index = -1) {
    const row = output.rows[index] ?? null;
    if (row === lit) return;
    lit?.classList.remove("playing");
    row?.classList.add("playing");
    lit = row;
}

function load(text) {
    if (!cache.has(text)) {
        const a = new Audio(`https://translate.google.com/translate_tts?ie=UTF-8&tl=ko&client=tw-ob&q=${encodeURIComponent(text)}`);
        a.preload = "auto";
        a.preservesPitch = a.mozPreservesPitch = a.webkitPreservesPitch = false;
        const p = new Promise((resolve, reject) => {
            a.addEventListener("canplaythrough", () => resolve(a), { once: true });
            a.addEventListener("error", () => (cache.delete(text), reject(new Error("TTS 로드 실패"))), { once: true });
        });
        p.catch(() => {});
        cache.set(text, p);
    }
    return cache.get(text);
}

function prefetch() {
    cache = new Map(chunks.filter((c) => cache.has(c.text)).map((c) => [c.text, cache.get(c.text)]));
    chunks.forEach((c) => load(c.text));
}

function duration(a) {
    if (Number.isFinite(a.duration)) return a.duration;
    const b = a.buffered;
    return b.length ? b.end(b.length - 1) : NaN;
}

function stopAll() {
    session++;
    audio?.pause();
    audio = null;
    highlight();
}

function playChunk(list, n, id, low) {
    if (id !== session) return;
    if (n >= list.length) return highlight();
    const { a, start, items, offsets, total } = list[n];
    audio = a;
    a.currentTime = 0;
    a.playbackRate = items[0].pitch;
    a.onended = () => playChunk(list, n + 1, id, low);
    a.play();

    // currentTime은 브라우저에 따라 띄엄띄엄 갱신되므로 갱신 사이를 시계로 보간
    let lastTime = -1, lastStamp = 0, index = 0;
    const tick = (now) => {
        if (id !== session || a.ended) return;
        if (a.currentTime !== lastTime) (lastTime = a.currentTime), (lastStamp = now);
        const time = a.paused ? lastTime : lastTime + ((now - lastStamp) / 1000) * a.playbackRate;
        const span = (duration(a) - LEAD - TAIL) / total;
        if (span > 0) {
            const pos = (time - LEAD) / span;
            while (index + 1 < items.length && offsets[index + 1] <= pos) index++;
            const c = items[index];
            let pitch = c.pitch;
            if (c.tone === "LONG") {
                const end = offsets[index + 1] ?? total;
                const t = Math.min(1, Math.max(0, (pos - offsets[index]) / (end - offsets[index])));
                pitch = low + (c.pitch - low) * t;
            }
            a.playbackRate += (pitch - a.playbackRate) * SMOOTH;
            highlight(start + index);
        }
        requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
}

async function speak() {
    stopAll();
    const id = session;
    if (!chars.length) return;
    const low = Math.min(...chars.map((c) => c.pitch));
    try {
        const list = await Promise.all(chunks.map(async (c) => ({ ...c, a: await load(c.text) })));
        playChunk(list, 0, id, low);
    } catch (e) {
        if (id === session) error.textContent = e.message;
    }
}

input.addEventListener("input", () => {
    stopAll();
    render();
    clearTimeout(prefetchTimer);
    prefetchTimer = setTimeout(prefetch, PREFETCH_DELAY);
});
$("play").addEventListener("click", speak);
$("stop").addEventListener("click", stopAll);

render();
prefetch();
