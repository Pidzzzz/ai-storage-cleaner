'use strict';

const GB = 1024 ** 3, MB = 1024 ** 2;
const LBL = { safe: 'Aman', careful: 'Hati-hati', keep: 'Jangan' };
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const $ = (s) => document.querySelector(s);
const listEl = $('#list');

let targets = [];            /* hasil load_targets */
let kids = new Map();        /* id -> [{name, size_bytes}] */
let running = new Set();     /* app_id yang sedang berjalan */
let checked = new Set();
let open = new Set();
let cur = null;
let filter = 'all';
let scanning = true;
let pending = [];

/* mode disk (read-only) */
let drives = [];
let driveLetter = null;
let driveItems = [];
let driveScanning = false;
let curDrive = null;
let checkedDrive = new Set();

const fmt = (b) => {
  if (!b) return '0 B';
  if (b >= GB) { const g = b / GB; return (g < 10 ? g.toFixed(1) : Math.round(g)) + ' GB'; }
  if (b >= MB) return Math.round(b / MB) + ' MB';
  return Math.round(b / 1024) + ' KB';
};

const byId = (id) => targets.find((t) => t.id === id);
const isDrive = () => filter.startsWith('drive:');
const folderIcon = '<svg class="fi" width="14" height="14" viewBox="0 0 16 16" aria-hidden="true"><path d="M1.5 4.2c0-.7.6-1.2 1.2-1.2h3.1l1.4 1.6h6.1c.7 0 1.2.5 1.2 1.2v6.1c0 .7-.5 1.2-1.2 1.2H2.7c-.6 0-1.2-.5-1.2-1.2z" fill="currentColor" opacity=".55"/></svg>';
const fileIcon = '<svg class="fi" width="14" height="14" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 1.5h5l3 3v10H4z" fill="none" stroke="currentColor" stroke-width="1.2" opacity=".6"/></svg>';
const lockedBy = (t) => (t.level === 'keep' ? null : t.level === 'careful' && running.has(t.app_id) ? t.app : null);
const isLocked = (t) => t.level === 'keep' || lockedBy(t) !== null;

const match = (t) => {
  const [kind, val] = filter.split(':');
  if (!val) return true;
  return kind === 'app' ? t.app_id === val : t.level === val;
};

function visible() {
  const rows = targets.filter(match);
  return scanning ? rows : rows.sort((a, b) => (b.size_bytes || 0) - (a.size_bytes || 0));
}

const TITLES = {
  'all': 'Semua folder',
  'app:opencode': 'OpenCode',
  'app:antigravity': 'Antigravity',
  'lvl:safe': 'Aman dihapus',
  'lvl:careful': 'Hati-hati',
  'lvl:keep': 'Jangan dihapus',
};

