# Logo, icons, install and link previews

Every site we own ships the same set of identity files, built the same way.
The look stays each brand's own. The reference implementation is O4VE:
`brand/` and `apps/site/scripts/brand-assets.mjs` in urmzd/o4ve (PR #18).

## One source folder

Keep the sources in `brand/` at the repository root. Generate every other
copy from it with one command (`pnpm brand`). Never edit a generated file.

| Source | Job |
|---|---|
| `logo.svg` | The wordmark, as filled outlines |
| `icon.svg` | The favicon cut, drawn for 16 and 32 px |
| `app-icon.svg` | The app icon on a rounded tile, for `any` icons |
| `app-icon-maskable.svg` | The app icon full bleed, for Apple and `maskable` |
| `social.html` | The 1200 × 630 link preview template |

If the logo is drawn by a script (O4VE uses `marks.py`), keep the script in
`brand/` beside its output.

## Files to ship

| File | Size | From |
|---|---|---|
| `favicon.ico` | 16, 32 and 48 px in one file | `icon.svg` |
| `icon.svg` | Scalable | `icon.svg`, copied |
| `apple-icon.png` (`apple-touch-icon`) | 180 px | `app-icon-maskable.svg` |
| `icons/icon-192.png`, `icon-512.png` | 192, 512 px, purpose `any` | `app-icon.svg` |
| `icons/icon-maskable-192.png`, `-512.png` | 192, 512 px, purpose `maskable` | `app-icon-maskable.svg` |
| `manifest.webmanifest` | | Site facts and the icons above |
| `sw.js` | | Hand-written, small |
| `opengraph-image.png`, `twitter-image.png` | 1200 × 630 | `social.html` |

In Next.js, put `favicon.ico`, `icon.svg`, `apple-icon.png`, the preview
images and `manifest.ts` in `app/`. Next writes the tags. In Astro or plain
HTML, write the same tags in the shared head.

## Drawing rules

- **Outline the wordmark.** Draw each letter as a centerline, give it one
  stroke weight, then convert it to filled paths. Outlines render the same in
  every browser and rasterizer.
- **Size the weight for the smallest use.** A stroke must be at least 1 CSS
  pixel where the logo is smallest, usually the masthead. Check it on a
  1x screen, not only 2x.
- **Cut terminals flat.** Square ends sit on the cap and base lines. Round
  forms and sharp points overshoot them by about 2% of the cap height. Clip
  mitre spikes.
- **Draw the favicon separately.** Use a heavier stroke than the logo and drop
  detail. Put the outer edge and any gap on whole pixels at 16 px. Look at it
  at 16 and 32 px, enlarged without smoothing.
- **Keep Apple and maskable icons full bleed.** Square, opaque, no baked
  corners: iOS and Android cut their own shape. Keep the mark inside the
  central circle of 80% diameter. Never reuse the `any` icon as `maskable`.
- **Use one mark.** One wordmark and one icon geometry. Delete unused variants.

## Manifest

Give `id`, `name`, `short_name`, `description`, `lang`, `start_url`, `scope`,
`display: "standalone"`, `background_color` and `theme_color`, and the four
PNG icons. Take the name, description and colors from the site's facts file,
the same one the pages use. Also set `theme-color` and the Apple web app title
in the head. Add screenshots or shortcuts only for an app people use daily.

## Service worker

Keep it small and safe to deploy:

1. Precache the home page and the main sections.
2. Serve pages and data network first, so a release shows at once. Save each
   good response. Fall back to the saved copy.
3. Serve content-hashed build files cache first.
4. Skip other origins, non-GET requests and `Range` requests (video).
5. When a page that was never saved fails offline, return a short branded
   notice with a link home.
6. After registration, have the page send the addresses it already loaded, so
   the first visit is complete offline.
7. Register only in production builds. Name the cache with a version, and
   delete other caches on activate.

## Link preview

- Design a card. Do not capture the live page: captures go stale and clip.
- Build it from an HTML template with the site's real fonts and art, filled
  from the site's facts file. Capture it with headless Chrome at 1200 × 630.
- Show the key art, the tagline and the wordmark on the brand surface. Keep
  the key art in the middle 630 px, because some apps crop to a square.
- Give it alt text, and set both `og:image` and `twitter:image`.

## Deploy caching

Only content-hashed files may be immutable. Files a browser asks for by a
fixed name must revalidate: the manifest, `sw.js`, every icon and the preview
images. Otherwise a new icon stays hidden for as long as the old cache lives.

## Verification

1. Assert in the built-output tests: icon, apple and manifest tags on every
   page, `theme-color`, the ICO frame sizes, PNG sizes in the manifest, and
   `sw.js` present.
2. Look at the favicon at 16 and 32 px, and the app icon under the iOS and
   circle masks with the safe zone drawn.
3. Test offline by stopping the local server. DevTools offline mode does not
   cover the service worker's own requests.
4. Look at the masthead before and after, at phone and desktop widths.
5. Name what was not seen, for example a real device install or a live unfurl.
