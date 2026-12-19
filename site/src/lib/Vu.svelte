<script lang="ts">
  import { onMount } from 'svelte';
  let { level = 0.6 }: { level?: number } = $props();
  let needle = $state(-42);
  let velocity = 0;

  onMount(() => {
    let raf = 0;
    let last = performance.now();
    const tick = (now: number) => {
      const dt = Math.min(0.05, (now - last) / 1000);
      last = now;
      const target = -42 + Math.min(1, level) * 84;
      // Spring ballistics, like the needle in the SDK core.
      velocity += ((target - needle) * 90 - velocity * 11) * dt;
      needle += velocity * dt;
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  });
</script>

<div class="vu" aria-hidden="true">
  <div class="face">
    <span class="mark m20">20</span><span class="mark m7">7</span>
    <span class="mark m3">3</span><span class="mark m0">0</span>
    <span class="mark red m3r">+3</span>
    <span class="vu-label">VU</span>
    <div class="needle" style="transform: rotate({needle}deg)"></div>
    <div class="hub"></div>
  </div>
</div>

<style>
  .vu {
    width: 220px; padding: 10px; border-radius: 8px;
    background: linear-gradient(#2b2b2d, #101012);
    box-shadow: 0 12px 26px rgb(0 0 0 / 0.55), inset 0 1px 1px rgb(255 255 255 / 0.2);
  }
  .face {
    position: relative; height: 118px; border-radius: 4px; overflow: hidden;
    background: radial-gradient(circle at 50% 115%, #f7ecd2, #e9d9b4 72%, #dcc493);
  }
  .mark { position: absolute; top: 14px; font-size: 0.72rem; color: #3a332a; font-weight: 700; }
  .m20 { left: 16px; } .m7 { left: 62px; } .m3 { left: 104px; }
  .m0 { right: 52px; } .m3r { right: 14px; }
  .red { color: #b3372a; }
  .vu-label { position: absolute; top: 38px; left: 50%; transform: translateX(-50%); letter-spacing: 0.3em; color: #3a332a; font-weight: 700; }
  .needle {
    position: absolute; left: calc(50% - 1px); bottom: 12px; width: 2px; height: 86px;
    background: #26221c; transform-origin: 50% 100%;
  }
  .hub {
    position: absolute; left: calc(50% - 7px); bottom: 6px; width: 14px; height: 14px;
    border-radius: 50%; background: radial-gradient(circle at 35% 30%, #555, #161616);
  }
</style>