function render() {
  if (isDrive()) return renderDrive();
  const rows = visible();
  const max = Math.max(0, ...targets.map((t) => t.size_bytes || 0));
  const total = rows.reduce((s, t) => s + (t.size_bytes || 0), 0);

  $('#title').textContent = TITLES[filter];
  $('#sum').textContent = `${fmt(total)} di ${rows.length} folder`;

  listEl.innerHTML = rows.map((t) => {
    const lock = lockedBy(t);
    const blocked = isLocked(t);
    const pct = t.size_bytes && max ? Math.max(2, Math.round((t.size_bytes / max) * 100)) : 0;
    const isOpen = open.has(t.id) && kids.has(t.id);
    const sub = isOpen ? `<ul class="kids">${kids.get(t.id).map((k) =>
      `<li class="kid"><span>${k.name}</span><span class="sz">${fmt(k.size_bytes)}</span></li>`).join('')}</ul>` : '';
    const note = lock ? `${t.app} · sedang berjalan` : t.app;

    return `<li>
      <div class="row${cur === t.id ? ' cur' : ''}${blocked ? ' locked' : ''}" data-id="${t.id}" tabindex="0">
        <input class="cb" type="checkbox" aria-label="Pilih ${t.name}"${blocked ? ' disabled' : ''}${checked.has(t.id) ? ' checked' : ''}>
        <span class="nm">
          <button class="ex" aria-expanded="${!!isOpen}" aria-label="Buka subfolder ${t.name}"${t.children ? '' : ' disabled'}>
            <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true"><path d="M3 1l4 4-4 4" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/></svg>
          </button>
          <svg class="fi" width="14" height="14" viewBox="0 0 16 16" aria-hidden="true"><path d="M1.5 4.2c0-.7.6-1.2 1.2-1.2h3.1l1.4 1.6h6.1c.7 0 1.2.5 1.2 1.2v6.1c0 .7-.5 1.2-1.2 1.2H2.7c-.6 0-1.2-.5-1.2-1.2z" fill="currentColor" opacity=".55"/></svg>
          <span class="txt"><b>${t.name}</b><small>${note}</small></span>
        </span>
        <span class="pill ${t.level}">${LBL[t.level]}</span>
        <span class="bar"><i class="${t.level}" style="width:${pct}%"></i></span>
        <span class="sz${t.size_bytes === null ? ' calc' : ''}">${t.size_bytes === null ? 'menghitung…' : fmt(t.size_bytes)}</span>
      </div>${sub}</li>`;
  }).join('') || '<li class="kid" style="height:60px">Tidak ada folder di sini.</li>';

  renderSide();
  renderDetail();
  renderFoot();
}

function renderDrive() {
  const d = drives.find((x) => x.letter === driveLetter);
  const total = driveItems.reduce((s, i) => s + i.size_bytes, 0);
  const max = Math.max(0, ...driveItems.map((i) => i.size_bytes));
  const rows = [...driveItems].sort((a, b) => b.size_bytes - a.size_bytes);

  $('#title').textContent = `Disk ${driveLetter}`;
  $('#sum').textContent = driveScanning
    ? `menghitung… ${driveItems.length} entri`
    : `${fmt(total)} · ${d ? `${fmt(d.free)} bebas dari ${fmt(d.total)}` : 'hanya baca'}`;

  listEl.innerHTML = rows.map((i) => {
    const locked = i.level === 'keep' || !!i.locked_by;
    const pct = max ? Math.max(2, Math.round((i.size_bytes / max) * 100)) : 0;
    return `<li>
      <div class="row${curDrive === i.path ? ' cur' : ''}${locked ? ' locked' : ''}" data-path="${i.path}" tabindex="0">
        <input class="cb" type="checkbox" aria-label="Pilih ${i.name}"${locked ? ' disabled' : ''}${checkedDrive.has(i.path) ? ' checked' : ''}>
        <span class="nm">${i.is_dir ? folderIcon : fileIcon}<span class="txt"><b>${i.name}</b><small>${i.is_dir ? 'folder' : 'file'}${i.locked_by ? ' · sedang berjalan' : ''}</small></span></span>
        <span class="pill ${i.level}">${LBL[i.level]}</span>
        <span class="bar"><i class="${i.level}" style="width:${pct}%"></i></span>
        <span class="sz">${fmt(i.size_bytes)}</span>
      </div></li>`;
  }).join('')
    || `<li class="kid" style="height:60px">${driveScanning ? 'Menghitung isi drive…' : 'Tidak ada entri.'}</li>`;

  renderSide();
  renderDetail();
  renderFoot();
}

function renderSide() {
  document.querySelectorAll('.nav').forEach((b) => {
    if (b.dataset.filter.startsWith('drive:')) return;
    const [kind, val] = b.dataset.filter.split(':');
    const n = targets.filter((t) => !val || (kind === 'app' ? t.app_id === val : t.level === val)).length;
    b.querySelector('.cnt').textContent = n;
    b.setAttribute('aria-pressed', String(b.dataset.filter === filter));
  });

  $('#driveNav').innerHTML = drives.map((d) => {
    const used = d.total - d.free;
    const pct = d.total ? Math.round((used / d.total) * 100) : 0;
    return `<button class="nav" data-filter="drive:${d.letter}" aria-pressed="${filter === `drive:${d.letter}`}">${d.letter} <span class="cnt">${pct}%</span></button>`;
  }).join('');
}

