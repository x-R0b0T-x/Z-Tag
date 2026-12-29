import { ALL_DISCOGS_GENRES, POPULAR_GENRES, PRIMARY_DISCOGS_GENRES } from './genres';

const HISTORY_STORAGE_KEY = 'ztag-history';
const SUPPORTED_FIELDS = new Set(['genre', 'artist', 'album artist', 'label']);

export type FieldHistory = Record<string, string[]>;

function normalizeSearch(s: string): string {
  return s
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .trim();
}

const POPULAR_SET = new Set(POPULAR_GENRES.map((g) => normalizeSearch(g)));

export function getHistory(): FieldHistory {
  try {
    const raw = localStorage.getItem(HISTORY_STORAGE_KEY);
    if (!raw) return {};
    const parsed = JSON.parse(raw);
    return typeof parsed === 'object' && parsed !== null ? parsed : {};
  } catch {
    return {};
  }
}

export function setHistory(history: FieldHistory): void {
  try {
    localStorage.setItem(HISTORY_STORAGE_KEY, JSON.stringify(history));
  } catch {
    // ignore storage quota errors
  }
}

export function recordHistory(tags: { key: string; value: string; is_different: boolean }[]): void {
  const hist = getHistory();
  let changed = false;

  for (const tag of tags) {
    const field = tag.key.trim().toLowerCase();
    if (!SUPPORTED_FIELDS.has(field) || tag.is_different) continue;
    const val = tag.value.trim();
    if (!val || val === '<different>' || val === '<différent>') continue;

    const existing = hist[field] ?? [];
    if (!existing.some((x) => x.toLowerCase() === val.toLowerCase())) {
      hist[field] = [val, ...existing].slice(0, 80);
      changed = true;
    }
  }

  if (changed) {
    setHistory(hist);
  }
}

function getSuggestions(fieldKey: string, query: string): string[] {
  const field = fieldKey.trim().toLowerCase();
  const hist = getHistory()[field] ?? [];
  const qNorm = normalizeSearch(query);

  // Empty query on Genre shows user history + top popular genres (up to 25).
  if (!qNorm) {
    const base =
      field === 'genre'
        ? [...hist, ...POPULAR_GENRES, ...PRIMARY_DISCOGS_GENRES]
        : hist;
    const seen = new Set<string>();
    const out: string[] = [];
    for (const item of base) {
      const k = normalizeSearch(item);
      if (!seen.has(k)) {
        seen.add(k);
        out.push(item);
      }
      if (out.length >= 25) break;
    }
    return out;
  }

  // Non-empty query scans ALL ~750+ styles BEFORE ranking and slicing.
  const histSet = new Set(hist.map((h) => normalizeSearch(h)));
  const pool = field === 'genre' ? [...hist, ...ALL_DISCOGS_GENRES] : hist;

  const seen = new Set<string>();
  const scored: { item: string; score: number }[] = [];

  for (const item of pool) {
    const norm = normalizeSearch(item);
    if (seen.has(norm) || norm === qNorm) continue;
    seen.add(norm);

    if (!norm.includes(qNorm)) continue;

    const isHist = histSet.has(norm);
    const isPop = POPULAR_SET.has(norm);
    let score = 0;

    if (norm.startsWith(qNorm)) {
      score = 100 + (isHist ? 30 : 0) + (isPop ? 20 : 0);
    } else if (
      norm.includes(' ' + qNorm) ||
      norm.includes('-' + qNorm) ||
      norm.includes('/' + qNorm)
    ) {
      score = 60 + (isHist ? 20 : 0) + (isPop ? 15 : 0);
    } else {
      score = 20 + (isHist ? 10 : 0) + (isPop ? 5 : 0);
    }

    scored.push({ item, score });
  }

  scored.sort((a, b) => b.score - a.score || a.item.localeCompare(b.item));
  return scored.slice(0, 60).map((x) => x.item);
}

/**
 * Safely renders `text` into `container`, wrapping the first accent-insensitive
 * match of `query` inside `<mark class="ac-match">…</mark>`.
 */
