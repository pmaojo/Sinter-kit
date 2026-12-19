<script lang="ts">
  import Knob from './lib/Knob.svelte';
  import Vu from './lib/Vu.svelte';
  import { galleryImages, repo, yamlExample } from './lib/data';
  import { lang, setLang, t, type Lang } from './lib/i18n';

  let cutoff = $state(0.68);
  const langs: Lang[] = ['es', 'en'];
</script>

<main>
  <header>
    <strong>SINTER KIT</strong>
    <nav>
      <a href="#areas">{$t.nav.sdk}</a>
      <a href="#gallery">{$t.nav.components}</a>
      <a href="#declare">{$t.nav.declare}</a>
      <a href={repo}>{$t.nav.github}</a>
      <span class="lang-switch" role="group" aria-label="Language / Idioma">
        {#each langs as code}
          <button class:active={$lang === code} onclick={() => setLang(code)}>
            {code.toUpperCase()}
          </button>
        {/each}
      </span>
    </nav>
  </header>

  <div class="hero">
    <div>
      <p class="eyebrow">{$t.eyebrow}</p>
      <h1>{$t.headline}</h1>
      <p class="lede">{$t.lede}</p>
      <div class="cta">
        <a class="btn" href={repo}>{$t.ctaGithub}</a>
        <a class="btn ghost" href="{repo}/blob/main/docs/getting-started.md">{$t.ctaStart}</a>
      </div>
    </div>
    <div class="panel" aria-label={$t.demoLabel}>
      <Vu level={cutoff} />
      <Knob label={$t.knobLabel} hint={$t.knobHint} bind:value={cutoff} />
    </div>
  </div>

  <section id="areas">
    <h2>{$t.areasTitle}</h2>
    <div class="areas">
      {#each $t.areas as area}
        <article class="card"><h3>{area.name}</h3><p>{area.text}</p></article>
      {/each}
    </div>
    <p class="note">{$t.areasNote}</p>
  </section>

  <section id="gallery">
    <h2>{$t.galleryTitle}</h2>
    <div class="gallery">
      {#each $t.gallery as item, i}
        <figure>
          <img src={galleryImages[i]} alt={item.title} loading="lazy" />
          <figcaption><strong>{item.title}</strong><span>{item.text}</span></figcaption>
        </figure>
      {/each}
    </div>
  </section>

  <section id="declare">
    <h2>{$t.declareTitle}</h2>
    <div class="split">
      <div>
        <p class="note">{$t.declareNote1}</p>
        <p class="note">{$t.declareNote2}</p>
      </div>
      <pre>{yamlExample}</pre>
    </div>
  </section>

  <footer>
    <p>{$t.footer} <a href={repo}>github.com/pmaojo/Sinter-kit</a></p>
  </footer>
</main>

<style>
  .lang-switch { display: inline-flex; border: 1px solid var(--line); border-radius: 6px; overflow: hidden; }
  .lang-switch button {
    background: transparent; color: var(--muted); border: 0; padding: 0.3rem 0.6rem;
    font: inherit; font-size: 0.8rem; letter-spacing: 0.1em; cursor: pointer;
  }
  .lang-switch button.active { background: var(--accent); color: #1c120a; font-weight: 700; }
</style>