function renderDetail() {
  const el = $('#detail');
  if (isDrive()) {
    const i = driveItems.find((x) => x.path === curDrive);
    el.innerHTML = i
      ? `<span class="path">${i.path}</span>
         <p class="note">${i.note}${i.locked_by ? ` ${i.locked_by} sedang berjalan. Tutup dulu.` : ''}</p>`
      : '<p class="empty">Pilih entri untuk melihat path dan labelnya.</p>';
    return;
  }
  const t = cur && byId(cur);
  if (!t) {
    el.innerHTML = '<p class="empty">Pilih folder untuk melihat path dan keterangannya.</p>';
    return;
  }
  const lock = lockedBy(t);
  const extra = t.level === 'keep'
    ? 'Tidak bisa dihapus.'
    : lock ? `${lock} sedang berjalan. Tutup aplikasinya lalu coba lagi.` : '';
  el.innerHTML = `<span class="path">${t.path}</span>
    <p class="note">${t.note}${extra ? ' ' + extra : ''}</p>`;
}

function renderFoot() {
  const btnSafe = $('#selectSafe');
  const btnClean = $('#clean');
  const btnCancel = $('#cancel');

  if (isDrive()) {
    const sel = driveItems.filter((i) => checkedDrive.has(i.path));
    const sum = sel.reduce((s, i) => s + i.size_bytes, 0);
    $('#sel').textContent = sel.length
      ? `${fmt(sum)} dipilih · ${sel.length} entri`
      : driveScanning ? 'Memindai…' : 'Belum ada pilihan';
    btnSafe.hidden = true;
    btnClean.hidden = false;
    btnClean.disabled = driveScanning || sel.length === 0;
    btnCancel.hidden = !driveScanning;
    return;
  }

  btnSafe.hidden = false;
  btnClean.hidden = false;
  btnCancel.hidden = true;

  const sel = targets.filter((t) => checked.has(t.id));
  const sum = sel.reduce((s, t) => s + (t.size_bytes || 0), 0);
  $('#sel').textContent = sel.length ? `${fmt(sum)} dipilih · ${sel.length} folder` : 'Belum ada pilihan';
  btnClean.disabled = sel.length === 0;
}

/* aksi baris */
listEl.addEventListener('click', async (e) => {
  const row = e.target.closest('.row');
  if (!row) return;

  if (isDrive()) {
    if (e.target.closest('.cb')) {
      const path = row.dataset.path;
      if (e.target.checked) checkedDrive.add(path);
      else checkedDrive.delete(path);
      renderFoot();
      return;
    }
    curDrive = row.dataset.path;
    render();
    return;
  }

  const t = byId(row.dataset.id);
  if (!t) return;

  if (e.target.closest('.cb')) {
    if (e.target.checked) checked.add(t.id); else checked.delete(t.id);
    renderFoot();
    return;
  }
  if (e.target.closest('.ex')) {
    if (!t.children) return;
    if (open.has(t.id)) {
      open.delete(t.id);
    } else {
      open.add(t.id);
      if (!kids.has(t.id)) {
        try { kids.set(t.id, await invoke('get_children', { targetId: t.id })); } catch { open.delete(t.id); }
      }
    }
    render();
    return;
  }
  cur = t.id;
  render();
});

listEl.addEventListener('keydown', (e) => {
  const row = e.target.closest('.row');
  if (!row || (e.key !== 'Enter' && e.key !== ' ')) return;
  e.preventDefault();
  if (isDrive()) curDrive = row.dataset.path;
  else cur = row.dataset.id;
  render();
});

