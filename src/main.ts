import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { open, save } from '@tauri-apps/plugin-dialog';
import { attachAutocomplete, getHistory, recordHistory, setHistory } from './autocomplete';
import { getSavedLang, saveLang, translateTagKey, TRANSLATIONS, type Lang } from './i18n';
import { ztagLogoSvg } from './logo';

interface TagField {
  key: string;
  value: string;
  is_different: boolean;
  is_standard: boolean;
}

interface AudioFileSummary {
  path: string;
  file_name: string;
  extension: string;
  artist: string;
  title: string;
  album: string;
  track: string;
  disc: string;
  duration_secs: number;
  bitrate_kbps: number;
  sample_rate_hz: number;
  bit_depth: number;
  channels: number;
  tag_type: string;
}

interface CoverInfo {
  width: number;
  height: number;
  size_bytes: number;
  mime: string;
  format_label: string;
  pic_type_label: string;
  data_base64: string;
}

interface ProcessedCover {
  data_base64: string;
  width: number;
  height: number;
  size_bytes: number;
  mime: string;
  format_label: string;
  orig_width: number;
  orig_height: number;
  orig_size_bytes: number;
  orig_format_label: string;
  was_converted: boolean;
}

interface SessionData {
  files: AudioFileSummary[];
  tags: TagField[];
  cover: CoverInfo | null;
  errors: string[];
}

interface RenamePreviewItem {
  old_path: string;
  old_name: string;
  new_path: string;
  new_name: string;
  changed: boolean;
  conflict: string | null;
}

interface ExplorerIntegrationStatus {
  classic_menu_installed: boolean;
  infotip_installed: boolean;
  win11_sparse_msix_installed: boolean;
  dll_present: boolean;
  manifest_present: boolean;
  app_dir: string;
  message: string;
}

const appWindow = getCurrentWindow();

let lang: Lang = getSavedLang();
let files: AudioFileSummary[] = [];
let tags: TagField[] = [];
let removedKeys: Set<string> = new Set();
let perFileTracks: Record<string, string> = {};
let perFileDiscs: Record<string, string> = {};
let cover: CoverInfo | null = null;
let coverAction: 'keep' | 'remove' | 'replace' = 'keep';
let lastRenamePreview: RenamePreviewItem[] = [];
let toastTimer: number | null = null;
let busyCount = 0;

async function withBusy<T>(fn: () => Promise<T>): Promise<T> {
  busyCount++;
  const bar = document.getElementById('busy-bar');
  if (bar) bar.classList.add('active');
  document.body.style.cursor = 'progress';
  try {
    return await fn();
  } finally {
    busyCount = Math.max(0, busyCount - 1);
    if (busyCount === 0) {
      if (bar) bar.classList.remove('active');
      document.body.style.cursor = '';
    }
  }
}

function formatBytes(bytes: number): string {
  if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
  if (bytes >= 1024) return `${Math.round(bytes / 1024)} KB`;
  return `${bytes} B`;
}

function showToast(message: string, isError = false): void {
  const el = document.getElementById('toast')!;
  el.textContent = message;
  el.classList.toggle('error', isError);
  el.classList.remove('hidden');
  if (toastTimer) window.clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => el.classList.add('hidden'), 3200);
}

function el<T extends HTMLElement = HTMLElement>(id: string): T {
  return document.getElementById(id) as T;
}