function renderHighlighted(container: HTMLElement, text: string, query: string): void {
  const qNorm = normalizeSearch(query);
  if (!qNorm) {
    container.textContent = text;
    return;
  }

  // Build normalized string alongside original character span indices.
  let norm = '';
  const origStart: number[] = [];
  const origEnd: number[] = [];

  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    const chNorm = ch
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '')
      .toLowerCase();
    for (let j = 0; j < chNorm.length; j++) {
      norm += chNorm[j];
      origStart.push(i);
      origEnd.push(i + 1);
    }
  }

  const matchIdx = norm.indexOf(qNorm);
  if (matchIdx < 0) {
    container.textContent = text;
    return;
  }

  const start = origStart[matchIdx];
  const end = origEnd[matchIdx + qNorm.length - 1];

  if (start > 0) {
    container.appendChild(document.createTextNode(text.slice(0, start)));
  }
  const mark = document.createElement('mark');
  mark.className = 'ac-match';
  mark.textContent = text.slice(start, end);
  container.appendChild(mark);
  if (end < text.length) {
    container.appendChild(document.createTextNode(text.slice(end)));
  }
}

let activePopup: HTMLElement | null = null;

function closeActivePopup(): void {
  if (activePopup) {
    activePopup.remove();
    activePopup = null;
  }
}

export function attachAutocomplete(
  input: HTMLInputElement,
  fieldKey: string,
  scrollContainer: HTMLElement,
  onSelect: (val: string) => void
): void {
  const lower = fieldKey.trim().toLowerCase();
  if (!SUPPORTED_FIELDS.has(lower)) return;

  let items: string[] = [];
  let activeIndex = -1;
  let popup: HTMLElement | null = null;

  const removePopup = () => {
    if (popup) {
      popup.remove();
      if (activePopup === popup) activePopup = null;
      popup = null;
    }
    activeIndex = -1;
  };

  const renderPopup = () => {
    items = getSuggestions(fieldKey, input.value);
    if (items.length === 0) {
      removePopup();
      return;
    }

    if (!popup) {
      closeActivePopup();
      popup = document.createElement('div');
      popup.className = 'ac-popup';
      document.body.appendChild(popup);
      activePopup = popup;
    }

    popup.innerHTML = '';
    items.forEach((val, idx) => {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'ac-item' + (idx === activeIndex ? ' active' : '');
      renderHighlighted(btn, val, input.value);
      btn.addEventListener('mousedown', (e) => {
        e.preventDefault();
        input.value = val;
        onSelect(val);
        removePopup();
      });
      popup!.appendChild(btn);
    });

    const activeBtn = popup.querySelector<HTMLElement>('.ac-item.active');
    if (activeBtn) activeBtn.scrollIntoView({ block: 'nearest' });

    const ir = input.getBoundingClientRect();
    const sr = scrollContainer.getBoundingClientRect();
    const relTop = ir.top - sr.top;
    const flipUp = relTop > sr.height * 0.55;

    popup.style.width = `${Math.max(220, ir.width)}px`;
    popup.style.left = `${ir.left}px`;
    if (flipUp) {
      popup.style.top = 'auto';
      popup.style.bottom = `${window.innerHeight - ir.top + 4}px`;
    } else {
      popup.style.bottom = 'auto';
      popup.style.top = `${ir.bottom + 4}px`;
    }
  };

  input.addEventListener('focus', () => renderPopup());
  input.addEventListener('input', () => {
    activeIndex = -1;
    renderPopup();
  });
  input.addEventListener('blur', () => {
    window.setTimeout(removePopup, 120);
  });
  input.addEventListener('keydown', (e) => {
    if (!popup || items.length === 0) return;
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      activeIndex = (activeIndex + 1) % items.length;
      renderPopup();
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      activeIndex = (activeIndex - 1 + items.length) % items.length;
      renderPopup();
    } else if (e.key === 'Tab') {
      e.preventDefault();
      e.stopPropagation();
      const chosen = items[activeIndex >= 0 ? activeIndex : 0];
      input.value = chosen;
      onSelect(chosen);
      removePopup();
    } else if (e.key === 'Enter' && activeIndex >= 0) {
      e.preventDefault();
      e.stopPropagation();
      const chosen = items[activeIndex];
      input.value = chosen;
      onSelect(chosen);
      removePopup();
    } else if (e.key === 'Escape') {
      e.stopPropagation();
      removePopup();
    }
  });

  scrollContainer.addEventListener('scroll', removePopup, { passive: true });
}