$('#side').addEventListener('click', (e) => {
  const b = e.target.closest('.nav');
  if (!b) return;
  filter = b.dataset.filter;
  cur = null;
  curDrive = null;
  if (isDrive()) {
    driveLetter = filter.slice(6);
    startDriveScan();
    return;
  }
  render();
});

/* pemindaian */
async function scan() {
  scanning = true;
  targets.forEach((t) => { t.size_bytes = null; });
  checked.clear(); open.clear(); kids.clear(); cur = null;
  render();
  try { await invoke('start_scan'); } catch (err) { console.error(err); scanning = false; render(); }
}

await listen('scan:size', ({ payload }) => {
  const t = byId(payload.id);
  if (t) t.size_bytes = payload.size_bytes;
  render();
});
await listen('scan:done', () => { scanning = false; render(); });
await listen('clean:progress', () => {});

/* scan disk */
await listen('drive:item', ({ payload }) => {
  if (payload.letter !== driveLetter) return;
  driveItems.push(payload.item);
  render();
});
await listen('drive:done', ({ payload }) => {
  if (payload.letter !== driveLetter) return;
  driveScanning = false;
  render();
});

async function startDriveScan() {
  driveItems = [];
  driveScanning = true;
  curDrive = null;
  checkedDrive.clear();
  render();
  try {
    await invoke('scan_drive', { letter: driveLetter });
  } catch (err) {
    console.error(err);
    driveScanning = false;
    render();
  }
}

/* aplikasi berjalan */
async function refreshRunning() {
  try {
    const list = await invoke('check_running');
    const next = new Set(list.filter((a) => a.running).map((a) => a.id));
    if (next.size !== running.size || [...next].some((id) => !running.has(id))) {
      running = next;
      render();
    }
  } catch (err) { console.error(err); }
}

/* pembersihan */
$('#clean').addEventListener('click', () => {
  if (isDrive()) return openDriveClean();
  pending = targets.filter((t) => checked.has(t.id) && !isLocked(t));
  if (!pending.length) return;
  const sum = pending.reduce((s, t) => s + (t.size_bytes || 0), 0);
  $('#mt').textContent = `Hapus ${pending.length} folder (${fmt(sum)})?`;

  const careful = pending.filter((t) => t.level === 'careful');
  const warn = $('#mwarn');
  warn.hidden = careful.length === 0;
  if (careful.length) {
    warn.innerHTML = `<b>Ada ${careful.length} folder Hati-hati</b>${careful.map((t) => t.name).join(', ')} — isinya riwayat atau data kerja, bukan cache.`;
  }
  $('#modal').hidden = false;
  $('#mcancel').focus();
});

$('#mcancel').addEventListener('click', () => { $('#modal').hidden = true; });
$('#modal').addEventListener('click', (e) => { if (e.target.id === 'modal') $('#modal').hidden = true; });
document.addEventListener('keydown', (e) => { if (e.key === 'Escape') $('#modal').hidden = true; });

$('#mok').addEventListener('click', async () => {
  if (isDrive()) return cleanDrive();
  const ids = pending.map((t) => t.id);
  const names = new Map(pending.map((t) => [t.id, t.name]));
  $('#modal').hidden = true;
  let report;
  try {
    report = await invoke('clean', { ids });
  } catch (err) {
    toast(`Gagal: ${err}`);
    return;
  }
  const failed = new Set(report.failed.map((f) => f.id));
  targets = targets.filter((t) => !(ids.includes(t.id) && !failed.has(t.id)));
  checked.clear(); open.clear(); kids.clear();
  if (cur && failed.has(cur) === false && !byId(cur)) cur = null;
  pending = [];
  render();
  toast(report.freed_bytes
    ? `${fmt(report.freed_bytes)} dibebaskan${report.failed.length ? ` · ${report.failed.length} gagal` : ''}`
    : `${report.failed.length} folder gagal`);

  if (report.failed.length) {
    $('#detail').innerHTML = `<p class="note">${report.failed.map((f) =>
      `${names.get(f.id) || f.id}: ${f.reason}`).join(' · ')}</p>`;
  }
});