function applyLanguage(): void {
  const t = TRANSLATIONS[lang];
  el('btn-lang').textContent = lang.toUpperCase();
  el('win-title').textContent = files.length > 1 ? t.titleMulti : t.titleSingle;
  el('empty-title').textContent = t.emptyTitle;
  el('btn-empty-files').textContent = t.openFiles;
  el('btn-empty-folder').textContent = t.openFolder;
  el('btn-add-tag').textContent = t.addTag;
  el('btn-clear-all').textContent = t.clearAll;
  el('art-heading').textContent = t.albumArt;
  el('lbl-search').textContent = t.search;
  el('btn-add-cover').textContent = t.addFromFile;
  el('btn-optimize-cover').textContent = t.optimizeBtn;
  el('btn-upscale-cover').textContent = t.upscaleBtn;
  el('lbl-rename').textContent = t.rename;
  el('btn-cancel').textContent = t.cancel;
  el('btn-ok').textContent = t.ok;
  el('lbl-modal-add-title').textContent = t.modalAddTitle;
  el('lbl-tag-name').textContent = t.tagName;
  el('lbl-tag-val').textContent = t.tagValue;
  el('lbl-add-cancel').textContent = t.cancel;
  el('btn-confirm-add-tag').textContent = t.add;
  el('lbl-modal-rename-title').textContent = t.modalRenameTitle;
  el('lbl-pattern').textContent = t.pattern;
  el('lbl-col-current').textContent = t.colCurrent;
  el('lbl-col-new').textContent = t.colNew;
  el('btn-autonum-tracks').textContent = t.autoNumTracks;
  el('lbl-disc-helper').textContent = t.discLabel;
  el('btn-apply-disc').textContent = t.setAll;
  el('lbl-rename-cancel').textContent = t.cancel;
  el('btn-confirm-rename').textContent = t.applyRename;
  el('lbl-modal-settings-title').textContent = t.modalSettingsTitle;
  el('btn-install-ext').textContent = t.install;
  el('btn-uninstall-ext').textContent = t.uninstall;
  el('lbl-prefs-heading').textContent = t.preferencesHeading;
  el('lbl-save-cover-folder').textContent = t.saveCoverToFolder;
  el('btn-export-settings').textContent = t.exportSettings;
  el('btn-import-settings').textContent = t.importSettings;
  el('btn-preset-titlecase').textContent = t.presetTitleCase;
  el('btn-open-files').title = t.openFilesTip;
  el('btn-open-folder').title = t.openFolderTip;
  el('btn-settings').title = t.settingsTip;
  renderTags();
  renderCover();
}

function applySession(session: SessionData): void {
  files = session.files;
  tags = session.tags;
  removedKeys = new Set();
  perFileTracks = {};
  perFileDiscs = {};
  cover = session.cover;
  coverAction = 'keep';

  const hasFiles = files.length > 0;
  el('empty-state').classList.toggle('hidden', hasFiles);
  el('editor-state').classList.toggle('hidden', !hasFiles);
  el('btn-rename').classList.toggle('hidden', !hasFiles);
  applyLanguage();
  renderTags();
  renderCover();

  if (session.errors.length > 0) {
    showToast(session.errors[0], true);
  }
}

function renderTags(): void {
  const t = TRANSLATIONS[lang];
  const list = el('tag-list');
  list.innerHTML = '';
  tags.forEach((tag, idx) => {
    const keyLower = tag.key.trim().toLowerCase();
    const isMultiline = keyLower === 'comment' || keyLower === 'lyrics' || tag.value.includes('\n');

    const row = document.createElement('div');
    row.className = 'tag-row' + (isMultiline ? ' tag-row-multi' : '');

    const displayKey = translateTagKey(tag.key, lang);
    const label = document.createElement('div');
    label.className = 'tag-key';
    label.textContent = displayKey;
    label.title = displayKey;

    const showDiff = tag.is_different && tag.value === '<different>';
    let fieldEl: HTMLInputElement | HTMLTextAreaElement;

    if (isMultiline) {
      const ta = document.createElement('textarea');
      ta.rows = 2;
      ta.className = 'fluent-input fluent-textarea' + (showDiff ? ' is-diff' : '');
      ta.value = showDiff ? t.differentLabel : tag.value;
      fieldEl = ta;
    } else {
      const inp = document.createElement('input');
      inp.type = 'text';
      inp.className = 'fluent-input' + (showDiff ? ' is-diff' : '');
      inp.value = showDiff ? t.differentLabel : tag.value;
      fieldEl = inp;
      attachAutocomplete(inp, tag.key, list, (chosen) => {
        tags[idx].value = chosen;
        tags[idx].is_different = false;
        inp.classList.remove('is-diff');
      });
    }

    fieldEl.addEventListener('input', () => {
      if (fieldEl.value === t.differentLabel || fieldEl.value === '<different>') {
        tags[idx].value = '<different>';
        tags[idx].is_different = true;
        fieldEl.classList.add('is-diff');
      } else {
        tags[idx].value = fieldEl.value;
        tags[idx].is_different = false;
        fieldEl.classList.remove('is-diff');
      }
    });

    const del = document.createElement('button');
    del.type = 'button';
    del.className = 'del-btn';
    del.textContent = '×';
    del.addEventListener('click', () => {
      removedKeys.add(tag.key);
      tags.splice(idx, 1);
      renderTags();
    });

    row.appendChild(label);
    row.appendChild(fieldEl);
    row.appendChild(del);
    list.appendChild(row);
  });
}

