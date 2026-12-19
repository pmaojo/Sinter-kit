# Sinter Kit landing page

Vite + Svelte 5 + TypeScript. No CSS framework; the styling echoes the
SDK's `classic_synth` theme. Images in `public/img/` are copies of the
demo renders in `../demo/` — re-copy them when the demos change.

## Run locally

```sh
cd site
npm install
npm run dev     # local dev server
npm run build   # production build into dist/
npm run check   # svelte-check + TypeScript
```

## Deploy on Vercel

1. In Vercel, **Add New → Project** and import the GitHub repo
   `pmaojo/Sinter-kit`.
2. Set **Root Directory** to `site`.
3. Framework preset: **Vite** (auto-detected; `vercel.json` in this
   folder already pins build command `npm run build` and output `dist`).
4. No environment variables are needed. Deploy.

Every push to the production branch then redeploys the site; pull
requests get preview deployments.

The `hreflang` alternates in `index.html` point at `sinter-kit.vercel.app`; update them if the production domain differs. Language: Spanish by default, English when the browser prefers it, `?lang=es|en` or the ES/EN selector overrides and persists.
