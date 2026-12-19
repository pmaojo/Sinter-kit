<script lang="ts">
  let { label = 'CUTOFF', hint = '', value = $bindable(0.68) }: { label?: string; hint?: string; value?: number } = $props();
  let startY = 0;
  let startValue = 0;
  let dragging = $state(false);

  function down(e: PointerEvent) {
    dragging = true;
    startY = e.clientY;
    startValue = value;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (!dragging) return;
    const fine = e.shiftKey ? 0.25 : 1;
    value = Math.min(1, Math.max(0, startValue + ((startY - e.clientY) / 170) * fine));
  }
  function key(e: KeyboardEvent) {
    if (e.key === 'ArrowUp' || e.key === 'ArrowRight') value = Math.min(1, value + 0.02);
    if (e.key === 'ArrowDown' || e.key === 'ArrowLeft') value = Math.max(0, value - 0.02);
  }
  const angle = $derived(-135 + value * 270);
</script>

<div class="knob-wrap">
  <div
    class="knob"
    role="slider"
    tabindex="0"
    aria-label={label}
    aria-valuemin="0"
    aria-valuemax="100"
    aria-valuenow={Math.round(value * 100)}
    onpointerdown={down}
    onpointermove={move}
    onpointerup={() => (dragging = false)}
    ondblclick={() => (value = 0.5)}
    onkeydown={key}
  >
    <div class="skirt"></div>
    <div class="body" style="transform: rotate({angle}deg)"><div class="line"></div></div>
  </div>
  <span>{label}</span>
  <small>{hint}</small>
</div>

<style>
  .knob-wrap { display: grid; justify-items: center; gap: 0.35rem; color: #e8e2d4; }
  .knob { position: relative; width: 132px; height: 132px; cursor: ns-resize; touch-action: none; outline: none; }
  .knob:focus-visible { filter: drop-shadow(0 0 6px #d96f32); }
  .skirt {
    position: absolute; inset: 0; border-radius: 50%;
    background: conic-gradient(from 210deg, #8a8d90, #d7d9db, #6d7073, #c9cbcd, #7c7f82);
    box-shadow: 0 10px 22px rgb(0 0 0 / 0.55), inset 0 1px 2px rgb(255 255 255 / 0.7);
  }
  .body {
    position: absolute; inset: 16px; border-radius: 50%;
    background: radial-gradient(circle at 35% 30%, #4a4d50, #17181a 68%);
    box-shadow: inset 0 2px 3px rgb(255 255 255 / 0.25), 0 4px 10px rgb(0 0 0 / 0.6);
  }
  .line {
    position: absolute; left: calc(50% - 2px); top: 6px; width: 4px; height: 34px;
    border-radius: 2px; background: #f4efe2;
  }
  span { letter-spacing: 0.18em; font-size: 0.8rem; }
  small { color: #9b9587; font-size: 0.7rem; }
</style>
