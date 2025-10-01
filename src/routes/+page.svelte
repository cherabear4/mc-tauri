<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
    import { isDraggingModuleOne } from "../lib/store";

  // ---- STATE ----
  let name = "";
  let greetMsg = "";
  let windowState = false; // overlay visible
  type Tab = "Combat" | "Visual" | "World" | "Misc";
  let activeTab: Tab = "Combat";

  // Keep overlay globally so we can reuse instead of spawning multiples
  let overlay: WebviewWindow | null = null;

  function win() {
    // Reuse existing window if already created
    if (!overlay || overlay.label !== "overlay-one") {
      overlay = new WebviewWindow("overlay-one", { url: "overlay-one" });
    }
    overlay?.show();
  }

  function tgOverlay() {
    windowState = !windowState;
    if (windowState) {
      win();
    } else {
      overlay?.hide();
    }
  }

  function tgPos() {
    $isDraggingModuleOne = !$isDraggingModuleOne;
    if (windowState && $isDraggingModuleOne ) {
      overlay?.setIgnoreCursorEvents(false);
    } else {
      overlay?.setIgnoreCursorEvents(true);
    }
  }

  const tabs: readonly Tab[] = ["Combat", "Visual", "World", "Misc"] as const;

  // ---- REACTIVE DERIVED ----
  $: statusLabel =
    !windowState ? "Overlay: Hidden" : $isDraggingModuleOne ? "Overlay: Dragging" : "Overlay: Visible";

  $: statusColor =
    !windowState
      ? "bg-[#2B2B2B] text-[#A0A0A0]"
      : $isDraggingModuleOne
      ? "bg-[#00AEEF]/20 text-[#00AEEF]"
      : "bg-[#4CAF50]/20 text-[#4CAF50]";

  // tab classes
  function tabClass(t: Tab) {
    const isActive = activeTab === t;
    return [
      "text-[13px] px-3 py-1.5 rounded-md transition",
      "border border-transparent shadow-sm select-none",
      isActive
        ? "bg-[#111214] text-white border-[#00AEEF]/50 shadow-[0_0_20px_rgba(0,174,239,.2)]"
        : "bg-[#1C1C1C] text-[#EAEAEA]/80 hover:text-[#EAEAEA] hover:bg-[#222] hover:border-[#2d2d2d]"
    ].join(" ");
  }
</script>

<main
  data-tauri-drag-region
  class="relative h-screen text-[#EAEAEA] bg-[#0D0D0D] selection:bg-[#00AEEF]/30 selection:text-white"