function renderCover(): void {
  const t = TRANSLATIONS[lang];
  const img = el<HTMLImageElement>('cover-img');
  const placeholder = el('cover-placeholder');
  const removeBtn = el('btn-remove-cover');
  const exportBtn = el('btn-export-cover');
  const optBtn = el('btn-optimize-cover');
  const upscaleBtn = el('btn-upscale-cover');

  if (!cover || coverAction === 'remove') {
    img.classList.add('hidden');
    placeholder.classList.remove('hidden');
    el('cover-dims').textContent = t.noCover;
    el('cover-info').textContent = '';
    el('cover-type').textContent = '';
    removeBtn.classList.add('hidden');
    exportBtn.classList.add('hidden');
    optBtn.classList.add('hidden');
    upscaleBtn.classList.add('hidden');
    return;
  }

  img.src = `data:${cover.mime};base64,${cover.data_base64}`;
  img.classList.remove('hidden');
  placeholder.classList.add('hidden');
  el('cover-dims').textContent =
    cover.width > 0 && cover.height > 0 ? `${cover.width} × ${cover.height} pixels` : cover.format_label;
  el('cover-info').textContent = `${formatBytes(cover.size_bytes)} · ${cover.format_label}`;
  el('cover-type').textContent = t.embeddedIn(files.length);
  removeBtn.classList.remove('hidden');
  exportBtn.classList.remove('hidden');

  const maxDim = Math.max(cover.width, cover.height);
  const needsOpt = cover.format_label !== 'PNG' || maxDim > 1400 || cover.size_bytes > 170 * 1024;
  const canUpscale = cover.width > 0 && maxDim < 1200;
  optBtn.classList.toggle('hidden', !needsOpt);
  upscaleBtn.classList.toggle('hidden', !canUpscale);
}

function findTagValue(keyName: string): string {
  const found = tags.find((t) => t.key.toLowerCase() === keyName.toLowerCase());
  if (!found || found.value === '<different>') return '';
  return found.value.trim();
}

async function openAudioFiles(): Promise<void> {
  const selected = await open({
    multiple: true,
    filters: [
      {
        name: 'Audio',
        extensions: [
          'flac', 'mp3', 'wav', 'aiff', 'aif', 'aifc', 'm4a', 'mp4', 'm4b', 'aac', 'alac',
          'ogg', 'oga', 'opus', 'spx', 'ape', 'wv', 'mpc', 'dsf', 'tta', 'mka', 'wma', 'asf', 'webm',
        ],
      },
    ],
  });
  if (!selected) return;
  const list = Array.isArray(selected) ? selected : [selected];
  const session = await withBusy(() => invoke<SessionData>('load_paths', { paths: list }));
  applySession(session);
}

async function openAudioFolder(): Promise<void> {
  const selected = await open({ directory: true, multiple: false });
  if (!selected || typeof selected !== 'string') return;
  const session = await withBusy(() => invoke<SessionData>('load_paths', { paths: [selected] }));
  applySession(session);
}

