import {invoke, isTauri} from '@tauri-apps/api/core';
import {grabsTypingKey, keysForDisplay, recordShortcut} from './shortcut.ts';
import './settings.css';

type Language = 'both' | 'turkish' | 'english';
type Format = 'png' | 'jpeg';
type Preferences = {
 shortcut: string; saveDirectory: string | null; ocrLanguage: Language;
 copyOnSelect: boolean; quickSave: boolean; saveFormat: Format; jpegQuality: number;
};
type Snapshot = {preferences: Preferences; shortcutAvailable: boolean};
const defaults: Preferences = {
 shortcut:'CommandOrControl+Shift+2',saveDirectory:null,ocrLanguage:'both',
 copyOnSelect:false,quickSave:false,saveFormat:'png',jpegQuality:90,
};
const native = isTauri(), mac = /Mac|iPhone|iPad/.test(navigator.platform);
const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const fields = $<HTMLFieldSetElement>('fields'), preset = $<HTMLSelectElement>('preset');
const record = $<HTMLButtonElement>('record'), shortcutNote = $('shortcut-note');
const language = $<HTMLSelectElement>('language'), format = $<HTMLSelectElement>('format');
const quality = $<HTMLInputElement>('quality'), copySelect = $<HTMLInputElement>('copy-select');
const quickSave = $<HTMLInputElement>('quick-save'), quickSaveNote = $('quick-save-note');
const save = $<HTMLButtonElement>('save'), reset = $<HTMLButtonElement>('reset'), clear = $<HTMLButtonElement>('clear');
const path = $<HTMLOutputElement>('folder-path'), status = $('status');

if (mac) preset.querySelector('option[value="PrintScreen"]')?.remove();
let loaded = false, busy = false, shortcutAvailable = true, recording = false, attemptedQuickSave = false;
let saved = {...defaults}, draft = {...defaults};
const same = (a: Preferences,b: Preferences) => (Object.keys(defaults) as Array<keyof Preferences>).every(key=>a[key]===b[key]);

function showStatus(message: string, error = false) {
 status.textContent = message;
 status.dataset.tone = error ? 'error' : 'normal';
}
function renderShortcut() {
 record.replaceChildren();
 record.setAttribute('aria-pressed',String(recording));
 if (recording) record.textContent = 'Tuşa bas…';
 else keysForDisplay(draft.shortcut,mac).forEach(label=>{
  const cap = document.createElement('kbd');
  cap.textContent = label;
  record.append(cap);
 });
 const note = recording ? 'İptal etmek için Esc. Numpad tuşları üst sıradan ayrı kaydedilir.' :
  !shortcutAvailable && draft.shortcut===saved.shortcut ? 'Bu kısayol kullanılamıyor. Farklı bir tuş seçebilirsin.' :
  grabsTypingKey(draft.shortcut) ? 'Bu tuş tek başına atandığı için diğer uygulamalardaki normal işlevini devralabilir.' : '';
 shortcutNote.textContent = note;
 shortcutNote.hidden = !note;
}
function render() {
 fields.disabled = !loaded || busy;
 language.value = draft.ocrLanguage;
 format.value = draft.saveFormat;
 quality.value = String(draft.jpegQuality);
 $('quality-value').textContent = '%'+draft.jpegQuality;
 $('quality-row').hidden = draft.saveFormat !== 'jpeg';
 copySelect.checked = draft.copyOnSelect;
 quickSave.checked = draft.quickSave;
 quickSaveNote.hidden = !attemptedQuickSave;
 path.textContent = draft.saveDirectory ?? 'Sistem varsayılanı';
 path.title = draft.saveDirectory ?? '';
 clear.hidden = !draft.saveDirectory;
 save.disabled = !loaded || busy || recording || (same(draft,saved) && shortcutAvailable);
 reset.disabled = !loaded || busy || same(draft, defaults);
 renderShortcut();
}
function applySnapshot(s: Snapshot) {
 saved = {...s.preferences}; draft = {...saved}; shortcutAvailable = s.shortcutAvailable;
}
function edit(change: Partial<Preferences>) {
 draft = {...draft,...change};
 showStatus(''); render();
}
function recordKey(e:KeyboardEvent) {
 if (!recording || e.isComposing || e.repeat) return;
 if (e.type==='keyup' && e.code!=='PrintScreen') return;
 if (e.code==='Tab') {recording=false;render();return;}
 e.preventDefault();
 e.stopPropagation();
 if (e.code==='Escape') {recording=false;render();return;}
 const shortcut = recordShortcut(e);
 if (shortcut) {recording=false;edit({shortcut});}
}
record.addEventListener('click',()=>{recording=!recording;render();});
record.addEventListener('blur',()=>{if(recording){recording=false;render();}});
window.addEventListener('keydown',recordKey,true);
window.addEventListener('keyup',recordKey,true);
preset.addEventListener('change',()=>{
 if(preset.value)edit({shortcut:preset.value});
 preset.value='';
});
language.addEventListener('change',()=>edit({ocrLanguage:language.value as Language}));
format.addEventListener('change',()=>edit({saveFormat:format.value as Format}));
quality.addEventListener('input',()=>edit({jpegQuality:Number(quality.value)}));
copySelect.addEventListener('change',()=>edit({copyOnSelect:copySelect.checked}));
quickSave.addEventListener('change',()=>{
 attemptedQuickSave=quickSave.checked&&!draft.saveDirectory;
 if(attemptedQuickSave)render();else edit({quickSave:quickSave.checked});
});
reset.addEventListener('click',()=>{attemptedQuickSave=false;edit(defaults);});
clear.addEventListener('click',()=>edit({saveDirectory:null,quickSave:false}));
$('choose').addEventListener('click', async () => {
 busy=true;render();
 try {
  const selected=native ? await invoke<string|null>('choose_save_directory') : '/Örnekler/Yakalamalar';
  if(selected){const enable=attemptedQuickSave;attemptedQuickSave=false;edit({saveDirectory:selected,quickSave:enable||draft.quickSave});}
 } catch(e) {showStatus(String(e),true);}
 finally {busy=false;render();}
});
$('preferences').addEventListener('submit',async e=>{
 e.preventDefault();
 if(save.disabled)return;
 busy=true;showStatus('');render();
 try{
  applySnapshot(native ? await invoke<Snapshot>('save_preferences',{preferences:draft}) : {preferences:draft,shortcutAvailable:true});
  showStatus('Ayarlar kaydedildi.');
 }catch(e){showStatus(String(e),true);}
 finally{busy=false;render();}
});
async function load(){
 try{
  applySnapshot(native ? await invoke<Snapshot>('get_preferences') : {preferences:defaults,shortcutAvailable:true});
  loaded=true;
 }catch(e){showStatus(String(e),true);}
 finally{render();}
}
void load();
