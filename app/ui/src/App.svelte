<script lang="ts">
  import { onMount, tick } from "svelte";
  import * as api from "./lib/api";
  import type { PassageDto } from "./lib/generated/PassageDto";
  import type { ReverseDto } from "./lib/generated/ReverseDto";
  import type { TokenDetailDto } from "./lib/generated/TokenDetailDto";
  import type { TokenDto } from "./lib/generated/TokenDto";

  type Mode = "interlinear" | "reverse" | "scale";
  let mode = $state<Mode>("interlinear");
  let method = $state("claude");
  let passage = $state<PassageDto | null>(null);
  let rev = $state<ReverseDto | null>(null);
  let card = $state<{ d: TokenDetailDto; x: number; y: number } | null>(null);
  let panel = $state<TokenDetailDto | null>(null);
  let status = $state("");
  let hoverMs: number[] = [];
  let reader: HTMLElement;

  const rows = $derived(
    mode === "scale"
      ? ["form", "lemma", "parse", "gloss", "relation", "conf"]
      : ["form", "lemma", "parse", "gloss"],
  );

  async function open(m: Mode) {
    mode = m;
    card = null;
    const t0 = performance.now();
    let q = 0;
    if (m === "reverse") {
      passage = null;
      rev = await api.reverse(1, 1, 100, method);
      q = rev.query_ms;
    } else {
      rev = null;
      passage = m === "scale" ? await api.passage("perseus-od", 1, 1, 444) : await api.passage("murray-od", 1, 1, 100);
      q = passage.query_ms;
    }
    const tData = performance.now();
    await tick();
    await api.painted();
    const total = performance.now() - t0;
    const tokens = passage ? passage.lines.reduce((a, l) => a + l.tokens.length, 0) : rev!.segments.reduce((a, s) => a + s.words.length, 0);
    status = `${m}: ${tokens} items, query ${q.toFixed(1)} ms, IPC+query ${(tData - t0).toFixed(1)} ms, open to paint ${total.toFixed(1)} ms`;
    await api.logTiming({ kind: "open", mode: m, method, tokens, query_ms: q, ipc_ms: tData - t0, open_ms: total });
    return total;
  }

  async function hover(t: TokenDto, el: HTMLElement) {
    const t0 = performance.now();
    const d = await api.token(t.id);
    if (!d) return;
    const r = el.getBoundingClientRect();
    card = { d, x: Math.min(r.left, window.innerWidth - 360), y: r.bottom + 6 };
    await tick();
    await new Promise((res) => requestAnimationFrame(res));
    const ms = performance.now() - t0;
    hoverMs.push(ms);
    return ms;
  }

  async function select(t: TokenDto) {
    panel = await api.token(t.id);
  }

  /** Scripted scroll through the open view, recording frame intervals. */
  async function scrollTest(): Promise<{ frames: number; p50: number; p95: number; max: number }> {
    const el = reader;
    el.scrollTop = 0;
    await api.painted();
    const deltas: number[] = [];
    let last = performance.now();
    await new Promise<void>((done) => {
      const step = () => {
        const now = performance.now();
        deltas.push(now - last);
        last = now;
        el.scrollTop += 40;
        if (el.scrollTop + el.clientHeight >= el.scrollHeight - 2 || deltas.length > 1500) done();
        else requestAnimationFrame(step);
      };
      requestAnimationFrame(step);
    });
    deltas.shift();
    const s = [...deltas].sort((a, b) => a - b);
    const q = (p: number) => s[Math.min(s.length - 1, Math.floor(p * s.length))];
    return { frames: s.length, p50: q(0.5), p95: q(0.95), max: s[s.length - 1] };
  }

  async function bench() {
    const results: Record<string, unknown> = {};
    for (const m of ["interlinear", "reverse", "scale"] as Mode[]) {
      const opens: number[] = [];
      for (let i = 0; i < 5; i++) opens.push(await open(m));
      results[`${m}_open_ms`] = opens;
      results[`${m}_scroll`] = await scrollTest();
    }
    // hover: 50 tokens of the scale view
    await open("scale");
    hoverMs = [];
    const toks = passage!.lines.flatMap((l) => l.tokens).filter((_, i) => i % 61 === 0).slice(0, 50);
    for (const t of toks) {
      const el = reader.querySelector<HTMLElement>(`[data-id="${t.id}"]`)!;
      el.scrollIntoView({ block: "center" });
      await api.painted();
      await hover(t, el);
    }
    const hs = [...hoverMs].sort((a, b) => a - b);
    results.hover = { n: hs.length, p50: hs[Math.floor(hs.length / 2)], p95: hs[Math.floor(hs.length * 0.95)], max: hs[hs.length - 1] };
    // font check: is Gentium Plus actually used?
    results.font_loaded = document.fonts.check('20px "Gentium Plus"', "ἄνδρα μοι ἔννεπε");
    await api.logTiming({ kind: "bench", ...results });
    status = "bench done: " + JSON.stringify(results.hover);
    await open("interlinear");
  }

  /** SPIKE_DEMO=1: step through every view, holding each so it can be captured. */
  async function demo() {
    const hold = async (step: string) => {
      await api.painted();
      await api.logTiming({ kind: "demo", step });
      await new Promise((r) => setTimeout(r, 4000));
    };
    const el = (id: string) => reader.querySelector<HTMLElement>(`[data-id="${id}"]`)!;
    await open("interlinear");
    await hold("1-interlinear");
    await hover(passage!.lines[1].tokens[5], el("murray-od:1.2.6"));
    await hold("2-hover-card");
    card = null;
    await select(passage!.lines[0].tokens[4]);
    await hold("3-lexicon-panel");
    panel = null;
    reader.scrollTop = reader.scrollHeight * 0.55;
    await hold("4-interlinear-later-lines");
    method = "claude";
    await open("reverse");
    await hold("5-reverse-claude");
    const g = reader.querySelector<HTMLElement>(".gk")!;
    g.dispatchEvent(new MouseEvent("mouseenter"));
    await new Promise((r) => setTimeout(r, 300));
    await hold("6-reverse-hover");
    card = null;
    method = "eflomal";
    await open("reverse");
    await hold("7-reverse-eflomal");
    await open("scale");
    await hold("8-scale-test");
    await api.logTiming({ kind: "demo", step: "done" });
  }

  onMount(async () => {
    await document.fonts.ready;
    await open("interlinear");
    if (await api.benchMode()) await bench();
    if (await api.demoMode()) await demo();
  });

  function cell(t: TokenDto, r: string): string {
    switch (r) {
      case "form": return t.pre + t.form + t.post;
      case "lemma": return t.lemma ?? "";
      case "parse": return t.parse ?? "";
      case "gloss": return t.gloss ?? "";
      case "relation": return t.relation ?? "";
      case "conf": return t.conf == null ? "" : t.conf.toFixed(2);
    }
    return "";
  }