async function saveAll(): Promise<void> {
  if (files.length === 0) return;
  const okBtn = el<HTMLButtonElement>('btn-ok');
  okBtn.disabled = true;
  const payload = {
    paths: files.map((f) => f.path),
    tags: tags.map((tag) => ({
      key: tag.key,
      value: tag.is_different ? '<different>' : tag.value,
      preserve_if_different: tag.is_different,
    })),
    removed_keys: Array.from(removedKeys),
    cover_action:
      coverAction === 'remove'
        ? { mode: 'remove' }
        : coverAction === 'replace' && cover
          ? { mode: 'replace', data_base64: cover.data_base64, mime: cover.mime }
          : { mode: 'keep' },
    per_file_tracks: perFileTracks,
    per_file_discs: perFileDiscs,
    save_cover_to_folder: localStorage.getItem('ztag-save-cover-folder') === '1',
  };

  try {
    const res = await withBusy(() =>
      invoke<{ saved_count: number; errors: string[] }>('save_tags', { payload })
    );
    if (res.errors.length > 0) {
      okBtn.disabled = false;
      showToast(res.errors[0], true);
    } else {
      recordHistory(tags);
      await appWindow.close();
    }
  } catch (err) {
    okBtn.disabled = false;
    showToast(String(err), true);
  }
}

async function pickCoverFromFile(): Promise<void> {
  const selected = await open({
    multiple: false,
    filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'webp', 'bmp', 'gif'] }],
  });
  if (!selected || typeof selected !== 'string') return;
  try {
    const processed = await withBusy(() =>
      invoke<ProcessedCover>('load_cover_from_file', {
        path: selected,
        autoConvertPng1400: true,
      })
    );
    cover = {
      width: processed.width,
      height: processed.height,
      size_bytes: processed.size_bytes,
      mime: processed.mime,
      format_label: processed.format_label,
      pic_type_label: 'Front Album Cover',
      data_base64: processed.data_base64,
    };
    coverAction = 'replace';
    renderCover();
    showToast(TRANSLATIONS[lang].coverApplied(processed.width, processed.height, formatBytes(processed.size_bytes)));
  } catch (err) {
    showToast(String(err), true);
  }
}

async function openRenameModal(): Promise<void> {
  el('modal-rename').classList.remove('hidden');
  await refreshRenamePreview();
}

async function refreshRenamePreview(): Promise<void> {
  const pattern = el<HTMLInputElement>('input-rename-pattern').value;
  const globalArtist = findTagValue('Artist');
  const globalAlbum = findTagValue('Album');
  const globalYear = findTagValue('Year');
  const globalDisc = findTagValue('Disc');

  const inputs = files.map((f) => ({
    path: f.path,
    artist: globalArtist || f.artist,
    title: f.title,
    album: globalAlbum || f.album,
    track: perFileTracks[f.path] ?? f.track,
    disc: perFileDiscs[f.path] ?? (globalDisc || f.disc),
    year: globalYear,
  }));

  lastRenamePreview = await invoke<RenamePreviewItem[]>('preview_rename_cmd', { files: inputs, pattern });
  const tbody = el('rename-tbody');
  tbody.innerHTML = '';
  for (const item of lastRenamePreview) {
    const tr = document.createElement('tr');
    const tdOld = document.createElement('td');
    tdOld.className = 'rename-old';
    tdOld.textContent = item.old_name;

    const tdArr = document.createElement('td');
    tdArr.className = 'rename-arrow';
    tdArr.textContent = '→';

    const tdNew = document.createElement('td');
    tdNew.className = item.conflict ? 'rename-conflict' : 'rename-new';
    tdNew.textContent = item.conflict ? `${item.new_name} (${item.conflict})` : item.new_name;

    tr.appendChild(tdOld);
    tr.appendChild(tdArr);
    tr.appendChild(tdNew);
    tbody.appendChild(tr);
  }
}

async function openSettingsModal(): Promise<void> {
  el('modal-settings').classList.remove('hidden');
  await refreshExplorerStatus();
}

async function refreshExplorerStatus(): Promise<void> {
  const t = TRANSLATIONS[lang];
  const st = await invoke<ExplorerIntegrationStatus>('get_explorer_integration_status');
  const box = el('integration-status-box');
  const row = (label: string, on: boolean) =>
    `<div class="status-row"><span>${label}</span><span class="badge ${on ? 'badge-on' : 'badge-off'}">${on ? t.installed : t.notInstalled}</span></div>`;
  box.innerHTML =
    row(t.statusWin11, st.win11_sparse_msix_installed) +
    row(t.statusClassic, st.classic_menu_installed) +
    row(t.statusInfoTip, st.infotip_installed);
}

