import {invoke, isTauri} from '@tauri-apps/api/core';
import './settings.css';

type Language = 'both' | 'turkish' | 'english';
type Preferences = { shortcutKey: string; saveDirectory: string | null; ocrLanguage: Language };
type Snapshot = { preferences: Preferences; shortcutAvailable: boolean };
const defaults: Preferences = {shortcutKey:'2',saveDirectory:null,ocrLanguage:'both'};
const native = isTauri();
const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const fields = $<HTMLFieldSetElement>('fields'), key = $<HTMLSelectElement>('shortcut');
const language = $<HTMLSelectElement>('language'), save = $<HTMLButtonElement>('save');
const reset = $<HTMLButtonElement>('reset'), clear = $<HTMLButtonElement>('clear');
const path = $<HTMLOutputElement>('folder-path'), status = $('status');

let loaded = false, busy = false, shortcutAvailable = true;
let saved = {...defaults}, draft = {...defaults};
const same = (a: Preferences, b: Preferences) =>
 a.shortcutKey === b.shortcutKey && a.saveDirectory === b.saveDirectory && a.ocrLanguage === b.ocrLanguage;

if (/Mac|iPhone|iPad/.test(navigator.platform)) $('modifier').textContent = '⌘';
for (const value of '0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ') key.add(new Option(value, value));

function showStatus(message: string, error = false) {
 status.textContent = message;
 status.dataset.tone = error ? 'error' : 'normal';
}
function render() {
 fields.disabled = !loaded || busy;
 key.value = draft.shortcutKey;
 language.value = draft.ocrLanguage;
 path.textContent = draft.saveDirectory ?? 'Sistem varsayılanı';
 path.title = draft.saveDirectory ?? '';
 clear.hidden = !draft.saveDirectory;
 save.disabled = !loaded || busy || (same(draft, saved) && shortcutAvailable);
 reset.disabled = !loaded || busy || same(draft, defaults);
}
function applySnapshot(snapshot: Snapshot) {
 saved = {...snapshot.preferences};
 draft = {...saved};
 shortcutAvailable = snapshot.shortcutAvailable;
}
function edit(change: Partial<Preferences>) {
 draft = {...draft, ...change};
 showStatus(!shortcutAvailable && draft.shortcutKey === saved.shortcutKey ? 'Kısayol kullanımda. Başka bir tuş seçebilirsin.' : '');
 render();
}

key.addEventListener('change', () => edit({shortcutKey: key.value}));
language.addEventListener('change', () => edit({ocrLanguage: language.value as Language}));
reset.addEventListener('click', () => edit(defaults));
clear.addEventListener('click', () => edit({saveDirectory: null}));
$('choose').addEventListener('click', async () => {
 busy = true; render();
 try {
  const selected = native ? await invoke<string|null>('choose_save_directory') : '/Örnekler/Yakalamalar';
  if (selected) edit({saveDirectory: selected});
 } catch (e) {
  showStatus(String(e), true);
 } finally {
  busy = false; render();
 }
});
$('preferences').addEventListener('submit', async event => {
 event.preventDefault();
 if (save.disabled) return;
 busy = true; showStatus(''); render();
 try {
  const result = native ? await invoke<Snapshot>('save_preferences', {preferences: draft}) :
   {preferences: draft, shortcutAvailable: true};
  applySnapshot(result);
  showStatus('Ayarlar kaydedildi.');
 } catch (e) {
  showStatus(String(e), true);
 } finally {
  busy = false; render();
 }
});

async function load() {
 try {
  applySnapshot(native ? await invoke<Snapshot>('get_preferences') :
   {preferences: defaults, shortcutAvailable: true});
  loaded = true;
  if (!shortcutAvailable) showStatus('Kısayol kullanımda. Başka bir tuş seçebilirsin.', true);
 } catch (e) {
  showStatus(String(e), true);
 } finally {
  render();
 }
}
void load();