>
  <!-- subtle noise overlay -->
  <div class="pointer-events-none absolute inset-0 opacity-[0.06] mix-blend-overlay"
       style="background-image: url('data:image/svg+xml;utf8,<svg xmlns=%22http://www.w3.org/2000/svg%22 width=%22120%22 height=%22120%22 viewBox=%220 0 120 120%22><filter id=%22n%22><feTurbulence type=%22fractalNoise%22 baseFrequency=%220.9%22 numOctaves=%222%22 stitchTiles=%22stitch%22/></filter><rect width=%22100%25%22 height=%22100%25%22 filter=%22url(%23n)%22/></svg>');">
  </div>

  <!-- TOP BAR (drag region only here so buttons remain clickable) -->
  <header data-tauri-drag-region class="sticky top-0 z-20">
    <div data-tauri-drag-region class="flex items-center justify-between gap-4 px-5 py-3 backdrop-blur supports-[backdrop-filter]:bg-[#0D0D0D]/70">
      <div class="flex items-center gap-3">
        <div class="h-7 w-7 rounded-md bg-[#00AEEF]/20 ring-1 ring-[#00AEEF]/40 shadow-[0_0_30px_rgba(0,174,239,.25)]" />
        <h1 class="text-lg font-semibold tracking-wide select-none">TauriMc</h1>
        <span class={`ml-3 text-[11px] px-2 py-1 rounded ${statusColor} border border-white/5`}>
          {statusLabel}
        </span>
      </div>

      <nav class="flex items-center gap-2" data-tauri-drag-region="true">
        {#each tabs as t}
          <button class={tabClass(t)} on:click={() => (activeTab = t)}>{t}</button>
        {/each}
      </nav>
    </div>
    <div class="h-px w-full bg-gradient-to-r from-transparent via-[#2b2b2b] to-transparent"></div>
  </header>

  <!-- CONTENT -->
  <section class="px-5 py-5">
    <div class="relative rounded-xl">
      <!-- cyan glow border -->
      <div
        class="absolute -inset-[1px] rounded-[0.85rem] bg-[conic-gradient(at_30%_10%,_rgba(0,174,239,.55),_transparent_30%,_rgba(255,255,255,.06)_60%,_transparent_80%)] opacity-40 blur-[6px] pointer-events-none">
      </div>

      <div
        class="relative w-full min-h-[70vh] rounded-xl bg-[#101114]/90 backdrop-blur-xl border border-white/5 shadow-[0_10px_40px_rgba(0,0,0,.45)]">
        <!-- panel header -->
        <div class="flex items-center justify-between p-4 border-b border-white/5">
          <div class="flex items-center gap-3">
            <div class="h-2 w-2 rounded-full bg-[#00AEEF] shadow-[0_0_10px_rgba(0,174,239,.9)]"></div>
            <h2 class="text-sm tracking-wide uppercase text-[#EAEAEA]/90 select-none">{activeTab}</h2>
          </div>

          <div class="flex items-center gap-2">
            <button
              class="group relative overflow-hidden rounded-md px-4 py-2 text-sm bg-[#15161a] border border-[#2a2b2f] hover:border-[#00AEEF]/50 transition"
              on:click={tgOverlay}
            >
              <span class="relative z-10">Toggle Overlay</span>
              <span class="absolute inset-0 opacity-0 group-hover:opacity-100 transition bg-gradient-to-r from-transparent via-[#00AEEF]/20 to-transparent"></span>
            </button>

            <button
              class="rounded-md px-4 py-2 text-sm bg-[#00AEEF] text-black font-medium hover:brightness-110 active:brightness-95 shadow-[0_0_24px_rgba(0,174,239,.4)] transition"
              on:click={tgPos}
            >
              {$isDraggingModuleOne ? "Lock Position" : "Change Position"}
            </button>
          </div>
        </div>

        <!-- panel body -->
        <div class="p-4">
          <div class="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
            {#each Array.from({ length: 6 }) as _, i}
              <div class="group rounded-lg border border-white/5 bg-[#0f1013] p-4 hover:bg-[#111318] transition">
                <div class="flex items-center justify-between mb-2">
                  <h3 class="text-sm font-medium text-[#EAEAEA]">Setting {i + 1}</h3>
                  <span class="text-[10px] px-2 py-[2px] rounded bg-[#1C1C1C] text-[#A0A0A0] group-hover:text-[#EAEAEA]/80">
                    {activeTab}
                  </span>
                </div>
                <p class="text-xs text-[#A0A0A0] mb-3">
                  Tuned for clarity and speed. Hover to feel the elevation.
                </p>
                <div class="flex items-center gap-2">
                  <button class="text-xs px-3 py-1.5 rounded bg-[#15161a] border border-[#26272c] hover:border-[#00AEEF]/50 hover:text-white transition">
                    Default
                  </button>
                  <button class="text-xs px-3 py-1.5 rounded bg-[#00AEEF]/10 text-[#00AEEF] border border-[#00AEEF]/30 hover:bg-[#00AEEF]/20 transition">
                    Apply
                  </button>
                </div>
              </div>
            {/each}
          </div>
        </div>
      </div>
    </div>
  </section>
</main>

<style>
  /* Make the entire window truly dark and remove light gutters/scrollbars */
  :global(:root) { color-scheme: dark; }
  :global(html, body, #app) {
    height: 100%;
    background: #0D0D0D;
    margin: 0;
    overflow: hidden; /* prevents OS-level white gutter flashes */
  }
  /* Allow inner content to scroll, not the page */
  main { overflow: auto; }

  /* Compact themed scrollbars */
  :global(::-webkit-scrollbar) { width: 10px; height: 10px; }
  :global(::-webkit-scrollbar-thumb) {
    background: linear-gradient(180deg, rgba(0,174,239,.55), rgba(0,174,239,.15));
    border-radius: 10px;
    border: 2px solid #0D0D0D;
  }
  :global(::-webkit-scrollbar-track) { background: #0D0D0D; }
</style>