async function init(): Promise<void> {
  el('brand-icon').innerHTML = ztagLogoSvg('tb');
  el('empty-logo').innerHTML = ztagLogoSvg('empty');

  // Window controls
  el('btn-win-min').addEventListener('click', () => appWindow.minimize());
  el('btn-win-max').addEventListener('click', () => appWindow.toggleMaximize());
  el('btn-win-close').addEventListener('click', () => appWindow.close());
  el('btn-cancel').addEventListener('click', () => appWindow.close());

  // Language switch
  el('btn-lang').addEventListener('click', () => {
    lang = lang === 'en' ? 'fr' : 'en';
    saveLang(lang);
    applyLanguage();
  });

  // File / folder open
  el('btn-open-files').addEventListener('click', openAudioFiles);
  el('btn-empty-files').addEventListener('click', openAudioFiles);
  el('btn-open-folder').addEventListener('click', openAudioFolder);
  el('btn-empty-folder').addEventListener('click', openAudioFolder);

  // Add tag modal
  el('btn-add-tag').addEventListener('click', () => {
    el<HTMLInputElement>('input-new-tag-key').value = '';
    el<HTMLInputElement>('input-new-tag-val').value = '';
    el('modal-add-tag').classList.remove('hidden');
    el<HTMLInputElement>('input-new-tag-key').focus();
  });
  el('btn-confirm-add-tag').addEventListener('click', () => {
    const k = el<HTMLInputElement>('input-new-tag-key').value.trim();
    const v = el<HTMLInputElement>('input-new-tag-val').value;
    if (!k) return;
    removedKeys.delete(k);
    const existing = tags.find((t) => t.key.toLowerCase() === k.toLowerCase());
    if (existing) {
      existing.value = v;
      existing.is_different = false;
    } else {
      tags.push({ key: k, value: v, is_different: false, is_standard: false });
    }
    el('modal-add-tag').classList.add('hidden');
    renderTags();
  });

  // Clear All
  el('btn-clear-all').addEventListener('click', () => {
    for (const tag of tags) removedKeys.add(tag.key);
    tags = [];
    renderTags();
  });

  // Cover actions
  el('btn-search-cover').addEventListener('click', async () => {
    const artist = findTagValue('Artist') || findTagValue('Album Artist');
    const album = findTagValue('Album');
    const catalog = findTagValue('Catalog #');
    const upc = findTagValue('UPC');
    let folder = '';
    if (files.length > 0) {
      const p = files[0].path;
      const sep = Math.max(p.lastIndexOf('\\'), p.lastIndexOf('/'));
      if (sep > 0) folder = p.slice(0, sep);
    }
    try {
      await invoke('open_cover_search_window', { artist, album, folder, catalog, upc });
    } catch (err) {
      showToast(String(err), true);
    }
  });
  el('btn-add-cover').addEventListener('click', pickCoverFromFile);
  el('btn-remove-cover').addEventListener('click', () => {
    coverAction = 'remove';
    renderCover();
  });
  el('btn-optimize-cover').addEventListener('click', async () => {
    if (!cover) return;
    try {
      const processed = await withBusy(() =>
        invoke<ProcessedCover>('optimize_current_cover', {
          base64Data: cover!.data_base64,
        })
      );
      cover = {
        width: processed.width,
        height: processed.height,
        size_bytes: processed.size_bytes,
        mime: processed.mime,
        format_label: processed.format_label,
        pic_type_label: cover.pic_type_label,
        data_base64: processed.data_base64,
      };
      coverAction = 'replace';
      renderCover();
      showToast(TRANSLATIONS[lang].coverApplied(processed.width, processed.height, formatBytes(processed.size_bytes)));
    } catch (err) {
      showToast(String(err), true);
    }
  });
  el('btn-upscale-cover').addEventListener('click', async () => {
    if (!cover) return;
    const btn = el<HTMLButtonElement>('btn-upscale-cover');
    btn.disabled = true;
    try {
      const processed = await withBusy(() =>
        invoke<ProcessedCover>('upscale_current_cover', {
          base64Data: cover!.data_base64,
        })
      );
      cover = {
        width: processed.width,
        height: processed.height,
        size_bytes: processed.size_bytes,
        mime: processed.mime,
        format_label: processed.format_label,
        pic_type_label: cover.pic_type_label,
        data_base64: processed.data_base64,
      };
      coverAction = 'replace';
      renderCover();
      showToast(TRANSLATIONS[lang].coverApplied(processed.width, processed.height, formatBytes(processed.size_bytes)));
    } catch (err) {
      showToast(String(err), true);
    } finally {
      btn.disabled = false;
    }
  });
  el('btn-export-cover').addEventListener('click', async () => {
    if (!cover) return;
    const ext = cover.format_label.toLowerCase() === 'jpeg' ? 'jpg' : cover.format_label.toLowerCase();
    const dest = await save({ defaultPath: `cover.${ext}` });
    if (!dest) return;
    try {
      await withBusy(() =>
        invoke('export_cover_to_file', { base64Data: cover!.data_base64, destPath: dest })
      );
      showToast(`Exported → ${dest}`);
    } catch (err) {
      showToast(String(err), true);
    }
  });
  el('cover-thumb').addEventListener('click', () => {
    if (!cover || coverAction === 'remove') return;
    el<HTMLImageElement>('lightbox-img').src = `data:${cover.mime};base64,${cover.data_base64}`;
    el('modal-cover-view').classList.remove('hidden');
  });

  // Save OK
  el('btn-ok').addEventListener('click', saveAll);

  // Keyboard shortcuts: Ctrl+Enter saves & closes, Escape closes modal or window
  window.addEventListener('keydown', (e) => {
    if (e.ctrlKey && e.key === 'Enter') {
      e.preventDefault();
      saveAll();
      return;
    }
    if (e.key === 'Escape') {
      const openModal = document.querySelector<HTMLElement>('.modal-backdrop:not(.hidden)');
      if (openModal) {
        openModal.classList.add('hidden');
      } else {
        appWindow.close();
      }
    }
  });

  // Rename modal + saved pattern + presets
  const savedPattern = localStorage.getItem('ztag-rename-pattern');
  if (savedPattern) {
    el<HTMLInputElement>('input-rename-pattern').value = savedPattern;
  }
  el('btn-rename').addEventListener('click', openRenameModal);
  el('input-rename-pattern').addEventListener('input', () => {
    localStorage.setItem('ztag-rename-pattern', el<HTMLInputElement>('input-rename-pattern').value);
    refreshRenamePreview();
  });
  document.querySelectorAll<HTMLButtonElement>('[data-preset]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const pat = btn.getAttribute('data-preset') || '%artist% - %title%';
      el<HTMLInputElement>('input-rename-pattern').value = pat;
      localStorage.setItem('ztag-rename-pattern', pat);
      refreshRenamePreview();
    });
  });
  el('btn-autonum-tracks').addEventListener('click', () => {
    const width = files.length >= 100 ? 3 : 2;
    perFileTracks = {};
    files.forEach((f, idx) => {
      perFileTracks[f.path] = String(idx + 1).padStart(width, '0');
    });
    refreshRenamePreview();
    showToast(TRANSLATIONS[lang].tracksNumbered(files.length));
  });
  el('btn-apply-disc').addEventListener('click', () => {
    const d = el<HTMLInputElement>('input-disc-value').value.trim();
    if (!d) return;
    perFileDiscs = {};
    files.forEach((f) => {
      perFileDiscs[f.path] = d;
    });
    const discTag = tags.find((t) => t.key.toLowerCase() === 'disc');
    if (discTag) {
      discTag.value = d;
      discTag.is_different = false;
    } else {
      tags.push({ key: 'Disc', value: d, is_different: false, is_standard: true });
    }
    renderTags();
    refreshRenamePreview();
    showToast(TRANSLATIONS[lang].discApplied(d));
  });
  el('btn-confirm-rename').addEventListener('click', async () => {
    const ops = lastRenamePreview
      .filter((i) => i.changed && !i.conflict)
      .map((i) => ({ old_path: i.old_path, new_path: i.new_path }));
    if (ops.length === 0) {
      el('modal-rename').classList.add('hidden');
      return;
    }
    const res = await withBusy(() =>
      invoke<{
        renamed_count: number;
        errors: string[];
        updated_paths: [string, string][];
      }>('apply_rename_cmd', { ops })
    );
    el('modal-rename').classList.add('hidden');
    if (res.errors.length > 0) {
      showToast(res.errors[0], true);
    } else {
      showToast(TRANSLATIONS[lang].renamedOk(res.renamed_count));
    }
    const map = new Map(res.updated_paths);
    const nextPaths = files.map((f) => map.get(f.path) ?? f.path);
    const refreshed = await withBusy(() => invoke<SessionData>('load_paths', { paths: nextPaths }));
    applySession(refreshed);
  });

  // Settings modal (Explorer integration + Preferences)
  const chkSaveCover = el<HTMLInputElement>('chk-save-cover-folder');
  chkSaveCover.checked = localStorage.getItem('ztag-save-cover-folder') === '1';
  chkSaveCover.addEventListener('change', () => {
    localStorage.setItem('ztag-save-cover-folder', chkSaveCover.checked ? '1' : '0');
  });
  el('btn-export-settings').addEventListener('click', async () => {
    const dest = await save({ defaultPath: 'ztag-settings.json', filters: [{ name: 'JSON', extensions: ['json'] }] });
    if (!dest) return;
    const data = JSON.stringify(
      {
        lang,
        saveCoverToFolder: chkSaveCover.checked,
        renamePattern: el<HTMLInputElement>('input-rename-pattern').value,
        history: getHistory(),
      },
      null,
      2
    );
    try {
      await invoke('write_text_file', { path: dest, content: data });
      showToast(TRANSLATIONS[lang].settingsExported);
    } catch (err) {
      showToast(String(err), true);
    }
  });
  el('btn-import-settings').addEventListener('click', async () => {
    const src = await open({ multiple: false, filters: [{ name: 'JSON', extensions: ['json'] }] });
    if (!src || typeof src !== 'string') return;
    try {
      const raw = await invoke<string>('read_text_file', { path: src });
      const parsed = JSON.parse(raw);
      if (parsed.lang === 'fr' || parsed.lang === 'en') {
        lang = parsed.lang;
        saveLang(lang);
      }
      if (typeof parsed.saveCoverToFolder === 'boolean') {
        chkSaveCover.checked = parsed.saveCoverToFolder;
        localStorage.setItem('ztag-save-cover-folder', parsed.saveCoverToFolder ? '1' : '0');
      }
      if (typeof parsed.renamePattern === 'string' && parsed.renamePattern.trim()) {
        el<HTMLInputElement>('input-rename-pattern').value = parsed.renamePattern;
        localStorage.setItem('ztag-rename-pattern', parsed.renamePattern);
      }
      if (parsed.history && typeof parsed.history === 'object') {
        setHistory(parsed.history);
      }
      applyLanguage();
      showToast(TRANSLATIONS[lang].settingsImported);
    } catch (err) {
      showToast(String(err), true);
    }
  });

  el('btn-settings').addEventListener('click', openSettingsModal);
  el('btn-install-ext').addEventListener('click', async () => {
    const res = await withBusy(() =>
      invoke<{ ok: boolean; output: string }>('install_explorer_integration')
    );
    showToast(res.output || (res.ok ? 'Installed' : 'Failed'), !res.ok);
    await refreshExplorerStatus();
  });
  el('btn-uninstall-ext').addEventListener('click', async () => {
    const res = await withBusy(() =>
      invoke<{ ok: boolean; output: string }>('uninstall_explorer_integration')
    );
    showToast(res.output || (res.ok ? 'Uninstalled' : 'Failed'), !res.ok);
    await refreshExplorerStatus();
  });

  // Generic modal close buttons
  document.querySelectorAll<HTMLElement>('[data-close]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const target = btn.getAttribute('data-close');
      if (target) el(target).classList.add('hidden');
    });
  });

  // Receive picked cover from fullscreen cover search window
  await listen<ProcessedCover>('ztag-cover-picked', (event) => {
    const p = event.payload;
    cover = {
      width: p.width,
      height: p.height,
      size_bytes: p.size_bytes,
      mime: p.mime,
      format_label: p.format_label,
      pic_type_label: 'Front Album Cover',
      data_base64: p.data_base64,
    };
    coverAction = 'replace';
    renderCover();
    showToast(TRANSLATIONS[lang].coverApplied(p.width, p.height, formatBytes(p.size_bytes)));
  });

  // Drag & drop audio files/folders directly onto window
  await appWindow.onDragDropEvent(async (event) => {
    if (event.payload.type === 'drop' && event.payload.paths.length > 0) {
      const droppedPaths = event.payload.paths;
      const session = await withBusy(() =>
        invoke<SessionData>('load_paths', { paths: droppedPaths })
      );
      applySession(session);
    }
  });

  // Feature 1: Ctrl+V paste cover image OR https:// image URL directly into Z-Tag
  window.addEventListener('paste', async (e) => {
    if (files.length === 0) return;
    const cd = e.clipboardData;
    if (!cd) return;

    // 1. Direct clipboard image blob
    const imgItem = Array.from(cd.items).find((it) => it.type.startsWith('image/'));
    if (imgItem) {
      const blob = imgItem.getAsFile();
      if (!blob) return;
      e.preventDefault();
      try {
        const ab = await blob.arrayBuffer();
        const bytes = new Uint8Array(ab);
        let bin = '';
        for (let i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
        const b64 = btoa(bin);
        const processed = await withBusy(() =>
          invoke<ProcessedCover>('process_pasted_cover_bytes', {
            base64Data: b64,
            autoPngMax1400: true,
          })
        );
        cover = {
          width: processed.width,
          height: processed.height,
          size_bytes: processed.size_bytes,
          mime: processed.mime,
          format_label: processed.format_label,
          pic_type_label: 'Front Album Cover',
          data_base64: processed.data_base64,
        };
        coverAction = 'replace';
        renderCover();
        showToast(TRANSLATIONS[lang].coverApplied(processed.width, processed.height, formatBytes(processed.size_bytes)));
      } catch (err) {
        showToast(String(err), true);
      }
      return;
    }

    // 2. Clipboard https:// image URL (only hijack when not pasting text inside a focused input or when it looks like a direct image URL)
    const text = cd.getData('text/plain').trim();
    const isFocusedInput =
      document.activeElement instanceof HTMLInputElement ||
      document.activeElement instanceof HTMLTextAreaElement;
    const isHttpImageUrl =
      /^https?:\/\/\S+\.(png|jpe?g|webp|gif|bmp)(\?\S*)?$/i.test(text) ||
      (!isFocusedInput && /^https?:\/\/\S+$/i.test(text));
    if (isHttpImageUrl) {
      e.preventDefault();
      try {
        const processed = await withBusy(() =>
          invoke<ProcessedCover>('download_and_optimize_cover', {
            url: text,
            localPath: null,
            autoPngMax1400: true,
            upscaleSmall: false,
          })
        );
        cover = {
          width: processed.width,
          height: processed.height,
          size_bytes: processed.size_bytes,
          mime: processed.mime,
          format_label: processed.format_label,
          pic_type_label: 'Front Album Cover',
          data_base64: processed.data_base64,
        };
        coverAction = 'replace';
        renderCover();
        showToast(TRANSLATIONS[lang].pastedCover + ` (${formatBytes(processed.size_bytes)})`);
      } catch (err) {
        showToast(String(err), true);
      }
    }
  });

  // Merge/reload paths forwarded by secondary instances (Windows Explorer multi-select)
  let reloadPathsTimer: number | null = null;
  await listen('ztag-paths-updated', () => {
    if (reloadPathsTimer !== null) {
      window.clearTimeout(reloadPathsTimer);
    }
    reloadPathsTimer = window.setTimeout(async () => {
      reloadPathsTimer = null;
      const session = await withBusy(() => invoke<SessionData>('get_initial_session'));
      applySession(session);
    }, 80);
  });

  // Load initial CLI files
  const initial = await withBusy(() => invoke<SessionData>('get_initial_session'));
  applySession(initial);
}

init();