/* pembersihan entri drive (di luar daftar aturan, tetap lewat guard) */
function openDriveClean() {
  pending = driveItems.filter((i) => checkedDrive.has(i.path) && i.level !== 'keep' && !i.locked_by);
  if (!pending.length) return;
  const sum = pending.reduce((s, i) => s + i.size_bytes, 0);
  $('#mt').textContent = `Hapus ${pending.length} entri (${fmt(sum)})?`;

  const careful = pending.filter((i) => i.level === 'careful');
  const warn = $('#mwarn');
  warn.hidden = careful.length === 0;
  if (careful.length) {
    const list = careful.slice(0, 8).map((i) => i.path).join('<br>');
    warn.innerHTML = `<b>${careful.length} entri Hati-hati</b>
      <span class="paths">${list}${careful.length > 8 ? '<br>…' : ''}</span>
      <span>Data hanya bisa kembali dari Recycle Bin.</span>`;
  }
  $('#modal').hidden = false;
  $('#mcancel').focus();
}

async function cleanDrive() {
  const paths = pending.map((i) => i.path);
  const names = new Map(pending.map((i) => [i.path, i.name]));
  $('#modal').hidden = true;

  let report;
  try {
    report = await invoke('clean_paths', { paths });
  } catch (err) {
    toast(`Gagal: ${err}`);
    return;
  }

  const failed = new Set(report.failed.map((f) => f.id));
  const removed = new Set(paths.filter((p) => !failed.has(p)));
  driveItems = driveItems.filter((i) => !removed.has(i.path));
  removed.forEach((p) => checkedDrive.delete(p));
  if (curDrive && removed.has(curDrive)) curDrive = null;
  pending = [];
  render();

  toast(report.freed_bytes
    ? `${fmt(report.freed_bytes)} dibebaskan${report.failed.length ? ` · ${report.failed.length} gagal` : ''}`
    : `${report.failed.length} entri gagal`);

  if (report.failed.length) {
    $('#detail').innerHTML = `<p class="note">${report.failed.map((f) =>
      `${names.get(f.id) || f.id}: ${f.reason}`).join(' · ')}</p>`;
  }
}

/* tombol lain */
$('#selectSafe').addEventListener('click', () => {
  targets.filter(match).forEach((t) => {
    if (t.level === 'safe' && !isLocked(t)) checked.add(t.id);
  });
  renderFoot();
});

$('#rescan').addEventListener('click', () => { if (isDrive()) startDriveScan(); else scan(); });
$('#cancel').addEventListener('click', () => { invoke('cancel_drive').catch(() => {}); });

let toastTimer;
function toast(msg) {
  const t = $('#toast');
  t.textContent = msg;
  t.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { t.hidden = true; }, 2200);
}

/* kontrol jendela (title bar kustom) */
const appWindow = window.__TAURI__.window.getCurrentWindow();
$('#win-close').addEventListener('click', () => appWindow.close());
$('#win-min').addEventListener('click', () => appWindow.minimize());
$('#win-max').addEventListener('click', () => appWindow.toggleMaximize());

/* tema */
const mq = matchMedia('(prefers-color-scheme: dark)');
const root = document.documentElement;
root.dataset.theme = mq.matches ? 'dark' : 'light';
mq.addEventListener('change', (e) => {
  if (!root.dataset.manual) root.dataset.theme = e.matches ? 'dark' : 'light';
});
$('#theme').addEventListener('click', () => {
  root.dataset.theme = root.dataset.theme === 'dark' ? 'light' : 'dark';
  root.dataset.manual = '1';
});

/* mulai */
try {
  targets = await invoke('load_targets');
  running = new Set(targets.filter((t) => t.locked_by).map((t) => t.app_id));
  drives = await invoke('list_drives');
  render();
  await scan();
} catch (err) {
  $('#detail').innerHTML = `<p class="note">Gagal memuat daftar: ${err}</p>`;
}
setInterval(refreshRunning, 3000);
