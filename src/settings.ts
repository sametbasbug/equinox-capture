import {Channel, invoke, isTauri} from '@tauri-apps/api/core';
import {applyLanguage, translate, type InterfaceLanguage} from './i18n.ts';
import {grabsTypingKey, keysForDisplay, recordShortcut} from './shortcut.ts';
import './settings.css';

type DownloadLanguage = 'japanese' | 'korean' | 'chineseSimplified' | 'chineseTraditional';
type OcrLanguage = 'both' | 'turkish' | 'english' | DownloadLanguage;
type LanguagePack = {language: DownloadLanguage; bytes: number; installed: boolean};
type Format = 'png' | 'jpeg';
type FilenameMode = 'timestamp' | 'numbered';
const shortcutFields = ['shortcut','windowShortcut','fullscreenShortcut'] as const;
type ShortcutField = typeof shortcutFields[number];
type Preferences = {
 startAtLogin: boolean; shortcut: string; fullscreenShortcut: string | null; windowShortcut: string | null;
 rememberSelection: boolean; includeCursor: boolean; interfaceLanguage: InterfaceLanguage;
 saveDirectory: string | null; ocrLanguage: OcrLanguage;
 copyOnSelect: boolean; quickSave: boolean; saveFormat: Format; jpegQuality: number; filenameMode: FilenameMode; filenamePrefix: string;
};
type StartupStatus = 'off'|'on'|'needsApproval'|'unavailable';
type Snapshot = {defaultInterfaceLanguage: InterfaceLanguage;preferences: Omit<Preferences,'startAtLogin'>; startup: StartupStatus; shortcutAvailable: boolean; fullscreenShortcutAvailable: boolean; windowShortcutAvailable: boolean};
const defaults: Preferences = {
 startAtLogin:false,shortcut:'CommandOrControl+Shift+2',fullscreenShortcut:null,windowShortcut:null,rememberSelection:false,includeCursor:false,
 interfaceLanguage:navigator.languages.map(tag=>tag.split('-')[0].toLowerCase()).find(base=>base==='tr'||base==='en')==='tr'?'turkish':'english',saveDirectory:null,ocrLanguage:'both',
 copyOnSelect:false,quickSave:false,saveFormat:'png',jpegQuality:90,filenameMode:'timestamp',filenamePrefix:'Screenshot',
};
const native = isTauri(), mac = /Mac|iPhone|iPad/.test(navigator.platform);
const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const fields = $<HTMLFieldSetElement>('fields');
const presets = {shortcut:$<HTMLSelectElement>('preset'),windowShortcut:$<HTMLSelectElement>('preset-window'),fullscreenShortcut:$<HTMLSelectElement>('preset-fullscreen')};
const buttons = {shortcut:$<HTMLButtonElement>('record'),windowShortcut:$<HTMLButtonElement>('record-window'),fullscreenShortcut:$<HTMLButtonElement>('record-fullscreen')};
const notes = {shortcut:$('shortcut-note'),windowShortcut:$('window-note'),fullscreenShortcut:$('fullscreen-note')};
const clearWindow = $<HTMLButtonElement>('clear-window');
const clearFullscreen = $<HTMLButtonElement>('clear-fullscreen');
const language = $<HTMLSelectElement>('language'), interfaceLanguage = $<HTMLSelectElement>('interface-language');
const packRows = Array.from(document.querySelectorAll<HTMLElement>('[data-ocr-pack]'));
let packs = new Map<DownloadLanguage,LanguagePack>();
let downloading:DownloadLanguage|null = null;
let packRefresh = 0;
const filenameMode = $<HTMLSelectElement>('filename-mode'), filenamePrefix = $<HTMLInputElement>('filename-prefix');
function validFilenamePrefix(input:string) {
 const name=input.trim();
 return !!name && name!=='.' && name!=='..' && new TextEncoder().encode(name).length<=180
  && !Array.from(name).some(ch => /[<>:"/\\|?*]/u.test(ch) || /\p{Cc}/u.test(ch));
}
const format = $<HTMLSelectElement>('format'), quality = $<HTMLInputElement>('quality');
const copySelect = $<HTMLInputElement>('copy-select'), quickSave = $<HTMLInputElement>('quick-save');
const startAtLogin = $<HTMLInputElement>('start-at-login');
let startup: StartupStatus = 'off';
const remember = $<HTMLInputElement>('remember'), cursor = $<HTMLInputElement>('cursor'), quickSaveNote = $('quick-save-note');
const save = $<HTMLButtonElement>('save'), reset = $<HTMLButtonElement>('reset'), clear = $<HTMLButtonElement>('clear');
const path = $<HTMLOutputElement>('folder-path'), status = $('status');

if (mac) for (const select of Object.values(presets)) {
 select.querySelector('option[value="PrintScreen"]')?.remove();
 select.querySelector('option[value="Insert"]')?.remove();
}
let loaded = false, busy = false, recording: ShortcutField|null = null, attemptedQuickSave = false;
let shortcutAvailable = true, fullscreenShortcutAvailable = false, windowShortcutAvailable = false;
let saved = {...defaults}, draft = {...defaults};
let message = '', messageError = false;
type UpdateOffer = {version: string; sha: string; bytes: number};
type ReleaseCheck = {current: string; latest: UpdateOffer|null};
type UpdateProgress = {phase: 'download'; received: number; total: number} | {phase: 'installing'};
const updateCheck = $<HTMLButtonElement>('update-check'), updateInstall = $<HTMLButtonElement>('update-install');
const updateBar = $<HTMLProgressElement>('update-progress');
const uninstallOpen = $<HTMLButtonElement>('uninstall-open');
const uninstallDialog = $<HTMLDialogElement>('uninstall-dialog');
let uninstalling=false, uninstallError='';
let currentVersion = '', updateOffer: UpdateOffer|null = null;
let updatePhase: 'idle'|'checking'|'latest'|'offered'|'download'|'installing'|'complete'|'error' = 'idle';
let updateError = '', updatePercent = 0;
let requestedVersion = false;
function renderUpdate() {
 const active = updatePhase==='checking'||updatePhase==='download'||updatePhase==='installing';
 const dirty = loaded && !same(draft,saved);
 const number = new Intl.NumberFormat(draft.interfaceLanguage==='turkish'?'tr':'en',{maximumFractionDigits:1});
 $('update-current').textContent = currentVersion ? 'v'+currentVersion : '…';
 $('update-offer').hidden = !updateOffer;
 $('update-release').textContent = updateOffer ? 'v'+updateOffer.version+' · '+number.format(updateOffer.bytes/1_000_000)+' MB' : '';
 updateCheck.disabled = !native || active || uninstalling;
 updateInstall.disabled = active || dirty || !!downloading || uninstalling;
 uninstallOpen.disabled = !native || active || !!downloading || busy || uninstalling;
 const removal = $('uninstall-status');
 removal.hidden = !uninstalling && !uninstallError;
 removal.classList.toggle('notice', !!uninstallError);
 removal.textContent = uninstalling ? t('Capture kaldırılıyor…') : t(uninstallError);
 updateBar.hidden = updatePhase!=='download';
 updateBar.value = updatePercent;
 const info = $('update-status');
 info.dataset.tone = updatePhase==='error' ? 'error' : 'normal';
 info.textContent = updatePhase==='checking' ? t('Güncellemeler kontrol ediliyor…')
  : updatePhase==='latest' ? t('Capture güncel.')
  : updatePhase==='complete' ? t('Güncelleme tamamlandı.')
  : updatePhase==='download' ? t('İndiriliyor…')+' '+number.format(updatePercent)+'%'
  : updatePhase==='installing' ? t('Güncelleme kuruluyor…')
  : updatePhase==='error' ? t(updateError)
  : updateOffer && dirty ? t('Önce ayar değişikliklerini uygula.') : '';
 $('update-detail').hidden = !info.textContent;
}
updateCheck.addEventListener('click',async()=>{
 if (!native || updateCheck.disabled) return;
 updateOffer=null;updatePhase='checking';renderUpdate();
 try {
  const result=await invoke<ReleaseCheck>('check_capture_update');
  currentVersion=result.current;updateOffer=result.latest;
  updatePhase=updateOffer?'offered':'latest';
 } catch(e) {updateError=String(e);updatePhase='error';}
 renderUpdate();
});
updateInstall.addEventListener('click',async()=>{
 const offer=updateOffer;
 if(!offer || updateInstall.disabled)return;
 const progress=new Channel<UpdateProgress>();
 progress.onmessage=event=>{
  if(event.phase==='download') {
   updatePhase='download'; updatePercent=event.total>0?Math.floor(event.received*100/event.total):0;
  } else updatePhase='installing';
  renderUpdate();
 };
 updatePercent=0;updatePhase='download';renderUpdate();
 try {await invoke('install_capture_update',{sha:offer.sha,progress});}
 catch(e) {updateError=String(e);updatePhase='error';}
 renderUpdate();
});

uninstallOpen.addEventListener('click',()=>{
 if (uninstallOpen.disabled || uninstallDialog.open) return;
 uninstallDialog.returnValue = 'cancel';
 uninstallDialog.showModal();
});
uninstallDialog.addEventListener('close',async()=>{
 if (uninstallDialog.returnValue !== 'remove' || uninstallOpen.disabled) return;
 uninstalling=true;uninstallError='';render();
 try { await invoke('uninstall_capture'); }
 catch(e) { uninstalling=false;uninstallError=String(e);render(); }
});

const t = (str:string) => translate(draft.interfaceLanguage,str);
const same = (a: Preferences,b: Preferences) => (Object.keys(defaults) as Array<keyof Preferences>).every(key=>a[key]===b[key]);

const tabs = Array.from(document.querySelectorAll<HTMLButtonElement>('[role="tab"]'));
const panels = tabs.map(tab => $(tab.getAttribute('aria-controls')!));
function showTab(index: number, focus = false) {
 recording = null;
 tabs.forEach((tab, i) => {
  const selected = index === i;
  tab.setAttribute('aria-selected', String(selected));
  tab.tabIndex = selected ? 0 : -1;
  panels[i].hidden = !selected;
 });
 fields.scrollTop = 0;
 render();
 if (focus) tabs[index].focus();
 if (native && loaded && tabs[index].id==='tab-ocr') void refreshPacks();
 if (native && tabs[index].id==='tab-update' && !requestedVersion) {
  requestedVersion=true;
  void invoke<string>('capture_version').then(version=>{currentVersion=version;renderUpdate();},()=>{requestedVersion=false;});
 }
}
tabs.forEach((tab, index) => {
 tab.addEventListener('click', () => showTab(index));
 tab.addEventListener('keydown', e => {
  const next = e.key === 'ArrowRight' ? (index + 1) % tabs.length
   : e.key === 'ArrowLeft' ? (index - 1 + tabs.length) % tabs.length
   : e.key === 'Home' ? 0 : e.key === 'End' ? tabs.length - 1 : -1;
  if (next < 0) return;
  e.preventDefault();
  showTab(next, true);
 });
});

function showStatus(value: string, error = false) {
 message = value; messageError = error;
}
function renderShortcut(field: ShortcutField) {
 const record = buttons[field], key = draft[field];
 const isRecording = recording===field;
 record.replaceChildren();
 record.setAttribute('aria-pressed',String(isRecording));
 if (isRecording) record.textContent = t('Tuşa bas…');
 else if (!key) record.textContent = t('Tuş ata…');
 else keysForDisplay(key,mac).forEach(label=>{
  const cap = document.createElement('kbd');
  cap.textContent = label; record.append(cap);
 });
 const available=field==='shortcut'?shortcutAvailable:field==='windowShortcut'?windowShortcutAvailable:fullscreenShortcutAvailable;
 const conflict=key && shortcutFields.some(other=>other!==field && draft[other]===key);
 const note = isRecording ? 'İptal etmek için Esc.' :
  conflict ? 'Her işlem için farklı bir kısayol seç.' :
  field==='fullscreenShortcut' && key && !draft.saveDirectory ? 'Bu kısayol için bir kayıt klasörü seç.' :
  !available && key && key===saved[field] ? 'Bu kısayol kullanılamıyor. Farklı bir tuş seçebilirsin.' :
  key && grabsTypingKey(key) ? 'Bu tuş tek başına atandığı için diğer uygulamalardaki normal işlevini devralabilir.' : '';
 notes[field].textContent = t(note);
 notes[field].hidden = !note;
}
function renderPacks() {
 const number = new Intl.NumberFormat(draft.interfaceLanguage==='turkish'?'tr':'en',{maximumFractionDigits:1});
 for(const row of packRows){
  const id=row.dataset.ocrPack as DownloadLanguage, pack=packs.get(id);
  const button=row.querySelector('button')!, option=language.querySelector<HTMLOptionElement>('option[value="'+id+'"]')!;
  const title=row.querySelector('h3')!.textContent!.trim();
  option.disabled=!pack?.installed;
  option.hidden=!pack?.installed && draft.ocrLanguage!==id;
  button.disabled=!pack || !!downloading || pack.installed;
  button.textContent=t(downloading===id?'İndiriliyor…':pack?.installed?'İndirildi':'İndir');
  button.setAttribute('aria-label', title+': '+button.textContent);
  row.querySelector('.pack-size')!.textContent=pack?number.format(pack.bytes/1_000_000)+' MB':'';
 }
}
async function refreshPacks(){
 if(downloading)return;
 const request=++packRefresh;
 try{
  const result=await invoke<LanguagePack[]>('ocr_language_packs');
  if(request===packRefresh)packs=new Map(result.map(pack=>[pack.language,pack]));
 }catch(e){if(request===packRefresh)showStatus(String(e),true);}
 render();
}
for(const row of packRows)row.querySelector('button')!.addEventListener('click',async()=>{
 const id=row.dataset.ocrPack as DownloadLanguage;
 if(downloading || !packs.has(id) || packs.get(id)?.installed)return;
 if(!native){showStatus('Bu işlem masaüstü uygulamasında kullanılabilir.',true);render();return;}
 packRefresh++;downloading=id;showStatus('');render();
 try{
  packs.set(id,await invoke<LanguagePack>('download_ocr_language',{language:id}));
  showStatus('Dil indirildi. Yukarıdan seçip uygulayabilirsin.');
 }catch(e){showStatus(String(e),true);}
 finally{downloading=null;render();}
});
function render() {
 applyLanguage(draft.interfaceLanguage,document);
 fields.disabled = !loaded || busy || uninstalling;
 renderPacks();
 renderUpdate();
 language.value = draft.ocrLanguage;
 interfaceLanguage.value = draft.interfaceLanguage;
 format.value = draft.saveFormat;
 filenameMode.value = draft.filenameMode;
 if (filenamePrefix.value !== draft.filenamePrefix) filenamePrefix.value = draft.filenamePrefix;
 const numbered = draft.filenameMode === 'numbered';
 const invalidFilename = numbered && !validFilenamePrefix(draft.filenamePrefix);
 $('filename-detail').hidden = !numbered;
 $('filename-preview').textContent = !numbered || invalidFilename ? '' :
  t('Örnek dosya adı:')+' '+draft.filenamePrefix.trim()+'_1.'+(draft.saveFormat==='jpeg'?'jpg':'png');
 filenamePrefix.setAttribute('aria-invalid', String(invalidFilename));
 quality.value = String(draft.jpegQuality);
 $('quality-value').textContent = new Intl.NumberFormat(draft.interfaceLanguage==='turkish'?'tr':'en',{style:'percent'}).format(draft.jpegQuality/100);
 $('quality-row').hidden = draft.saveFormat !== 'jpeg';
 copySelect.checked = draft.copyOnSelect;
 quickSave.checked = draft.quickSave;
 startAtLogin.checked = draft.startAtLogin;
 startAtLogin.disabled = startup==='unavailable';
 $('startup-hint').textContent = t(startup==='unavailable' ? 'Başlangıç ayarı bu kurulumda kullanılamıyor.'
  : startup==='needsApproval' && draft.startAtLogin ? (mac ? 'macOS onayı gerekiyor. Sistem Ayarları → Genel → Giriş Öğeleri bölümünden Capture’a izin ver.' : 'Windows başlangıcı engelliyor. Ayarlar → Uygulamalar → Başlangıç bölümünden Capture’a izin ver.')
  : 'Pencere açmadan arka planda çalışır; yakalama kısayolun hazır olur.');
 remember.checked = draft.rememberSelection;
 cursor.checked = draft.includeCursor;
 quickSaveNote.hidden = !attemptedQuickSave;
 path.textContent = draft.saveDirectory ?? t('Sistem varsayılanı');
 path.title = draft.saveDirectory ?? '';
 clear.hidden = !draft.saveDirectory;
 clearFullscreen.hidden = !draft.fullscreenShortcut;
 clearWindow.hidden = !draft.windowShortcut;
 const assigned = shortcutFields.map(field=>draft[field]).filter(Boolean);
 const conflict = new Set(assigned).size!==assigned.length;
 const missingFolder = !!draft.fullscreenShortcut && !draft.saveDirectory;
 const invalid = conflict || missingFolder || invalidFilename;
 const available = shortcutAvailable && (!saved.fullscreenShortcut || fullscreenShortcutAvailable) && (!saved.windowShortcut || windowShortcutAvailable);
 save.disabled = !loaded || busy || uninstalling || !!recording || invalid || (same(draft,saved) && available);
 reset.disabled = !loaded || busy || uninstalling || same(draft, defaults);
 shortcutFields.forEach(renderShortcut);
 const warning = conflict ? 'Her işlem için farklı bir kısayol seç.'
  : missingFolder ? 'Tam ekran kısayolu için Kaydetme sekmesinden bir klasör seç.'
  : invalidFilename ? 'Dosya adı olarak geçerli bir özel ad yaz.' : '';
 const changed = loaded && !same(draft,saved);
 status.textContent=t(message || (busy ? '' : warning || (changed ? 'Uygulanmamış değişiklikler' : '')));
 status.dataset.tone=(messageError || (!message && !busy && !!warning))?'error':'normal';
}
function applySnapshot(s: Snapshot) {
 defaults.interfaceLanguage = s.defaultInterfaceLanguage;
 startup = s.startup;
 saved = {...s.preferences,startAtLogin:startup==='on'||startup==='needsApproval'}; draft = {...saved};
 shortcutAvailable = s.shortcutAvailable; fullscreenShortcutAvailable = s.fullscreenShortcutAvailable; windowShortcutAvailable = s.windowShortcutAvailable;
}
function edit(change: Partial<Preferences>) {
 draft = {...draft,...change};
 showStatus(''); render();
}
function recordKey(e:KeyboardEvent) {
 if (!recording || e.isComposing || e.repeat) return;
 if (e.type==='keyup' && e.code!=='PrintScreen') return;
 if (e.code==='Tab') {recording=null;render();return;}
 e.preventDefault();e.stopPropagation();
 if (e.code==='Escape') {recording=null;render();return;}
 const shortcut = recordShortcut(e);
 if (shortcut) {const field=recording;recording=null;edit({[field]:shortcut});}
}
for (const field of shortcutFields) {
 const record=buttons[field];
 record.addEventListener('click',()=>{recording=recording===field?null:field;render();});
 record.addEventListener('blur',()=>{if(recording===field){recording=null;render();}});
 const preset=presets[field];
 preset.addEventListener('change',()=>{
  if(preset.value){recording=null;edit({[field]:preset.value});}
  preset.value='';
 });
}
window.addEventListener('keydown',recordKey,true);
window.addEventListener('keyup',recordKey,true);
clearWindow.addEventListener('click',()=>edit({windowShortcut:null}));
clearFullscreen.addEventListener('click',()=>edit({fullscreenShortcut:null}));
language.addEventListener('change',()=>edit({ocrLanguage:language.value as OcrLanguage}));
interfaceLanguage.addEventListener('change',()=>edit({interfaceLanguage:interfaceLanguage.value as InterfaceLanguage}));
filenameMode.addEventListener('change',()=>edit({filenameMode:filenameMode.value as FilenameMode}));
filenamePrefix.addEventListener('input',()=>edit({filenamePrefix:filenamePrefix.value}));
format.addEventListener('change',()=>edit({saveFormat:format.value as Format}));
quality.addEventListener('input',()=>edit({jpegQuality:Number(quality.value)}));
copySelect.addEventListener('change',()=>edit({copyOnSelect:copySelect.checked}));
startAtLogin.addEventListener('change',()=>edit({startAtLogin:startAtLogin.checked}));
remember.addEventListener('change',()=>edit({rememberSelection:remember.checked}));
cursor.addEventListener('change',()=>edit({includeCursor:cursor.checked}));
quickSave.addEventListener('change',()=>{
 attemptedQuickSave=quickSave.checked&&!draft.saveDirectory;
 if(attemptedQuickSave)render();else edit({quickSave:quickSave.checked});
});
reset.addEventListener('click',()=>{attemptedQuickSave=false;edit(defaults);});
clear.addEventListener('click',()=>edit({saveDirectory:null,quickSave:false}));
$('choose').addEventListener('click', async () => {
 busy=true;render();
 try {
  const selected=native ? await invoke<string|null>('choose_save_directory') : '/Capture';
  if(selected){const enable=attemptedQuickSave;attemptedQuickSave=false;edit({saveDirectory:selected,quickSave:enable||draft.quickSave});}
 } catch(e) {showStatus(String(e),true);}
 finally {busy=false;render();}
});
const mock = (preferences: Preferences): Snapshot => ({defaultInterfaceLanguage:defaults.interfaceLanguage,preferences,startup:preferences.startAtLogin?'on':'off',shortcutAvailable:true,fullscreenShortcutAvailable:!!preferences.fullscreenShortcut,windowShortcutAvailable:!!preferences.windowShortcut});
$('preferences').addEventListener('submit',async e=>{
 e.preventDefault();
 if(save.disabled)return;
 busy=true;showStatus('');render();
 try{
  const {startAtLogin,...preferences} = draft;
  applySnapshot(native ? await invoke<Snapshot>('save_preferences',{preferences,startAtLogin:startAtLogin===saved.startAtLogin?null:startAtLogin}) : mock(draft));
  showStatus('Ayarlar kaydedildi.');
 }catch(e){showStatus(String(e),true);}
 finally{busy=false;render();}
});
async function load(){
 try{
  applySnapshot(native ? await invoke<Snapshot>('get_preferences') : mock(defaults));
  loaded=true;
  if(native) {
   const installed = await invoke<string|null>('capture_update_completed').catch(()=>null);
   if (installed) {
    currentVersion=installed;requestedVersion=true;updatePhase='complete';
    const index=tabs.findIndex(tab=>tab.id==='tab-update');
    if (index>=0) showTab(index);
   }
   await refreshPacks();
  }
  else {
   const preview:LanguagePack[]=[
   {language:'japanese',bytes:2471260,installed:false},
   {language:'korean',bytes:1677415,installed:false},
   {language:'chineseSimplified',bytes:2469156,installed:false},
   {language:'chineseTraditional',bytes:2366642,installed:false},
   ];
   packs=new Map(preview.map(pack=>[pack.language,pack]));
  }
 }catch(e){showStatus(String(e),true);}
 finally{render();}
}
window.addEventListener('focus',()=>{
 if(native && loaded && !downloading && !$('panel-ocr').hidden)void refreshPacks();
});
void load();
