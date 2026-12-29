import { invoke } from '@tauri-apps/api/core';
import { getSavedLang, TRANSLATIONS } from './i18n';
import { ztagLogoSvg } from './logo';

interface CoverSearchResult {
  id: string;
  source: string;
  artist: string;
  album: string;
  year: string;
  preview_url: string;
  full_url: string;
  local_path: string | null;
  width: number;
  height: number;
  format: string;
}

const lang = getSavedLang();
const t = TRANSLATIONS[lang];

const byId = <T extends HTMLElement = HTMLElement>(id: string) =>
  document.getElementById(id) as T;

byId('cs-brand-icon').innerHTML = ztagLogoSvg('cs');
byId('cs-title').textContent = t.csTitle;
byId('cs-auto-label').textContent = t.csAuto;
byId('cs-upscale-label').textContent = t.csUpscaleSmall;
byId('cs-back').textContent = t.csBack;
byId('cs-go').textContent = t.search;
byId<HTMLInputElement>('cs-artist').placeholder = lang === 'fr' ? 'Artiste' : 'Artist';
byId<HTMLInputElement>('cs-album').placeholder = 'Album';
byId('cs-empty').textContent = lang === 'fr' ? 'Aucune pochette trouvée' : 'No covers found';

const params = new URLSearchParams(window.location.search);
const artistInput = byId<HTMLInputElement>('cs-artist');
const albumInput = byId<HTMLInputElement>('cs-album');
const initialFolder = params.get('folder') || '';
const initialCatalog = params.get('catalog') || '';
const initialUpc = params.get('upc') || '';
artistInput.value = params.get('artist') || '';
albumInput.value = params.get('album') || '';

let busy = false;
let busyBarCount = 0;

function setCsBusy(delta: 1 | -1): void {
  busyBarCount = Math.max(0, busyBarCount + delta);
  const bar = byId('cs-busy-bar');
  bar.classList.toggle('active', busyBarCount > 0);
  document.body.style.cursor = busyBarCount > 0 ? 'progress' : '';
}

byId('cs-back').addEventListener('click', () => {
  invoke('close_cover_search_window');
});

window.addEventListener('keydown', (e) => {
  if (e.key === 'Escape') {
    invoke('close_cover_search_window');
  }
});

function updateDimBadge(el: HTMLElement, w: number, h: number, fmt: string): void {
  const isPng = fmt.toUpperCase() === 'PNG';
  const isSmall = w > 0 && Math.max(w, h) < 700;
  el.className = `cs-fmt ${isSmall ? 'cs-fmt-small' : isPng ? 'cs-fmt-png' : 'cs-fmt-jpg'}`;
  el.textContent = w > 0 && h > 0 ? `${w}×${h} ${fmt}` : fmt;
}

async function runSearch(): Promise<void> {
  const artist = artistInput.value.trim();
  const album = albumInput.value.trim();
  if (!artist && !album && !initialFolder) return;

  const grid = byId('cs-grid');
  const empty = byId('cs-empty');
  const overlay = byId('cs-overlay');
  const overlayText = byId('cs-overlay-text');

  grid.innerHTML = '';
  empty.classList.add('hidden');
  overlayText.textContent = lang === 'fr' ? 'Recherche des pochettes…' : 'Searching covers…';
  overlay.classList.remove('hidden');
  setCsBusy(1);

  try {
    const results = await invoke<CoverSearchResult[]>('search_covers', {
      artist,
      album,
      folder: initialFolder,
      catalog: initialCatalog,
      upc: initialUpc,
    });
    overlay.classList.add('hidden');

    if (results.length === 0) {
      empty.classList.remove('hidden');
      return;
    }

    for (const item of results) {
      const card = document.createElement('button');
      card.type = 'button';
      card.className = 'cs-card';
      if (item.local_path) {
        card.classList.add('cs-card-local');
      }

      const imgWrap = document.createElement('div');
      imgWrap.className = 'cs-img-wrap';

      const img = document.createElement('img');
      img.src = item.preview_url;
      img.alt = `${item.artist} - ${item.album}`;
      img.loading = 'eager';
      img.onerror = () => card.remove();
      imgWrap.appendChild(img);

      const meta = document.createElement('div');
      meta.className = 'cs-meta';

      const top = document.createElement('div');
      top.className = 'cs-meta-top';

      const srcBadge = document.createElement('span');
      srcBadge.className = item.local_path ? 'cs-source cs-src-local' : 'cs-source';
      srcBadge.textContent = item.local_path ? t.localFolderSource : item.source;

      const fmtBadge = document.createElement('span');
      updateDimBadge(fmtBadge, item.width, item.height, item.format);

      if (item.width === 0 || item.height === 0) {
        img.addEventListener('load', () => {
          if (img.naturalWidth > 0 && img.naturalHeight > 0) {
            updateDimBadge(fmtBadge, img.naturalWidth, img.naturalHeight, item.format);
          }
        });
      }

      top.appendChild(srcBadge);
      top.appendChild(fmtBadge);

      const title = document.createElement('div');
      title.className = 'cs-album-title';
      title.textContent = item.album || item.artist;
      title.title = [item.artist, item.album].filter(Boolean).join(' — ');

      const sub = document.createElement('div');
      sub.className = 'cs-album-sub';
      sub.textContent = [item.artist, item.year].filter(Boolean).join(' · ');

      meta.appendChild(top);
      meta.appendChild(title);
      if (sub.textContent) meta.appendChild(sub);

      card.appendChild(imgWrap);
      card.appendChild(meta);

      card.addEventListener('click', () => pickCover(item));
      grid.appendChild(card);
    }
  } catch (err) {
    overlayText.textContent = String(err);
    window.setTimeout(() => overlay.classList.add('hidden'), 2200);
  } finally {
    setCsBusy(-1);
  }
}

async function pickCover(item: CoverSearchResult): Promise<void> {
  if (busy) return;
  busy = true;
  setCsBusy(1);
  const autoPngMax1400 = byId<HTMLInputElement>('cs-auto-convert').checked;
  const upscaleSmall = byId<HTMLInputElement>('cs-upscale-small').checked;
  const overlay = byId('cs-overlay');
  const overlayText = byId('cs-overlay-text');
  overlayText.textContent = upscaleSmall
    ? t.csUpscaling
    : autoPngMax1400
      ? t.csOptimizing
      : t.csDownloading;
  overlay.classList.remove('hidden');

  try {
    const processed = await invoke('download_and_optimize_cover', {
      url: item.full_url,
      localPath: item.local_path,
      autoPngMax1400,
      upscaleSmall,
    });
    await invoke('apply_picked_cover_from_search', { cover: processed });
  } catch (err) {
    overlayText.textContent = String(err);
    window.setTimeout(() => {
      overlay.classList.add('hidden');
      busy = false;
    }, 2400);
  } finally {
    setCsBusy(-1);
  }
}

byId('cs-search-form').addEventListener('submit', (e) => {
  e.preventDefault();
  runSearch();
});

runSearch();