</script>

<header>
  <strong>Odyssey 1</strong>
  <nav>
    <button class:on={mode === "interlinear"} onclick={() => open("interlinear")}>Interlinear 1–100</button>
    <button class:on={mode === "reverse"} onclick={() => open("reverse")}>Reverse 1–100</button>
    <button class:on={mode === "scale"} onclick={() => open("scale")}>Scale test (Perseus, 444 lines)</button>
  </nav>
  {#if mode === "reverse"}
    <select bind:value={method} onchange={() => open("reverse")}>
      <option value="claude">Claude session links</option>
      <option value="eflomal">eflomal (local aligner)</option>
    </select>
  {/if}
  <button class="bench" onclick={bench}>Run timing test</button>
</header>

<main>
  <section class="reader" bind:this={reader} onscroll={() => (card = null)}>
    {#if passage}
      {#each passage.lines as line (line.n)}
        <div class="line">
          <span class="ln">{line.n}</span>
          <div class="stacks">
            {#each line.tokens as t (t.id)}
              <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
              <div class="stack" data-id={t.id} class:nolemma={!t.lemma} onmouseenter={(e) => hover(t, e.currentTarget as HTMLElement)} onmouseleave={() => (card = null)} onclick={() => select(t)}>
                {#each rows as r}
                  <span class={"r-" + r}>{cell(t, r) || " "}</span>
                {/each}
              </div>
            {/each}
          </div>
        </div>
      {/each}
    {:else if rev}
      {#each rev.segments as s (s.start)}
        <div class="seg">
          <div class="seghead">lines {s.start}–{s.end}</div>
          <div class="enwords">
            {#each s.words as w (w.id)}
              <div class="enw" class:linked={w.greek.length > 0} class:uncertain={w.uncertain}>
                <span class="en">{w.pre}{w.form}{w.post}</span>
                {#each w.greek as g (g.id)}
                  <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
                  <span class="gk" onmouseenter={(e) => hover(g, e.currentTarget as HTMLElement)} onmouseleave={() => (card = null)} onclick={() => select(g)}>{g.form}</span>
                {/each}
              </div>
            {/each}
          </div>
          {#if s.unlinked.length}
            <div class="chips"><span class="chiplabel">not linked:</span>
              {#each s.unlinked as g (g.id)}<span class="chip">{g.form}</span>{/each}
            </div>
          {/if}
        </div>
      {/each}
    {/if}
  </section>

  {#if panel}
    <aside>
      <button class="close" onclick={() => (panel = null)}>×</button>
      <h2 class="gk-big">{panel.form}</h2>
      <p><span class="gk-big">{panel.lemma}</span> · {panel.parse_long}</p>
      <p class="muted">{panel.lemma_count} occurrences in the slice · confidence {panel.conf?.toFixed(2)} · {panel.path}</p>
      {#each panel.entries as e}
        <h3>{e.source === "lsj" ? "LSJ" : "Autenrieth"}</h3>
        <p class="entry">{e.text.slice(0, 2500)}{e.text.length > 2500 ? " …" : ""}</p>
      {/each}
    </aside>
  {/if}
</main>

{#if card}
  <div class="card" style="left:{card.x}px; top:{card.y}px">
    <div class="gk-big">{card.d.lemma ?? "—"}</div>
    <div>{card.d.parse_long ?? ""}</div>
    <div class="muted">{card.d.gloss ?? ""}</div>
    <div class="faint">{card.d.entries.map((e) => (e.source === "lsj" ? "LSJ" : "Autenrieth")).join(" · ")} · click for entry</div>
  </div>
{/if}

<footer>{status}</footer>

<style>
  header { display: flex; gap: 12px; align-items: center; padding: 8px 16px; border-bottom: 1px solid var(--line); position: sticky; top: 0; background: var(--bg); }
  nav { display: flex; gap: 4px; }
  button, select { font: 13px var(--ui); padding: 4px 10px; border: 1px solid var(--line); background: var(--card); color: var(--fg); border-radius: 5px; cursor: pointer; }
  button.on { background: var(--accent); color: white; border-color: var(--accent); }
  .bench { margin-left: auto; }
  main { display: flex; height: calc(100vh - 78px); }
  .reader { flex: 1; overflow-y: auto; padding: 12px 24px 48px; }
  .line { display: flex; gap: 10px; padding: 6px 0; border-bottom: 1px solid var(--line); }
  .ln { width: 2.5em; color: var(--faint); font-size: 12px; text-align: right; padding-top: 6px; flex: none; }
  .stacks { display: flex; flex-wrap: wrap; gap: 4px 14px; }
  .stack { display: flex; flex-direction: column; cursor: pointer; padding: 1px 2px; border-radius: 4px; min-width: 2em; }
  .stack:hover { background: var(--hi); }
  .r-form { font: 21px/1.3 var(--greek); }
  .r-lemma { font: 15px var(--greek); color: var(--accent); }
  .r-parse { font: 11px var(--ui); color: var(--muted); }
  .r-gloss { font: italic 12px var(--greek); color: var(--muted); max-width: 13em; }
  .r-relation, .r-conf { font: 10px var(--ui); color: var(--faint); }
  .nolemma .r-form { color: var(--warn); }
  .seg { padding: 10px 0 14px; border-bottom: 1px solid var(--line); }
  .seghead { font-size: 11px; color: var(--faint); margin-bottom: 6px; }
  .enwords { display: flex; flex-wrap: wrap; gap: 6px 7px; }
  .enw { display: flex; flex-direction: column; align-items: flex-start; }
  .en { font: 17px/1.3 var(--greek); }
  .enw:not(.linked) .en { color: var(--faint); }
  .enw.uncertain .en { text-decoration: underline dotted var(--warn); }
  .gk { font: 15px var(--greek); color: var(--accent); cursor: pointer; }
  .gk:hover { background: var(--hi); }
  .chips { margin-top: 8px; display: flex; gap: 6px; flex-wrap: wrap; align-items: center; }
  .chiplabel { font-size: 11px; color: var(--faint); }
  .chip { font: 14px var(--greek); padding: 1px 6px; border: 1px dashed var(--line); border-radius: 10px; color: var(--muted); }
  aside { width: 380px; border-left: 1px solid var(--line); overflow-y: auto; padding: 12px 16px; position: relative; }
  aside h3 { font-size: 12px; text-transform: uppercase; letter-spacing: 0.05em; color: var(--muted); margin: 16px 0 4px; }
  .entry { font: 14px/1.45 var(--greek); }
  .close { position: absolute; right: 10px; top: 10px; }
  .gk-big { font-family: var(--greek); font-size: 20px; }
  .card { position: fixed; z-index: 10; width: 340px; background: var(--card); border: 1px solid var(--line); border-radius: 8px; padding: 10px 12px; box-shadow: 0 6px 24px rgba(0,0,0,.15); font-size: 13px; display: grid; gap: 3px; pointer-events: none; }
  .muted { color: var(--muted); }
  .faint { color: var(--faint); font-size: 11px; }
  footer { position: fixed; bottom: 0; left: 0; right: 0; font-size: 11px; color: var(--muted); padding: 4px 16px; border-top: 1px solid var(--line); background: var(--bg); }
</style>
